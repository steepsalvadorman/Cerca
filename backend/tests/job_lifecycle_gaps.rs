//! Week 4 of the MVP plan (docs/qa/vacios-mvp.md): the gaps in a job's
//! life once it has started, or failed to.
//!
//! * MVP-09: a technician can withdraw, without a refund, and it counts.
//! * MVP-11: auctions, direct requests and stalled jobs expire.
//! * MVP-12: a direct hire carries a price and an arrival estimate.
//! * MVP-14: a profile without enough reviews is "new", not a 5.0.

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::Utc;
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
use backend::features::job::application::ExpireJobsUseCase;
use backend::features::job::domain::ExpiryReason;
use backend::features::job::infrastructure::{FakePaymentGateway, PostgresJobRepository};
use backend::features::notifications::application::Notifier;
use backend::features::notifications::domain::PushMessage;
use backend::features::notifications::infrastructure::{PostgresDeviceTokenRepository, RecordingPushSender};
use backend::features::technician::infrastructure::{
    PostgresTechnicianRepository, UnconfiguredObjectStorage,
};
use backend::features::tracking::infrastructure::PostgresTrackingRepository;
use backend::routes::app_router;
use backend::state::AppState;

const TEST_JWT_SECRET: &str = "test-secret-for-job-lifecycle-gaps";

struct World {
    pool: PgPool,
    push: Arc<RecordingPushSender>,
}

type Caller = Option<(Uuid, Role)>;

impl World {
    fn new(pool: PgPool) -> Self {
        Self { pool, push: Arc::new(RecordingPushSender::default()) }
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

    async fn call(&self, who: Caller, method: &str, uri: &str, body: Option<&str>) -> (StatusCode, serde_json::Value) {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some((id, role)) = who {
            let token = JwtTokenService::new(TEST_JWT_SECRET).issue(id, role).unwrap();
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
        (status, serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null))
    }

    async fn client(&self) -> Caller {
        Some((self.user("client").await, Role::Client))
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

    /// A verified plumber in Miraflores with 5 credits.
    async fn technician(&self) -> (Caller, i32) {
        let user_id = self.user("technician").await;
        let (profile_id,): (i32,) = sqlx::query_as(
            "INSERT INTO technician_profiles (user_id, oficio, categories, districts, is_verified) \
             VALUES ($1, 'Gasfitero', ARRAY['gasfiteria'], ARRAY['miraflores'], TRUE) RETURNING id",
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO credit_ledger (technician_profile_id, delta, reason) VALUES ($1, 5, 'adjustment')")
            .bind(profile_id)
            .execute(&self.pool)
            .await
            .unwrap();
        (Some((user_id, Role::Technician)), profile_id)
    }

    async fn post_job(&self, client: Caller, body: &str) -> Uuid {
        let (status, json) = self.call(client, "POST", "/jobs", Some(body)).await;
        assert_eq!(status, StatusCode::CREATED, "{json}");
        json["id"].as_str().unwrap().parse().unwrap()
    }

    async fn direct_job(&self, client: Caller, profile_id: i32) -> Uuid {
        self.post_job(
            client,
            &format!(
                r#"{{"job_kind":"direct","technician_profile_id":{profile_id},"title":"Gasfitería: fuga","category":"gasfiteria","district":"miraflores"}}"#
            ),
        )
        .await
    }

    async fn bidding_job(&self, client: Caller) -> Uuid {
        self.post_job(client, r#"{"job_kind":"bidding","title":"Gasfitería: caño","category":"gasfiteria","district":"miraflores"}"#)
            .await
    }

    async fn accept(&self, technician: Caller, job: Uuid) {
        let (status, json) = self
            .call(technician, "POST", &format!("/jobs/{job}/accept"), Some(r#"{"price":120,"eta":"Hoy 4 pm"}"#))
            .await;
        assert_eq!(status, StatusCode::OK, "{json}");
    }

    async fn offer(&self, technician: Caller, job: Uuid, price: i32) -> StatusCode {
        let body = format!(r#"{{"price":{price},"eta":"Mañana 9 am"}}"#);
        self.call(technician, "POST", &format!("/jobs/{job}/offers"), Some(&body)).await.0
    }

    async fn choose(&self, client: Caller, job: Uuid, technician_profile_id: i32) {
        let (_, offers) = self.call(client, "GET", &format!("/jobs/{job}/offers"), None).await;
        let offer = offers
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["technician_profile_id"] == technician_profile_id)
            .unwrap_or_else(|| panic!("no offer from {technician_profile_id} in {offers}"));
        let body = format!(r#"{{"offer_id":{}}}"#, offer["id"]);
        let (status, json) = self.call(client, "POST", &format!("/jobs/{job}/offers/choose"), Some(&body)).await;
        assert_eq!(status, StatusCode::OK, "{json}");
    }

    async fn withdraw(&self, technician: Caller, job: Uuid, reason: &str) -> (StatusCode, serde_json::Value) {
        let body = serde_json::json!({ "reason": reason }).to_string();
        self.call(technician, "POST", &format!("/jobs/{job}/withdraw"), Some(&body)).await
    }

    async fn job(&self, client: Caller, job: Uuid) -> serde_json::Value {
        self.call(client, "GET", &format!("/jobs/{job}"), None).await.1
    }

    async fn ledger(&self, profile_id: i32) -> Vec<(i32, String)> {
        sqlx::query_as("SELECT delta, reason FROM credit_ledger WHERE technician_profile_id = $1 AND reason NOT IN ('adjustment', 'welcome') ORDER BY id")
            .bind(profile_id)
            .fetch_all(&self.pool)
            .await
            .unwrap()
    }

    /// Ages a job as if it had been created, and last moved, `hours` ago.
    async fn age(&self, job: Uuid, hours: i64) {
        sqlx::query(
            "UPDATE job_requests SET created_at = now() - make_interval(hours => $2), \
             last_activity_at = now() - make_interval(hours => $2) WHERE id = $1",
        )
        .bind(job)
        .bind(hours as i32)
        .execute(&self.pool)
        .await
        .unwrap();
    }

    fn sweeper(&self) -> ExpireJobsUseCase {
        let state = self.state();
        ExpireJobsUseCase::new(state.job_repository.clone(), Notifier::from_state(&state))
    }

    async fn status(&self, job: Uuid) -> (String, Option<String>) {
        sqlx::query_as("SELECT status, cancellation_reason FROM job_requests WHERE id = $1")
            .bind(job)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn pushes_of_kind(&self, kind: &str, expected: usize) -> Vec<PushMessage> {
        for _ in 0..50 {
            let got = self.kind(kind);
            if got.len() >= expected {
                return got;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        self.kind(kind)
    }

    fn kind(&self, kind: &str) -> Vec<PushMessage> {
        self.push.sent().into_iter().map(|(_, m)| m).filter(|m| m.data["type"] == kind).collect()
    }

    async fn register(&self, who: Caller, token: &str) {
        let body = format!(r#"{{"token":"{token}","platform":"android"}}"#);
        assert_eq!(self.call(who, "POST", "/me/devices", Some(&body)).await.0, StatusCode::NO_CONTENT);
    }
}

// ---- MVP-09: withdrawing ----------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn a_technician_who_withdraws_keeps_no_refund(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    let (technician, profile_id) = world.technician().await;
    let job = world.direct_job(client, profile_id).await;
    world.accept(technician, job).await;

    let (status, json) = world.withdraw(technician, job, "Se me cruzó otro trabajo").await;

    assert_eq!(status, StatusCode::OK, "{json}");
    assert_eq!(json["outcome"], "cancelled", "a direct hire was for them alone");
    let (job_status, reason) = world.status(job).await;
    assert_eq!(job_status, "cancelled");
    assert_eq!(reason.as_deref(), Some("El técnico se retiró: Se me cruzó otro trabajo"));
    assert_eq!(world.ledger(profile_id).await, [(-1, "job_won".to_string())], "the credit stays spent");
}

#[sqlx::test(migrations = "./migrations")]
async fn an_auction_goes_back_to_the_clients_other_offers(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    let (leaver, leaver_profile) = world.technician().await;
    let (other, other_profile) = world.technician().await;
    let job = world.bidding_job(client).await;
    assert!(world.offer(leaver, job, 90).await.is_success());
    assert!(world.offer(other, job, 110).await.is_success());
    world.choose(client, job, leaver_profile).await;

    let (status, json) = world.withdraw(leaver, job, "Me enfermé").await;
    assert_eq!(status, StatusCode::OK, "{json}");
    assert_eq!(json["outcome"], "reopened");

    let view = world.job(client, job).await;
    assert_eq!(view["status"], "pending");
    assert!(view["technician_profile_id"].is_null());
    assert!(view["agreed_price"].is_null());

    let (_, offers) = world.call(client, "GET", &format!("/jobs/{job}/offers"), None).await;
    let bidders: Vec<i64> = offers.as_array().unwrap().iter().map(|o| o["technician_profile_id"].as_i64().unwrap()).collect();
    assert_eq!(bidders, [other_profile as i64], "the leaver's offer is gone");

    assert_eq!(world.offer(leaver, job, 80).await, StatusCode::CONFLICT, "no coming back to win it again");
}

#[sqlx::test(migrations = "./migrations")]
async fn the_next_winner_pays_their_own_credit_and_a_refund_goes_to_them(pool: PgPool) {
    // Before migration 0022 a job could hold one `job_won` and one `refund`
    // in total: the second winner got the job free, and a cancellation then
    // paid back the technician who had walked away.
    let world = World::new(pool);
    let client = world.client().await;
    let (leaver, leaver_profile) = world.technician().await;
    let (other, other_profile) = world.technician().await;
    let job = world.bidding_job(client).await;
    world.offer(leaver, job, 90).await;
    world.offer(other, job, 110).await;
    world.choose(client, job, leaver_profile).await;
    world.withdraw(leaver, job, "No llego").await;

    world.choose(client, job, other_profile).await;
    assert_eq!(world.ledger(other_profile).await, [(-1, "job_won".to_string())]);

    // Cancelled before any work: the credit goes back to whoever is on it.
    world.call(client, "POST", &format!("/jobs/{job}/cancel"), Some("{}")).await;
    assert_eq!(world.ledger(other_profile).await, [(-1, "job_won".to_string()), (1, "refund".to_string())]);
    assert_eq!(world.ledger(leaver_profile).await, [(-1, "job_won".to_string())], "never the one who left");
}

#[sqlx::test(migrations = "./migrations")]
async fn only_the_technician_on_an_active_job_may_withdraw_and_must_say_why(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    let (technician, profile_id) = world.technician().await;
    let (stranger, _) = world.technician().await;
    let job = world.direct_job(client, profile_id).await;

    assert_eq!(world.withdraw(technician, job, "x").await.0, StatusCode::BAD_REQUEST, "not accepted yet");
    world.accept(technician, job).await;
    assert_eq!(world.withdraw(stranger, job, "No soy yo").await.0, StatusCode::FORBIDDEN);
    assert_eq!(world.withdraw(technician, job, "   ").await.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(world.withdraw(client, job, "Cliente").await.0, StatusCode::FORBIDDEN, "clients cancel instead");
    assert_eq!(world.status(job).await.0, "active", "nothing changed");
}

#[sqlx::test(migrations = "./migrations")]
async fn withdrawals_show_on_the_profile_and_reach_the_client(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    world.register(client, "client-phone").await;
    let (technician, profile_id) = world.technician().await;
    let job = world.direct_job(client, profile_id).await;
    world.accept(technician, job).await;

    world.withdraw(technician, job, "Se malogró mi moto").await;

    let (_, providers) = world.call(None, "GET", "/providers", None).await;
    let listed = providers["technicians"].as_array().unwrap().iter().find(|t| t["id"] == profile_id).unwrap();
    assert_eq!(listed["withdrawals"], 1);

    let messages = world.pushes_of_kind("withdrew_cancelled", 1).await;
    assert_eq!(messages[0].title, "El técnico se retiró");
}

// ---- MVP-12: a direct hire has a price ---------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn accepting_a_direct_hire_names_its_price_and_arrival(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    let (technician, profile_id) = world.technician().await;
    let job = world.direct_job(client, profile_id).await;

    // An app that still accepts without a body is refused by the JSON
    // extractor (415) before the handler runs; the rest by the use case.
    for (what, body) in [
        ("sin cuerpo", None),
        ("precio cero", Some(r#"{"price":0,"eta":"Hoy"}"#)),
        ("precio absurdo", Some(r#"{"price":2000000,"eta":"Hoy"}"#)),
        ("sin hora", Some(r#"{"price":100,"eta":"  "}"#)),
    ] {
        let (status, _) = world.call(technician, "POST", &format!("/jobs/{job}/accept"), body).await;
        assert!(status.is_client_error(), "{what}: {status}");
    }
    assert_eq!(world.status(job).await.0, "pending", "a refused acceptance changes nothing");

    world.accept(technician, job).await;
    let view = world.job(client, job).await;
    assert_eq!(view["agreed_price"], 120);
    assert_eq!(view["agreed_eta"], "Hoy 4 pm");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_chosen_offer_keeps_its_arrival_estimate(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    let (technician, profile_id) = world.technician().await;
    let job = world.bidding_job(client).await;
    world.offer(technician, job, 95).await;

    world.choose(client, job, profile_id).await;

    let view = world.job(client, job).await;
    assert_eq!(view["agreed_price"], 95);
    assert_eq!(view["agreed_eta"], "Mañana 9 am");
}

// ---- MVP-11: expiry -----------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn an_unanswered_direct_job_expires_and_frees_the_clients_slot(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    world.register(client, "client-phone").await;
    let (_, profile_id) = world.technician().await;
    let fresh = world.direct_job(client, profile_id).await;
    let old = world.direct_job(client, profile_id).await;
    world.age(fresh, 47).await;
    world.age(old, 49).await;

    let sweep = world.sweeper().execute(Utc::now()).await.unwrap();

    assert_eq!(sweep.expired, vec![(old, ExpiryReason::DirectUnanswered)]);
    assert_eq!(world.status(fresh).await.0, "pending", "47 hours is still within the window");
    let (status, reason) = world.status(old).await;
    assert_eq!(status, "cancelled");
    assert_eq!(reason.as_deref(), Some("Venció: el técnico no respondió en 48 horas"));

    let (open,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM job_requests WHERE status IN ('pending','active')")
        .fetch_one(&world.pool)
        .await
        .unwrap();
    assert_eq!(open, 1, "the lapsed request no longer holds one of the client's slots");
    assert_eq!(world.pushes_of_kind("direct_expired", 1).await.len(), 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn an_auction_nobody_was_chosen_in_expires_after_fourteen_days(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    let (technician, _) = world.technician().await;
    let job = world.bidding_job(client).await;
    world.offer(technician, job, 90).await;
    world.age(job, 14 * 24 + 1).await;

    let sweep = world.sweeper().execute(Utc::now()).await.unwrap();

    assert_eq!(sweep.expired, vec![(job, ExpiryReason::AuctionUnanswered)]);
    assert_eq!(world.status(job).await.0, "cancelled");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_stalled_active_job_is_warned_then_closed(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    let (technician, profile_id) = world.technician().await;
    world.register(technician, "tech-phone").await;
    let job = world.direct_job(client, profile_id).await;
    world.accept(technician, job).await;

    world.age(job, 5 * 24 + 1).await;
    let first = world.sweeper().execute(Utc::now()).await.unwrap();
    let second = world.sweeper().execute(Utc::now()).await.unwrap();
    assert_eq!(first.warned, vec![job]);
    assert!(second.warned.is_empty(), "one reminder per quiet stretch");
    assert_eq!(world.status(job).await.0, "active");
    assert_eq!(world.pushes_of_kind("stale_warning", 1).await.len(), 1);

    world.age(job, 7 * 24 + 1).await;
    let sweep = world.sweeper().execute(Utc::now()).await.unwrap();
    assert_eq!(sweep.expired, vec![(job, ExpiryReason::Stale)]);
    assert_eq!(world.ledger(profile_id).await, [(-1, "job_won".to_string())], "no refund for letting it lapse");
}

#[sqlx::test(migrations = "./migrations")]
async fn moving_a_job_resets_its_clock(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    let (technician, profile_id) = world.technician().await;
    let job = world.direct_job(client, profile_id).await;
    world.accept(technician, job).await;
    world.age(job, 6 * 24).await;

    let (status, _) = world.call(technician, "POST", &format!("/jobs/{job}/advance"), None).await;
    assert_eq!(status, StatusCode::OK);
    world.age_created_only(job, 30 * 24).await;

    let sweep = world.sweeper().execute(Utc::now()).await.unwrap();
    assert!(sweep.expired.is_empty() && sweep.warned.is_empty(), "{sweep:?}");
}

#[sqlx::test(migrations = "./migrations")]
async fn nothing_finished_is_ever_expired(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    let (technician, profile_id) = world.technician().await;
    let job = world.direct_job(client, profile_id).await;
    world.accept(technician, job).await;
    for _ in 0..3 {
        world.call(technician, "POST", &format!("/jobs/{job}/advance"), None).await;
    }
    world.age(job, 90 * 24).await;

    let sweep = world.sweeper().execute(Utc::now()).await.unwrap();

    assert!(sweep.expired.is_empty());
    assert_eq!(world.status(job).await.0, "completed");
}

impl World {
    /// Ages only `created_at`, leaving `last_activity_at` where it is.
    async fn age_created_only(&self, job: Uuid, hours: i64) {
        sqlx::query("UPDATE job_requests SET created_at = now() - make_interval(hours => $2) WHERE id = $1")
            .bind(job)
            .bind(hours as i32)
            .execute(&self.pool)
            .await
            .unwrap();
    }
}

// ---- MVP-14: new profiles ------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn a_profile_without_enough_reviews_is_new_and_listed_after_established_ones(pool: PgPool) {
    let world = World::new(pool);
    let (_, new_profile) = world.technician().await;
    let (_, established) = world.technician().await;
    sqlx::query("UPDATE technician_profiles SET rating = 4.6, reviews = 40 WHERE id = $1")
        .bind(established)
        .execute(&world.pool)
        .await
        .unwrap();

    let (_, providers) = world.call(None, "GET", "/providers?district=miraflores&category=gasfiteria", None).await;
    let listed = providers["technicians"].as_array().unwrap();
    let ids: Vec<i64> = listed.iter().map(|t| t["id"].as_i64().unwrap()).collect();

    assert_eq!(ids, [established as i64, new_profile as i64], "4.6 over 40 jobs ranks above an untested 5.0");
    assert_eq!(listed[0]["is_new"], false);
    assert_eq!(listed[1]["is_new"], true);
}

#[sqlx::test(migrations = "./migrations")]
async fn an_offer_says_whether_its_technician_is_new(pool: PgPool) {
    let world = World::new(pool);
    let client = world.client().await;
    let (technician, _) = world.technician().await;
    let job = world.bidding_job(client).await;
    world.offer(technician, job, 90).await;

    let (_, offers) = world.call(client, "GET", &format!("/jobs/{job}/offers"), None).await;

    assert_eq!(offers[0]["is_new"], true);
    assert_eq!(offers[0]["reviews"], 0);
}
