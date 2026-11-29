use std::sync::Arc;

use backend::config::AppConfig;
use backend::features::auth::application::IdentityVerifier;
use backend::features::auth::infrastructure::{
    Argon2PasswordHasher, GoogleIdentityVerifier, JwtTokenService, PostgresUserRepository,
    UnconfiguredIdentityVerifier,
};
use backend::features::technician::application::ObjectStorage;
use backend::features::technician::infrastructure::{
    PostgresTechnicianRepository, S3ObjectStorage, UnconfiguredObjectStorage,
};
use backend::features::client::infrastructure::PostgresClientRepository;
use backend::features::credits::application::PaymentsPublicConfig;
use backend::features::credits::infrastructure::PostgresCreditRepository;
use backend::features::job::infrastructure::{
    CulqiPaymentGateway, FakePaymentGateway, PostgresJobRepository, UnconfiguredPaymentGateway,
};
use backend::features::chat::infrastructure::PostgresChatRepository;
use backend::features::notifications::domain::PushSender;
use backend::features::notifications::infrastructure::{
    FcmConfig, FcmPushSender, PostgresDeviceTokenRepository, UnconfiguredPushSender,
};
use backend::features::tracking::infrastructure::PostgresTrackingRepository;
use backend::state::AppState;
use backend::{db, routes};

#[tokio::main]
async fn main() {
    // Ignore the error: in Docker/production env vars are set directly
    // and there is no .env file to load.
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "backend=debug,tower_http=debug".into()),
        )
        .init();

    let config = AppConfig::from_env();

    let pool = db::create_pool(&config.database_url)
        .await
        .expect("failed to connect to Postgres — is it running? see backend/docker-compose.yml");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("failed to run database migrations");

    let user_repository = Arc::new(PostgresUserRepository::new(pool.clone()));

    // Deployment guard: migration 0002 seeded five accounts whose password
    // hash is public knowledge (it is in this repository), and
    // `sqlx::migrate!` runs at every startup — so a deployed database could
    // be carrying a working `client@cerca.com` / `password123` login that
    // hands out a 7-day session (GAP-113). Migration 0011 nulls those
    // hashes, which is why this runs *after* migrating: an up-to-date
    // database passes, and one that somehow reintroduced the hash refuses
    // to serve traffic instead of quietly accepting logins.
    if config.is_production() && config.payments_mode == "fake" {
        panic!(
            "refusing to start with APP_ENV=production and PAYMENTS_MODE=fake — \
             fee payments would be simulated with no money collected. \
             Wire a real payment adapter or leave PAYMENTS_MODE unset in production. \
             See GAP-14 in docs/qa/plan-de-solucion-vacios.md."
        );
    }

    if config.is_production() {
        // `UserRepository` has to be in scope for the trait method.
        use backend::features::auth::domain::UserRepository as _;

        let still_seeded = user_repository
            .count_with_password_hash(backend::features::auth::domain::DEMO_SEED_PASSWORD_HASH)
            .await
            .expect("could not check for leftover demo accounts");

        if still_seeded > 0 {
            panic!(
                "refusing to start with APP_ENV=production: {still_seeded} account(s) still use the \
                 publicly-known demo password seeded by migration 0002. Run the migrations (0011 \
                 nulls those hashes) or set a real password for every account in question. \
                 See GAP-113 in docs/qa/plan-de-solucion-vacios.md."
            );
        }
    }

    // Read before `config.storage` is moved out below.
    let is_production = config.is_production();

    let object_storage: Arc<dyn ObjectStorage> = match config.storage {
        Some(storage) => Arc::new(S3ObjectStorage::new(storage)),
        None => {
            tracing::warn!("object storage is not configured — technician document uploads will answer 503");
            Arc::new(UnconfiguredObjectStorage)
        }
    };

    let payment_gateway: Arc<dyn backend::features::job::application::PaymentGateway> =
        match (config.payments_mode.as_str(), &config.culqi_secret_key, &config.culqi_public_key) {
            ("fake", _, _) => Arc::new(FakePaymentGateway),
            ("culqi", Some(secret), Some(_)) => {
                if is_production && secret.starts_with("sk_test_") {
                    panic!("refusing to start with APP_ENV=production and a Culqi *test* secret key");
                }
                Arc::new(CulqiPaymentGateway::new(secret.clone()))
            }
            ("culqi", _, _) => panic!(
                "PAYMENTS_MODE=culqi needs CULQI_SECRET_KEY and CULQI_PUBLIC_KEY"
            ),
            (mode, _, _) => {
                tracing::warn!("PAYMENTS_MODE={mode} — credit purchases will answer 503");
                Arc::new(UnconfiguredPaymentGateway)
            }
        };

    let identity_verifier: Arc<dyn IdentityVerifier> = if config.google_client_ids.is_empty() {
        tracing::warn!("GOOGLE_CLIENT_IDS is not set — sign-in with Google will answer 503");
        Arc::new(UnconfiguredIdentityVerifier)
    } else {
        Arc::new(GoogleIdentityVerifier::new(config.google_client_ids.clone()))
    };

    // A key that is set but unusable stops the server: silently sending
    // nothing would look exactly like "nobody has notifications on".
    let push_sender: Arc<dyn PushSender> = match &config.fcm_service_account_json {
        Some(raw) => {
            let fcm = FcmConfig::from_json(raw).unwrap_or_else(|e| panic!("{e}"));
            tracing::info!(project = %fcm.project_id, "push notifications go through FCM");
            Arc::new(FcmPushSender::new(fcm).unwrap_or_else(|e| panic!("{e}")))
        }
        None => {
            tracing::warn!("FCM_SERVICE_ACCOUNT_JSON is not set — push notifications are off");
            Arc::new(UnconfiguredPushSender)
        }
    };

    // Email codes unlock accounts, so in production they are sent or the
    // server does not start; printing them to the log is for a laptop.
    let email_sender: Arc<dyn backend::shared::email::EmailSender> =
        match (&config.resend_api_key, &config.email_from) {
            (Some(key), Some(from)) => Arc::new(backend::shared::email::ResendEmailSender::new(key.clone(), from.clone())),
            _ if is_production => panic!(
                "refusing to start with APP_ENV=production without RESEND_API_KEY and EMAIL_FROM: \
                 password recovery and the Libro de Reclamaciones copies would silently not be sent"
            ),
            _ => {
                tracing::warn!("RESEND_API_KEY/EMAIL_FROM not set — emails (with their codes) are written to this log");
                Arc::new(backend::shared::email::LogEmailSender)
            }
        };

    let state = AppState {
        user_repository,
        password_hasher: Arc::new(Argon2PasswordHasher),
        token_service: Arc::new(JwtTokenService::new(&config.jwt_secret)),
        identity_verifier,
        technician_repository: Arc::new(PostgresTechnicianRepository::new(pool.clone())),
        client_repository: Arc::new(PostgresClientRepository::new(pool.clone())),
        job_repository: Arc::new(PostgresJobRepository::new(pool.clone())),
        payment_gateway,
        credit_repository: Arc::new(PostgresCreditRepository::new(pool.clone())),
        payments_public: PaymentsPublicConfig {
            mode: config.payments_mode.clone(),
            culqi_public_key: config.culqi_public_key.clone(),
        },
        chat_repository: Arc::new(PostgresChatRepository::new(pool.clone())),
        tracking_repository: Arc::new(PostgresTrackingRepository::new(pool.clone())),
        object_storage,
        device_token_repository: Arc::new(PostgresDeviceTokenRepository::new(pool.clone())),
        push_sender,
        account_repository: Arc::new(backend::features::account::infrastructure::PostgresAccountRepository::new(pool.clone())),
        email_sender,
        report_repository: Arc::new(backend::features::moderation::PostgresReportRepository::new(pool.clone())),
        complaint_repository: Arc::new(backend::features::legal::complaints::PostgresComplaintRepository::new(pool)),
        complaints_inbox: config.complaints_inbox.clone(),
        reports_inbox: config.reports_inbox.clone(),
        culqi_webhook_secret: config.culqi_webhook_secret.clone(),
    };

    // Ends auctions, direct requests and active jobs that lapsed (MVP-11),
    // every few minutes, for the life of the process.
    backend::features::job::application::ExpireJobsUseCase::new(
        state.job_repository.clone(),
        backend::features::notifications::application::Notifier::from_state(&state),
    )
    .spawn();

    // Settles credit purchases Culqi left uncertain (MVP-16). Only Culqi can
    // be asked about a charge, so there is nothing to sweep otherwise.
    if config.payments_mode == "culqi" {
        if config.culqi_webhook_secret.is_none() {
            tracing::warn!("CULQI_WEBHOOK_SECRET is not set — /webhooks/culqi accepts any caller (it still reads every charge back from Culqi)");
        }
        backend::features::credits::application::ReconcilePurchasesUseCase::new(
            state.credit_repository.clone(),
            state.payment_gateway.clone(),
        )
        .spawn();
    }

    backend::shared::rate_limit::set_trusted_proxy_hops(config.trusted_proxy_hops);
    let app = routes::app_router(state, &config.cors_allowed_origins);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.port))
        .await
        .expect("failed to bind to port");

    tracing::info!("listening on port {}", config.port);

    // `into_make_service_with_connect_info` is what puts the peer address
    // into the request extensions, which is how the rate limiter tells
    // callers apart. Without it every request would share one bucket and
    // the first burst would lock out everybody — see
    // `shared::rate_limit::enforce`.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .expect("server error");
}
