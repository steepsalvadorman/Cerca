//! Week 3 of the MVP plan (docs/qa/vacios-mvp.md): push notifications and
//! the technician's phone.
//!
//! * MVP-01: nobody learned that anything had happened unless they had the
//!   right screen open. The six events now reach the other participant.
//! * Decision 11: the technician gives a mobile number, which only the
//!   client of an active job gets to see.

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use backend::features::auth::application::TokenService;
use backend::features::auth::domain::Role;
use backend::features::auth::infrastructure::{
    Argon2PasswordHasher, JwtTokenService, PostgresUserRepository, UnconfiguredIdentityVerifier,
};
use backend::features::chat::infrastructure::PostgresChatRepository;
use backend::features::client::infrastructure::PostgresClientRepository;
use backend::features::credits::infrastructure::PostgresCreditRepository;
use backend::features::job::infrastructure::{FakePaymentGateway, PostgresJobRepository};
use backend::features::notifications::domain::PushMessage;
use backend::features::notifications::infrastructure::{PostgresDeviceTokenRepository, RecordingPushSender};
use backend::features::technician::infrastructure::{
    PostgresTechnicianRepository, UnconfiguredObjectStorage,
};
use backend::features::tracking::infrastructure::PostgresTrackingRepository;
use backend::routes::app_router;
use backend::state::AppState;

const TEST_JWT_SECRET: &str = "test-secret-for-push-notifications";

/// The app under test, with a sender that records instead of sending.
struct World {
    pool: PgPool,
    push: Arc<RecordingPushSender>,
}

impl World {
    fn new(pool: PgPool) -> Self {
        Self::with_sender(pool, RecordingPushSender::default())
    }

    fn with_sender(pool: PgPool, sender: RecordingPushSender) -> Self {
        Self { pool, push: Arc::new(sender) }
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
            payment_gateway: Arc::new(FakePaymentGateway),
            credit_repository: Arc::new(PostgresCreditRepository::new(pool.clone())),
            payments_public: backend::features::credits::application::PaymentsPublicConfig {
                mode: "fake".to_string(),
                culqi_public_key: None,
            },
            chat_repository: Arc::new(PostgresChatRepository::new(pool.clone())),
            tracking_repository: Arc::new(PostgresTrackingRepository::new(pool.clone())),
            object_storage: Arc::new(UnconfiguredObjectStorage),
            device_token_repository: Arc::new(PostgresDeviceTokenRepository::new(pool.clone())),
            push_sender: self.push.clone(),
            account_repository: Arc::new(backend::features::account::infrastructure::PostgresAccountRepository::new(pool.clone())),
            email_sender: Arc::new(backend::shared::email::UnconfiguredEmailSender),
            report_repository: Arc::new(backend::features::moderation::PostgresReportRepository::new(pool.clone())),
            complaint_repository: Arc::new(backend::features::legal::complaints::PostgresComplaintRepository::new(pool.clone())),
            complaints_inbox: None,
            reports_inbox: None,
            culqi_webhook_secret: None,
        }
    }

    async fn call(&self, who: Option<(Uuid, Role)>, method: &str, uri: &str, body: Option<String>) -> (StatusCode, serde_json::Value) {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some((id, role)) = who {
            let token = JwtTokenService::new(TEST_JWT_SECRET).issue(id, role).unwrap();
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        if body.is_some() {
            req = req.header("Content-Type", "application/json");
        }
        let response = app_router(self.state(), &[])
            .oneshot(req.body(body.map(Body::from).unwrap_or_else(Body::empty)).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null))
    }

    async fn user(&self, role: &str) -> Uuid {
        let id = Uuid::new_v4();
        sqlx::query("INSERT INTO users (id, email, name, role, password_hash) VALUES ($1, $2, 'Persona', $3, 'hash')")
            .bind(id)
            .bind(format!("{id}@test.local"))
            .bind(role)
            .execute(&self.pool)
            .await
            .unwrap();
        id
    }

    /// A verified plumber in Miraflores with credits. `(user_id, profile_id)`.
    async fn technician(&self, phone: Option<&str>) -> (Uuid, i32) {
        let user_id = self.user("technician").await;
        let (profile_id,): (i32,) = sqlx::query_as(
            "INSERT INTO technician_profiles (user_id, oficio, categories, districts, is_verified, phone) \
             VALUES ($1, 'Gasfitero', ARRAY['gasfiteria'], ARRAY['miraflores'], TRUE, $2) RETURNING id",
        )
        .bind(user_id)
        .bind(phone)
        .fetch_one(&self.pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO credit_ledger (technician_profile_id, delta, reason) VALUES ($1, 5, 'adjustment')")
            .bind(profile_id)
            .execute(&self.pool)
            .await
            .unwrap();
        (user_id, profile_id)
    }

    async fn register_device(&self, user: (Uuid, Role), token: &str) {
        let body = format!(r#"{{"token":"{token}","platform":"android"}}"#);
        let (status, json) = self.call(Some(user), "POST", "/me/devices", Some(body)).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{json}");
    }

    async fn create_job(&self, client: Uuid, body: &str) -> Uuid {
        let (status, json) = self.call(Some((client, Role::Client)), "POST", "/jobs", Some(body.to_string())).await;
        assert_eq!(status, StatusCode::CREATED, "{json}");
        json["id"].as_str().unwrap().parse().unwrap()
    }

    async fn direct_job(&self, client: Uuid, profile_id: i32) -> Uuid {
        self.create_job(
            client,
            &format!(
                r#"{{"job_kind":"direct","technician_profile_id":{profile_id},"title":"Gasfitería: fuga","category":"gasfiteria","district":"miraflores"}}"#
            ),
        )
        .await
    }

    async fn bidding_job(&self, client: Uuid) -> Uuid {
        self.create_job(
            client,
            r#"{"job_kind":"bidding","title":"Gasfitería: caño roto","category":"gasfiteria","district":"miraflores"}"#,
        )
        .await
    }

    /// Messages delivered to `token`. Sending runs in the background, so
    /// this waits until `expected` have arrived (or a second has passed).
    async fn received(&self, token: &str, expected: usize) -> Vec<PushMessage> {
        for _ in 0..50 {
            let got = self.for_token(token);
            if got.len() >= expected {
                return got;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        self.for_token(token)
    }

    fn for_token(&self, token: &str) -> Vec<PushMessage> {
        self.push.sent().into_iter().filter(|(t, _)| t == token).map(|(_, m)| m).collect()
    }

    async fn tokens_in_db(&self) -> Vec<(Uuid, String)> {
        sqlx::query_as("SELECT user_id, token FROM device_tokens ORDER BY token")
            .fetch_all(&self.pool)
            .await
            .unwrap()
    }
}

fn kind(message: &PushMessage) -> &str {
    message.data["type"].as_str()
}

// ---- The six events ----------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn a_direct_request_reaches_the_named_technician(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    let (technician, profile_id) = world.technician(None).await;
    world.register_device((technician, Role::Technician), "tech-phone").await;
    world.register_device((client, Role::Client), "client-phone").await;

    let job = world.direct_job(client, profile_id).await;

    let messages = world.received("tech-phone", 1).await;
    assert_eq!(messages.len(), 1);
    assert_eq!(kind(&messages[0]), "direct_request");
    assert_eq!(messages[0].data["job_id"], job.to_string());
    assert!(messages[0].body.contains("Gasfitería: fuga"), "{:?}", messages[0]);
    assert!(world.received("client-phone", 0).await.is_empty(), "the client caused it");
}

#[sqlx::test(migrations = "./migrations")]
async fn the_client_hears_whether_a_direct_request_was_accepted_or_declined(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    let (technician, profile_id) = world.technician(None).await;
    world.register_device((client, Role::Client), "client-phone").await;
    let as_technician = Some((technician, Role::Technician));

    let accepted = world.direct_job(client, profile_id).await;
    let declined = world.direct_job(client, profile_id).await;
    let (status, _) = world.call(as_technician, "POST", &format!("/jobs/{accepted}/accept"), Some(r#"{"price":80,"eta":"Hoy"}"#.to_string())).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = world.call(as_technician, "POST", &format!("/jobs/{declined}/decline"), None).await;
    assert_eq!(status, StatusCode::OK);

    let messages = world.received("client-phone", 2).await;
    let by_job = |job: Uuid| messages.iter().find(|m| m.data["job_id"] == job.to_string()).unwrap();
    assert_eq!(kind(by_job(accepted)), "direct_accepted");
    assert_eq!(kind(by_job(declined)), "direct_declined");
}

#[sqlx::test(migrations = "./migrations")]
async fn an_offer_reaches_the_client_and_winning_reaches_the_technician(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    let (technician, _) = world.technician(None).await;
    world.register_device((client, Role::Client), "client-phone").await;
    world.register_device((technician, Role::Technician), "tech-phone").await;
    let job = world.bidding_job(client).await;

    let (status, _) = world
        .call(
            Some((technician, Role::Technician)),
            "POST",
            &format!("/jobs/{job}/offers"),
            Some(r#"{"price":90,"eta":"Hoy"}"#.to_string()),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);

    let to_client = world.received("client-phone", 1).await;
    assert_eq!(kind(&to_client[0]), "offer_received");

    let (_, offers) = world.call(Some((client, Role::Client)), "GET", &format!("/jobs/{job}/offers"), None).await;
    let offer_id = offers[0]["id"].as_i64().unwrap();
    let (status, _) = world
        .call(
            Some((client, Role::Client)),
            "POST",
            &format!("/jobs/{job}/offers/choose"),
            Some(format!(r#"{{"offer_id":{offer_id}}}"#)),
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    let to_technician = world.received("tech-phone", 1).await;
    assert_eq!(to_technician.len(), 1, "posting the job itself notifies nobody");
    assert_eq!(kind(&to_technician[0]), "offer_chosen");
    assert_eq!(to_technician[0].title, "¡Ganaste el trabajo!");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_chat_message_reaches_the_other_participant_only(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    let (technician, profile_id) = world.technician(None).await;
    world.register_device((client, Role::Client), "client-phone").await;
    world.register_device((technician, Role::Technician), "tech-phone").await;
    let job = world.direct_job(client, profile_id).await;
    world.received("tech-phone", 1).await; // the direct request itself

    let (status, _) = world
        .call(
            Some((client, Role::Client)),
            "POST",
            &format!("/jobs/{job}/messages"),
            Some(r#"{"text":"¿Puede venir hoy a las 4?"}"#.to_string()),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);

    let to_technician = world.received("tech-phone", 2).await;
    let message = to_technician.iter().find(|m| kind(m) == "new_message").unwrap();
    assert_eq!(message.body, "¿Puede venir hoy a las 4?");
    assert!(world.received("client-phone", 0).await.is_empty(), "nobody is notified of their own message");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_long_message_is_cut_in_the_preview(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    let (technician, profile_id) = world.technician(None).await;
    world.register_device((technician, Role::Technician), "tech-phone").await;
    let job = world.direct_job(client, profile_id).await;

    let long = "a".repeat(500);
    world
        .call(Some((client, Role::Client)), "POST", &format!("/jobs/{job}/messages"), Some(format!(r#"{{"text":"{long}"}}"#)))
        .await;

    let messages = world.received("tech-phone", 2).await;
    let preview = &messages.iter().find(|m| kind(m) == "new_message").unwrap().body;
    assert_eq!(preview.chars().count(), 120);
    assert!(preview.ends_with('…'));
}

#[sqlx::test(migrations = "./migrations")]
async fn cancelling_reaches_the_technician_who_was_on_it(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    let (technician, profile_id) = world.technician(None).await;
    world.register_device((technician, Role::Technician), "tech-phone").await;
    let job = world.direct_job(client, profile_id).await;
    // Sends run in the background, so two events fired back to back may
    // arrive in either order. Wait for the first before causing the next.
    world.received("tech-phone", 1).await;

    let (status, _) = world
        .call(Some((client, Role::Client)), "POST", &format!("/jobs/{job}/cancel"), Some("{}".to_string()))
        .await;
    assert_eq!(status, StatusCode::OK);

    let messages = world.received("tech-phone", 2).await;
    assert_eq!(messages.iter().map(kind).collect::<Vec<_>>(), ["direct_request", "job_cancelled"]);
}

#[sqlx::test(migrations = "./migrations")]
async fn cancelling_an_auction_nobody_won_notifies_nobody(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    world.register_device((client, Role::Client), "client-phone").await;
    let job = world.bidding_job(client).await;

    world.call(Some((client, Role::Client)), "POST", &format!("/jobs/{job}/cancel"), Some("{}".to_string())).await;

    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(world.push.sent().is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_refused_action_notifies_nobody(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    let (technician, profile_id) = world.technician(None).await;
    world.register_device((client, Role::Client), "client-phone").await;
    let job = world.direct_job(client, profile_id).await;

    // Another technician tries to accept a job that names someone else.
    let (intruder, _) = world.technician(None).await;
    let (status, _) = world.call(Some((intruder, Role::Technician)), "POST", &format!("/jobs/{job}/accept"), Some(r#"{"price":80,"eta":"Hoy"}"#.to_string())).await;
    assert!(status.is_client_error());
    let _ = technician;

    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(world.for_token("client-phone").is_empty(), "nothing happened, so nothing is announced");
}

// ---- Devices -------------------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn every_device_of_the_recipient_is_notified(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    let (technician, profile_id) = world.technician(None).await;
    world.register_device((technician, Role::Technician), "phone").await;
    world.register_device((technician, Role::Technician), "tablet").await;

    world.direct_job(client, profile_id).await;

    assert_eq!(world.received("phone", 1).await.len(), 1);
    assert_eq!(world.received("tablet", 1).await.len(), 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_token_moves_to_whoever_signs_in_on_that_phone(pool: PgPool) {
    let world = World::new(pool);
    let first = world.user("client").await;
    let second = world.user("client").await;

    world.register_device((first, Role::Client), "shared-phone").await;
    world.register_device((second, Role::Client), "shared-phone").await;

    assert_eq!(world.tokens_in_db().await, vec![(second, "shared-phone".to_string())]);
}

#[sqlx::test(migrations = "./migrations")]
async fn signing_out_unregisters_only_your_own_device(pool: PgPool) {
    let world = World::new(pool);
    let owner = world.user("client").await;
    let stranger = world.user("client").await;
    world.register_device((owner, Role::Client), "owners-phone").await;

    let body = Some(r#"{"token":"owners-phone"}"#.to_string());
    let (status, _) = world.call(Some((stranger, Role::Client)), "DELETE", "/me/devices", body.clone()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(world.tokens_in_db().await.len(), 1, "a stranger cannot unregister it");

    let (status, _) = world.call(Some((owner, Role::Client)), "DELETE", "/me/devices", body).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(world.tokens_in_db().await.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn an_account_keeps_only_its_five_newest_devices(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    for i in 0..7 {
        world.register_device((client, Role::Client), &format!("device-{i}")).await;
    }

    let tokens: Vec<String> = world.tokens_in_db().await.into_iter().map(|(_, t)| t).collect();
    assert_eq!(tokens, ["device-2", "device-3", "device-4", "device-5", "device-6"]);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_token_the_provider_rejects_is_forgotten(pool: PgPool) {
    let world = World::with_sender(pool, RecordingPushSender::with_invalid_tokens(&["uninstalled"]));
    let client = world.user("client").await;
    let (technician, profile_id) = world.technician(None).await;
    world.register_device((technician, Role::Technician), "uninstalled").await;
    world.register_device((technician, Role::Technician), "current").await;

    world.direct_job(client, profile_id).await;
    world.received("current", 1).await;

    let remaining: Vec<String> = world.tokens_in_db().await.into_iter().map(|(_, t)| t).collect();
    assert_eq!(remaining, ["current"]);
}

#[sqlx::test(migrations = "./migrations")]
async fn device_registration_is_validated_and_needs_a_session(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    let as_client = Some((client, Role::Client));

    for (what, body) in [
        ("plataforma inventada", r#"{"token":"abc","platform":"windows"}"#),
        ("token vacio", r#"{"token":"  ","platform":"android"}"#),
        ("token con espacios", r#"{"token":"a b","platform":"android"}"#),
    ] {
        let (status, _) = world.call(as_client, "POST", "/me/devices", Some(body.to_string())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{what}");
    }

    let (status, _) = world
        .call(None, "POST", "/me/devices", Some(r#"{"token":"abc","platform":"android"}"#.to_string()))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

// ---- The technician's phone ----------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn the_profile_stores_the_phone_normalised_and_only_its_owner_reads_it(pool: PgPool) {
    let world = World::new(pool);
    let (technician, _) = world.technician(None).await;
    let as_technician = Some((technician, Role::Technician));

    let (status, json) = world
        .call(
            as_technician,
            "POST",
            "/technician/profile",
            Some(
                r#"{"oficio":"Gasfitero","price_label":"Desde S/ 60","coverage_km":5,"available_days":["lun"],"categories":["gasfiteria"],"districts":["miraflores"],"phone":"987 654 321"}"#
                    .to_string(),
            ),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{json}");

    let (_, own) = world.call(as_technician, "GET", "/technician/profile", None).await;
    assert_eq!(own["phone"], "+51987654321");
    assert_eq!(own["districts"], serde_json::json!(["miraflores"]), "the public fields are still there");

    let (_, providers) = world.call(None, "GET", "/providers", None).await;
    for listed in providers["technicians"].as_array().unwrap() {
        assert!(listed.get("phone").is_none(), "the provider list must never carry phones");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn the_client_sees_the_phone_only_while_the_job_is_active(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    let (technician, profile_id) = world.technician(Some("+51987654321")).await;
    let job = world.direct_job(client, profile_id).await;
    let as_client = Some((client, Role::Client));
    let as_technician = Some((technician, Role::Technician));

    let (_, pending) = world.call(as_client, "GET", &format!("/jobs/{job}"), None).await;
    assert!(pending.get("technician_phone").is_none(), "no agreement yet");

    world.call(as_technician, "POST", &format!("/jobs/{job}/accept"), Some(r#"{"price":80,"eta":"Hoy"}"#.to_string())).await;
    let (_, active) = world.call(as_client, "GET", &format!("/jobs/{job}"), None).await;
    assert_eq!(active["status"], "active");
    assert_eq!(active["technician_phone"], "+51987654321");

    let (_, own_view) = world.call(as_technician, "GET", &format!("/jobs/{job}"), None).await;
    assert!(own_view.get("technician_phone").is_none(), "the technician does not need their own number");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_bidder_never_sees_anyones_phone(pool: PgPool) {
    let world = World::new(pool);
    let client = world.user("client").await;
    let (bidder, _) = world.technician(Some("+51987654321")).await;
    let job = world.bidding_job(client).await;

    let (status, view) = world.call(Some((bidder, Role::Technician)), "GET", &format!("/jobs/{job}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(view.get("technician_phone").is_none());
    assert!(view.get("address").is_none());
}
