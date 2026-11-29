//! Week 6 of the MVP plan (docs/qa/vacios-mvp.md):
//!
//! * MVP-16: credit purchases Culqi left uncertain are settled by its
//!   webhook or by the sweep, reading the charge back from Culqi, once.
//! * MVP-13: "Reportar un problema" and suspending an account.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use backend::features::account::infrastructure::PostgresAccountRepository;
use backend::features::auth::domain::{SUSPENDED_CODE, SUSPENDED_MESSAGE};
use backend::features::auth::infrastructure::{
    Argon2PasswordHasher, JwtTokenService, PostgresUserRepository, UnconfiguredIdentityVerifier,
};
use backend::features::chat::infrastructure::PostgresChatRepository;
use backend::features::client::infrastructure::PostgresClientRepository;
use backend::features::credits::application::ReconcilePurchasesUseCase;
use backend::features::credits::domain::WELCOME_CREDITS;
use backend::features::credits::infrastructure::PostgresCreditRepository;
use backend::features::job::application::{
    ChargeFound, ChargeLookup, PaymentCapture, PaymentError, PaymentGateway, TokenCharge,
};
use backend::features::job::infrastructure::PostgresJobRepository;
use backend::features::legal::complaints::PostgresComplaintRepository;
use backend::features::moderation::suspension;
use backend::features::moderation::PostgresReportRepository;
use backend::features::notifications::infrastructure::{PostgresDeviceTokenRepository, UnconfiguredPushSender};
use backend::features::technician::infrastructure::{PostgresTechnicianRepository, UnconfiguredObjectStorage};
use backend::features::tracking::infrastructure::PostgresTrackingRepository;
use backend::routes::app_router;
use backend::shared::email::RecordingEmailSender;
use backend::state::AppState;

const TEST_JWT_SECRET: &str = "test-secret-for-reports-and-reconciliation";
const PASSWORD: &str = "contraseña-segura-1";
const WEBHOOK_SECRET: &str = "webhook-token-de-prueba";
const REPORTS_INBOX: &str = "reportes@cerca.test";

/// Culqi as the reconciliation sees it: every charge request times out
/// (which is what leaves a purchase pending), and the charges it "has" are
/// whatever the test put there.
#[derive(Default)]
struct StubCulqi {
    charges: Mutex<HashMap<Uuid, ChargeFound>>,
    lookups: Mutex<Vec<ChargeLookup>>,
}

impl StubCulqi {
    fn has_charge(&self, purchase_id: Uuid, charge: ChargeFound) {
        self.charges.lock().unwrap().insert(purchase_id, charge);
    }
}

#[async_trait]
impl PaymentGateway for StubCulqi {
    async fn capture_fee(&self, _: i32, _: &str, _: Uuid) -> Result<PaymentCapture, PaymentError> {
        Err(PaymentError::Unavailable)
    }

    async fn charge_token(&self, _charge: &TokenCharge) -> Result<PaymentCapture, PaymentError> {
        Err(PaymentError::Unavailable)
    }

    async fn find_charge(&self, lookup: &ChargeLookup) -> Result<Option<ChargeFound>, PaymentError> {
        self.lookups.lock().unwrap().push(lookup.clone());
        let charges = self.charges.lock().unwrap();
        match &lookup.charge_id {
            // `GET /v2/charges/{id}`: whichever charge has that id.
            Some(id) => Ok(charges.values().find(|c| &c.gateway_reference == id).cloned()),
            // The search: the charge tagged with this purchase.
            None => Ok(charges.get(&lookup.purchase_id).cloned()),
        }
    }
}

fn paid(purchase_id: Uuid, charge_id: &str, amount_cents: i64) -> ChargeFound {
    ChargeFound {
        gateway_reference: charge_id.to_string(),
        amount_cents,
        currency: "PEN".to_string(),
        purchase_id: Some(purchase_id),
        succeeded: true,
    }
}

struct World {
    pool: PgPool,
    culqi: Arc<StubCulqi>,
    email: Arc<RecordingEmailSender>,
}

type Caller = Option<String>;

impl World {
    fn new(pool: PgPool) -> Self {
        Self { pool, culqi: Arc::default(), email: Arc::default() }
    }

    fn state(&self) -> AppState {
        let pool = self.pool.clone();
        AppState {
            user_repository: Arc::new(PostgresUserRepository::new(pool.clone())),
            password_hasher: Arc::new(Argon2PasswordHasher),
            token_service: Arc::new(JwtTokenService::new(TEST_JWT_SECRET)),
            identity_verifier: Arc::new(UnconfiguredIdentityVerifier),
            technician_repository: Arc::new(PostgresTechnicianRepository::new(pool.clone())),
            client_repository: Arc::new(PostgresClientRepository::new(pool.clone())),
            job_repository: Arc::new(PostgresJobRepository::new(pool.clone())),
            payment_gateway: self.culqi.clone(),
            credit_repository: Arc::new(PostgresCreditRepository::new(pool.clone())),
            payments_public: backend::features::credits::application::PaymentsPublicConfig {
                mode: "culqi".to_string(),
                culqi_public_key: Some("pk_test_x".to_string()),
            },
            chat_repository: Arc::new(PostgresChatRepository::new(pool.clone())),
            tracking_repository: Arc::new(PostgresTrackingRepository::new(pool.clone())),
            object_storage: Arc::new(UnconfiguredObjectStorage),
            device_token_repository: Arc::new(PostgresDeviceTokenRepository::new(pool.clone())),
            push_sender: Arc::new(UnconfiguredPushSender),
            account_repository: Arc::new(PostgresAccountRepository::new(pool.clone())),
            email_sender: self.email.clone(),
            report_repository: Arc::new(PostgresReportRepository::new(pool.clone())),
            complaint_repository: Arc::new(PostgresComplaintRepository::new(pool)),
            complaints_inbox: None,
            reports_inbox: Some(REPORTS_INBOX.to_string()),
            culqi_webhook_secret: Some(WEBHOOK_SECRET.to_string()),
        }
    }

    async fn call(&self, token: &Caller, method: &str, uri: &str, body: Option<&str>) -> (StatusCode, serde_json::Value) {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some(token) = token {
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        if body.is_some() {
            req = req.header("Content-Type", "application/json");
        }
        let response = app_router(self.state(), &[])
            .oneshot(req.body(body.map(|b| Body::from(b.to_string())).unwrap_or_else(Body::empty)).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let json = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| serde_json::Value::String(String::from_utf8_lossy(&bytes).into()));
        (status, json)
    }

    /// Signs up through the API and returns `(user_id, token)`.
    async fn sign_up(&self, email: &str, role: &str) -> (Uuid, Caller) {
        let body = serde_json::json!({
            "email": email, "password": PASSWORD, "name": "Rosa Quispe", "role": role, "accept_terms": true,
        });
        let (status, json) = self.call(&None, "POST", "/auth/register", Some(&body.to_string())).await;
        assert_eq!(status, StatusCode::CREATED, "{json}");
        (json["user"]["id"].as_str().unwrap().parse().unwrap(), Some(json["token"].as_str().unwrap().to_string()))
    }

    /// A verified technician, signed up through the API. Returns
    /// `(user_id, profile_id, token)`.
    async fn technician(&self, email: &str) -> (Uuid, i32, Caller) {
        let (user, token) = self.sign_up(email, "technician").await;
        let (profile,): (i32,) = sqlx::query_as(
            "INSERT INTO technician_profiles (user_id, oficio, is_verified, categories, districts) \
             VALUES ($1, 'Gasfitero', TRUE, '{gasfiteria}', '{miraflores}') RETURNING id",
        )
        .bind(user)
        .fetch_one(&self.pool)
        .await
        .unwrap();
        (user, profile, token)
    }

    async fn login(&self, email: &str) -> (StatusCode, serde_json::Value) {
        let body = serde_json::json!({ "email": email, "password": PASSWORD });
        self.call(&None, "POST", "/auth/login", Some(&body.to_string())).await
    }

    async fn job(&self, client: Uuid, technician_profile: Option<i32>, kind: &str, status: &str) -> Uuid {
        let id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO job_requests (id, client_id, technician_profile_id, job_kind, status, fee_type, fee_amount, fee_paid, title) \
             VALUES ($1, $2, $3, $4, $5, $4, 0, TRUE, 'Fuga en el baño')",
        )
        .bind(id)
        .bind(client)
        .bind(technician_profile)
        .bind(kind)
        .bind(status)
        .execute(&self.pool)
        .await
        .unwrap();
        id
    }

    async fn report(&self, token: &Caller, job: Uuid, reason: &str) -> (StatusCode, serde_json::Value) {
        let body = serde_json::json!({ "reason": reason, "detail": "No llegó y no contesta el teléfono." });
        self.call(token, "POST", &format!("/jobs/{job}/reports"), Some(&body.to_string())).await
    }

    async fn webhook(&self, token: Option<&str>, event: serde_json::Value) -> (StatusCode, serde_json::Value) {
        let uri = match token {
            Some(token) => format!("/webhooks/culqi?token={token}"),
            None => "/webhooks/culqi".to_string(),
        };
        self.call(&None, "POST", &uri, Some(&event.to_string())).await
    }

    /// A purchase the app attempted while Culqi timed out: left pending.
    async fn pending_purchase(&self, token: &Caller) -> Uuid {
        let purchase_id = Uuid::new_v4();
        let body = serde_json::json!({ "purchase_id": purchase_id, "pack_id": "pack_5", "source_id": "tkn_test_1" });
        let (status, json) = self.call(token, "POST", "/technician/credits/purchases", Some(&body.to_string())).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{json}");
        assert_eq!(self.purchase_status(purchase_id).await, "pending");
        purchase_id
    }

    async fn purchase_status(&self, id: Uuid) -> String {
        let (status,): (String,) = sqlx::query_as("SELECT status FROM credit_purchases WHERE id = $1")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .unwrap();
        status
    }

    async fn purchase_amount(&self, id: Uuid) -> i64 {
        let (cents,): (i32,) = sqlx::query_as("SELECT amount_cents FROM credit_purchases WHERE id = $1")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .unwrap();
        i64::from(cents)
    }

    async fn balance(&self, token: &Caller) -> i64 {
        let (status, json) = self.call(token, "GET", "/technician/credits", None).await;
        assert_eq!(status, StatusCode::OK, "{json}");
        json["wallet"]["balance"].as_i64().unwrap()
    }
}

/// A Culqi event as its webhook sends it: `data` is a JSON *string*.
fn charge_event(charge_id: &str, purchase_id: Uuid) -> serde_json::Value {
    let charge = serde_json::json!({
        "object": "charge", "id": charge_id, "amount": 999999,
        "outcome": { "type": "venta_exitosa" }, "metadata": { "purchase_id": purchase_id.to_string() },
    });
    serde_json::json!({ "object": "event", "type": "charge.creation.succeeded", "data": charge.to_string() })
}

// ---- MVP-16: reconciliation ---------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn a_pending_purchase_is_completed_by_the_culqi_webhook_once(pool: PgPool) {
    let world = World::new(pool);
    let (_, _, token) = world.technician("tecnico@example.com").await;
    let purchase = world.pending_purchase(&token).await;
    assert_eq!(world.balance(&token).await, i64::from(WELCOME_CREDITS));

    world.culqi.has_charge(purchase, paid(purchase, "chr_test_ok", world.purchase_amount(purchase).await));
    let (status, json) = world.webhook(Some(WEBHOOK_SECRET), charge_event("chr_test_ok", purchase)).await;
    assert_eq!(status, StatusCode::OK, "{json}");
    assert_eq!(json["result"], "credited");

    // Culqi retries webhooks; the sweep may find it too.
    let (_, json) = world.webhook(Some(WEBHOOK_SECRET), charge_event("chr_test_ok", purchase)).await;
    assert_eq!(json["result"], "already_settled");
    let report = ReconcilePurchasesUseCase::new(
        Arc::new(PostgresCreditRepository::new(world.pool.clone())),
        world.culqi.clone(),
    )
    .sweep()
    .await
    .unwrap();
    assert_eq!(report.credited, 0);

    assert_eq!(world.balance(&token).await, i64::from(WELCOME_CREDITS) + 5, "credited exactly once");
    let (by, reference): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT reconciled_by, gateway_reference FROM credit_purchases WHERE id = $1")
            .bind(purchase)
            .fetch_one(&world.pool)
            .await
            .unwrap();
    assert_eq!(by.as_deref(), Some("webhook"));
    assert_eq!(reference.as_deref(), Some("chr_test_ok"));

    // The app's retry with the same id, which used to answer "pending"
    // forever, now answers what happened.
    let body = serde_json::json!({ "purchase_id": purchase, "pack_id": "pack_5", "source_id": "tkn_test_1" });
    let (status, json) = world.call(&token, "POST", "/technician/credits/purchases", Some(&body.to_string())).await;
    assert_eq!(status, StatusCode::CREATED, "{json}");
    assert_eq!(json["status"], "paid");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_webhook_is_only_a_hint_and_credits_nothing_culqi_does_not_confirm(pool: PgPool) {
    let world = World::new(pool);
    let (_, _, token) = world.technician("tecnico@example.com").await;
    let purchase = world.pending_purchase(&token).await;
    let amount = world.purchase_amount(purchase).await;

    // A forged event: Culqi has no such charge.
    let (status, json) = world.webhook(Some(WEBHOOK_SECRET), charge_event("chr_forged", purchase)).await;
    assert_eq!(status, StatusCode::OK, "{json}");
    assert_eq!(json["result"], "not_charged");

    // A real charge, but for another purchase, pointed at this one.
    let other = Uuid::new_v4();
    world.culqi.has_charge(other, paid(other, "chr_someone_elses", amount));
    let (_, json) = world.webhook(Some(WEBHOOK_SECRET), charge_event("chr_someone_elses", purchase)).await;
    assert_eq!(json["result"], "mismatch");

    // Ours, but for less than the pack costs.
    world.culqi.has_charge(purchase, paid(purchase, "chr_cheap", 100));
    let (_, json) = world.webhook(Some(WEBHOOK_SECRET), charge_event("chr_cheap", purchase)).await;
    assert_eq!(json["result"], "mismatch");

    // Ours, declined.
    world.culqi.has_charge(purchase, ChargeFound { succeeded: false, ..paid(purchase, "chr_declined", amount) });
    let (_, json) = world.webhook(Some(WEBHOOK_SECRET), charge_event("chr_declined", purchase)).await;
    assert_eq!(json["result"], "not_charged");

    assert_eq!(world.purchase_status(purchase).await, "pending", "nothing settled it either way");
    assert_eq!(world.balance(&token).await, i64::from(WELCOME_CREDITS));
}

#[sqlx::test(migrations = "./migrations")]
async fn the_webhook_needs_its_token_and_ignores_what_is_not_a_tagged_charge(pool: PgPool) {
    let world = World::new(pool);
    let purchase = Uuid::new_v4();

    assert_eq!(world.webhook(None, charge_event("chr_1", purchase)).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(world.webhook(Some("wrong"), charge_event("chr_1", purchase)).await.0, StatusCode::UNAUTHORIZED);
    assert!(world.culqi.lookups.lock().unwrap().is_empty(), "Culqi was asked on a stranger's behalf");

    let order = serde_json::json!({ "type": "order.status.changed", "data": "{\"object\":\"order\",\"id\":\"ord_1\"}" });
    let (status, json) = world.webhook(Some(WEBHOOK_SECRET), order).await;
    assert_eq!(status, StatusCode::OK, "Culqi must not keep retrying events we do not use");
    assert_eq!(json["result"], "ignored");

    let (_, json) = world.webhook(Some(WEBHOOK_SECRET), charge_event("chr_1", purchase)).await;
    assert_eq!(json["result"], "unknown_purchase");
}

#[sqlx::test(migrations = "./migrations")]
async fn the_sweep_settles_stale_pending_purchases_and_leaves_recent_ones(pool: PgPool) {
    let world = World::new(pool);
    let (_, _, token) = world.technician("tecnico@example.com").await;
    let stale = world.pending_purchase(&token).await;
    let recent = world.pending_purchase(&token).await;
    sqlx::query("UPDATE credit_purchases SET created_at = now() - interval '20 minutes' WHERE id = $1")
        .bind(stale)
        .execute(&world.pool)
        .await
        .unwrap();
    let amount = world.purchase_amount(stale).await;
    world.culqi.has_charge(stale, paid(stale, "chr_stale", amount));
    world.culqi.has_charge(recent, paid(recent, "chr_recent", amount));

    let report = ReconcilePurchasesUseCase::new(
        Arc::new(PostgresCreditRepository::new(world.pool.clone())),
        world.culqi.clone(),
    )
    .sweep()
    .await
    .unwrap();

    assert_eq!((report.checked, report.credited), (1, 1));
    assert_eq!(world.purchase_status(stale).await, "paid");
    assert_eq!(world.purchase_status(recent).await, "pending", "may still be in flight");
    let lookup = world.culqi.lookups.lock().unwrap().last().cloned().unwrap();
    assert_eq!(lookup.charge_id, None, "the sweep searches; it has no charge id");
    assert_eq!(lookup.email.as_deref(), Some("tecnico@example.com"));
}

// ---- MVP-13: reports -------------------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn the_client_reports_the_technician_of_their_job_and_the_team_is_told(pool: PgPool) {
    let world = World::new(pool);
    let (client, client_token) = world.sign_up("cliente@example.com", "client").await;
    let (technician, profile, technician_token) = world.technician("tecnico@example.com").await;
    let job = world.job(client, Some(profile), "direct", "active").await;

    let (status, json) = world.report(&client_token, job, "no_show").await;
    assert_eq!(status, StatusCode::CREATED, "{json}");
    let (target, reason): (Uuid, String) = sqlx::query_as("SELECT target_user_id, reason FROM reports WHERE id = $1")
        .bind(json["id"].as_i64().unwrap())
        .fetch_one(&world.pool)
        .await
        .unwrap();
    assert_eq!((target, reason.as_str()), (technician, "no_show"));

    let email = world.email.last_to(REPORTS_INBOX).expect("the team was not emailed");
    assert!(email.subject.contains("No se presentó"), "{}", email.subject);
    assert!(email.body.contains("tecnico@example.com") && email.body.contains("No llegó"), "{}", email.body);

    // The other way round works too, and a safety report is flagged.
    let (status, _) = world.report(&technician_token, job, "safety").await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(world.email.last_to(REPORTS_INBOX).unwrap().subject.starts_with("[URGENTE]"));

    // A second open report on the same job adds nothing.
    let (status, json) = world.report(&client_token, job, "fraud").await;
    assert_eq!(status, StatusCode::CONFLICT, "{json}");
}

#[sqlx::test(migrations = "./migrations")]
async fn only_the_people_of_a_job_can_report_it_and_only_once_someone_is_assigned(pool: PgPool) {
    let world = World::new(pool);
    let (client, client_token) = world.sign_up("cliente@example.com", "client").await;
    let (_, profile, _) = world.technician("tecnico@example.com").await;
    let (_, _, stranger_token) = world.technician("otro@example.com").await;

    let job = world.job(client, Some(profile), "direct", "active").await;
    assert_eq!(world.report(&stranger_token, job, "fraud").await.0, StatusCode::NOT_FOUND);

    let auction = world.job(client, None, "bidding", "pending").await;
    let (status, json) = world.report(&client_token, auction, "other").await;
    assert_eq!(status, StatusCode::CONFLICT, "{json}");

    let body = r#"{"reason":"porque si"}"#;
    let (status, _) = world.call(&client_token, "POST", &format!("/jobs/{job}/reports"), Some(body)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

// ---- MVP-13 and MVP-22: suspension ---------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn a_suspended_user_is_refused_with_a_valid_token_and_at_login(pool: PgPool) {
    let world = World::new(pool);
    let (client, token) = world.sign_up("cliente@example.com", "client").await;
    assert_eq!(world.call(&token, "GET", "/me", None).await.0, StatusCode::OK);

    suspension::suspend(&world.pool, client, "Reporte #1: insultos en el chat").await.unwrap().unwrap();

    let (status, json) = world.call(&token, "GET", "/me", None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(json["error"], SUSPENDED_MESSAGE, "as JSON, so the app can show it");
    assert_eq!(json["code"], SUSPENDED_CODE);
    let (status, json) = world.login("cliente@example.com").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(json["error"], SUSPENDED_MESSAGE);
    assert_eq!(json["code"], SUSPENDED_CODE);

    assert!(suspension::lift_suspension(&world.pool, client).await.unwrap());
    assert_eq!(world.call(&token, "GET", "/me", None).await.0, StatusCode::OK);
    assert_eq!(world.login("cliente@example.com").await.0, StatusCode::OK);
}

#[sqlx::test(migrations = "./migrations")]
async fn suspending_a_technician_ends_the_work_not_yet_started_and_takes_them_off_the_directory(pool: PgPool) {
    let world = World::new(pool);
    let (client, client_token) = world.sign_up("cliente@example.com", "client").await;
    let (technician, profile, _) = world.technician("tecnico@example.com").await;

    let auction = world.job(client, None, "bidding", "pending").await;
    sqlx::query("INSERT INTO job_offers (job_request_id, technician_profile_id, price, eta) VALUES ($1, $2, 80, 'hoy')")
        .bind(auction)
        .bind(profile)
        .execute(&world.pool)
        .await
        .unwrap();
    let direct = world.job(client, Some(profile), "direct", "pending").await;
    let active = world.job(client, Some(profile), "direct", "active").await;

    let listed = |providers: serde_json::Value| {
        providers["technicians"].as_array().unwrap().iter().any(|t| t["id"] == profile)
    };
    assert!(listed(world.call(&client_token, "GET", "/providers", None).await.1));

    let summary = suspension::suspend(&world.pool, technician, "Reporte #2").await.unwrap().unwrap();
    assert_eq!(summary.removed_offers, 1);
    assert_eq!(summary.cancelled_jobs, 1);
    assert!(summary.lost_verification);
    assert_eq!(summary.active_jobs, vec![active], "a job under way is left for the reviewer");

    let (status, reason): (String, Option<String>) =
        sqlx::query_as("SELECT status, cancellation_reason FROM job_requests WHERE id = $1")
            .bind(direct)
            .fetch_one(&world.pool)
            .await
            .unwrap();
    assert_eq!(status, "cancelled");
    assert_eq!(reason.as_deref(), Some("El técnico ya no está disponible"));

    assert!(!listed(world.call(&client_token, "GET", "/providers", None).await.1), "still in the directory");

    // A new direct request to them is refused like one to any unverified technician.
    let body = serde_json::json!({
        "job_kind": "direct", "technician_profile_id": profile, "title": "Otra fuga",
        "category": "gasfiteria", "district": "miraflores", "address": "Av. Larco 123",
    });
    let (status, json) = world.call(&client_token, "POST", "/jobs", Some(&body.to_string())).await;
    assert!(status == StatusCode::CONFLICT || status == StatusCode::FORBIDDEN, "{status} {json}");

    // Lifting the suspension does not hand the verification back.
    assert!(suspension::lift_suspension(&world.pool, technician).await.unwrap());
    let (verified,): (bool,) = sqlx::query_as("SELECT is_verified FROM technician_profiles WHERE id = $1")
        .bind(profile)
        .fetch_one(&world.pool)
        .await
        .unwrap();
    assert!(!verified);
}
