//! Week 2 of the MVP plan (docs/qa/vacios-mvp.md): trade and district.
//!
//! * MVP-02: "Cerca" had no notion of where anyone was. For the MVP the
//!   zone is the district: a job happens in one, a technician covers a
//!   list of them, and the provider list can be filtered by it.
//! * MVP-03: the bidding feed showed every open auction in the country,
//!   of every trade, to every technician, and they could spend credits on
//!   any of them. The feed and `submit_offer` now both apply the rule.

use std::sync::Arc;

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
use backend::features::job::application::{CreateJobInput, CreateJobUseCase};
use backend::features::job::infrastructure::{FakePaymentGateway, PostgresJobRepository};
use backend::features::technician::infrastructure::{
    PostgresTechnicianRepository, UnconfiguredObjectStorage,
};
use backend::features::tracking::infrastructure::PostgresTrackingRepository;
use backend::routes::app_router;
use backend::state::AppState;

const TEST_JWT_SECRET: &str = "test-secret-for-category-and-district";

fn test_state(pool: PgPool) -> AppState {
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
        device_token_repository: Arc::new(
            backend::features::notifications::infrastructure::PostgresDeviceTokenRepository::new(pool.clone()),
        ),
        push_sender: Arc::new(backend::features::notifications::infrastructure::UnconfiguredPushSender),
        account_repository: Arc::new(backend::features::account::infrastructure::PostgresAccountRepository::new(pool.clone())),
        email_sender: Arc::new(backend::shared::email::UnconfiguredEmailSender),
        report_repository: Arc::new(backend::features::moderation::PostgresReportRepository::new(pool.clone())),
        complaint_repository: Arc::new(backend::features::legal::complaints::PostgresComplaintRepository::new(pool.clone())),
        complaints_inbox: None,
        reports_inbox: None,
        culqi_webhook_secret: None,
    }
}

async fn call(
    pool: &PgPool,
    who: Option<(Uuid, Role)>,
    method: &str,
    uri: &str,
    body: Option<String>,
) -> (StatusCode, serde_json::Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some((id, role)) = who {
        let token = JwtTokenService::new(TEST_JWT_SECRET).issue(id, role).unwrap();
        req = req.header("Authorization", format!("Bearer {token}"));
    }
    if body.is_some() {
        req = req.header("Content-Type", "application/json");
    }
    let response = app_router(test_state(pool.clone()), &[])
        .oneshot(req.body(body.map(Body::from).unwrap_or_else(Body::empty)).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null))
}

async fn create_user(pool: &PgPool, role: &str, name: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, email, name, role, password_hash) VALUES ($1, $2, $3, $4, 'hash')")
        .bind(id)
        .bind(format!("{id}@test.local"))
        .bind(name)
        .bind(role)
        .execute(pool)
        .await
        .unwrap();
    id
}

/// A verified technician with a credit to bid with. Returns
/// `(user_id, profile_id)`.
async fn create_technician(pool: &PgPool, categories: &[&str], districts: &[&str]) -> (Uuid, i32) {
    let user_id = create_user(pool, "technician", "Técnico").await;
    let (profile_id,): (i32,) = sqlx::query_as(
        "INSERT INTO technician_profiles (user_id, oficio, categories, districts, is_verified) \
         VALUES ($1, 'Oficio', $2, $3, TRUE) RETURNING id",
    )
    .bind(user_id)
    .bind(categories)
    .bind(districts)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO credit_ledger (technician_profile_id, delta, reason) VALUES ($1, 5, 'adjustment')",
    )
    .bind(profile_id)
    .execute(pool)
    .await
    .unwrap();
    (user_id, profile_id)
}

async fn create_bidding_job(pool: &PgPool, client_id: Uuid, category: &str, district: &str) -> Uuid {
    let body = format!(
        r#"{{"job_kind":"bidding","title":"Trabajo","address":"Calle 1","category":"{category}","district":"{district}"}}"#
    );
    let (status, json) = call(pool, Some((client_id, Role::Client)), "POST", "/jobs", Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{json}");
    assert_eq!(json["category"], category);
    assert_eq!(json["district"], district);
    json["id"].as_str().unwrap().parse().unwrap()
}

async fn open_for_bid(pool: &PgPool, technician_user_id: Uuid) -> Vec<Uuid> {
    let (status, json) = call(
        pool,
        Some((technician_user_id, Role::Technician)),
        "GET",
        "/technician/jobs",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{json}");
    json["open_for_bid"]
        .as_array()
        .unwrap()
        .iter()
        .map(|job| job["id"].as_str().unwrap().parse().unwrap())
        .collect()
}

async fn offer(pool: &PgPool, technician_user_id: Uuid, job_id: Uuid) -> (StatusCode, serde_json::Value) {
    call(
        pool,
        Some((technician_user_id, Role::Technician)),
        "POST",
        &format!("/jobs/{job_id}/offers"),
        Some(r#"{"price":80,"eta":"Hoy"}"#.to_string()),
    )
    .await
}

// ---- MVP-03: the bidding feed and the offer ---------------------------

#[sqlx::test(migrations = "./migrations")]
async fn the_bid_feed_only_shows_jobs_in_the_technicians_categories_and_zone(pool: PgPool) {
    let client = create_user(&pool, "client", "Cliente").await;
    let (technician, _) = create_technician(&pool, &["gasfiteria"], &["miraflores", "barranco"]).await;

    let in_area = create_bidding_job(&pool, client, "gasfiteria", "barranco").await;
    let other_trade = create_bidding_job(&pool, client, "electricidad", "miraflores").await;
    let other_district = create_bidding_job(&pool, client, "gasfiteria", "comas").await;
    let neither = create_bidding_job(&pool, client, "pintura", "ate").await;

    let feed = open_for_bid(&pool, technician).await;

    assert_eq!(feed, vec![in_area], "only the plumbing job in a covered district");
    for hidden in [other_trade, other_district, neither] {
        assert!(!feed.contains(&hidden));
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn the_feed_shows_the_district_but_still_not_the_address(pool: PgPool) {
    let client = create_user(&pool, "client", "Cliente").await;
    let (technician, _) = create_technician(&pool, &["gasfiteria"], &["miraflores"]).await;
    create_bidding_job(&pool, client, "gasfiteria", "miraflores").await;

    let (_, json) = call(&pool, Some((technician, Role::Technician)), "GET", "/technician/jobs", None).await;
    let job = &json["open_for_bid"][0];

    assert_eq!(job["category"], "gasfiteria");
    assert_eq!(job["district"], "miraflores");
    assert!(job.get("address").is_none(), "GAP-18: the address waits until they are chosen");
    assert!(job.get("client_id").is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn a_technician_with_no_districts_sees_no_auctions(pool: PgPool) {
    let client = create_user(&pool, "client", "Cliente").await;
    let (technician, _) = create_technician(&pool, &["gasfiteria"], &[]).await;
    create_bidding_job(&pool, client, "gasfiteria", "miraflores").await;

    assert!(open_for_bid(&pool, technician).await.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn submit_offer_rejects_a_job_outside_the_technicians_categories(pool: PgPool) {
    let client = create_user(&pool, "client", "Cliente").await;
    let (technician, profile_id) = create_technician(&pool, &["gasfiteria"], &["miraflores"]).await;
    let job = create_bidding_job(&pool, client, "electricidad", "miraflores").await;

    let (status, json) = offer(&pool, technician, job).await;

    assert_eq!(status, StatusCode::FORBIDDEN, "{json}");
    assert!(json.to_string().contains("especialidad"), "{json}");
    assert_eq!(offers_by(&pool, profile_id).await, 0, "no credit may be held for it");
}

#[sqlx::test(migrations = "./migrations")]
async fn submit_offer_rejects_a_job_outside_the_technicians_districts(pool: PgPool) {
    let client = create_user(&pool, "client", "Cliente").await;
    let (technician, profile_id) = create_technician(&pool, &["gasfiteria"], &["miraflores"]).await;
    let job = create_bidding_job(&pool, client, "gasfiteria", "comas").await;

    let (status, json) = offer(&pool, technician, job).await;

    assert_eq!(status, StatusCode::FORBIDDEN, "{json}");
    assert_eq!(offers_by(&pool, profile_id).await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn submit_offer_accepts_a_job_in_the_technicians_area(pool: PgPool) {
    let client = create_user(&pool, "client", "Cliente").await;
    let (technician, profile_id) = create_technician(&pool, &["gasfiteria"], &["miraflores"]).await;
    let job = create_bidding_job(&pool, client, "gasfiteria", "miraflores").await;

    let (status, json) = offer(&pool, technician, job).await;

    assert!(status.is_success(), "{status} {json}");
    assert_eq!(offers_by(&pool, profile_id).await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_job_from_before_districts_stays_open_to_every_technician(pool: PgPool) {
    // Jobs created before migration 0020 carry neither field. They hold
    // no information to filter on, so they are not hidden from everyone;
    // the TTL retires them within 14 days.
    let client = create_user(&pool, "client", "Cliente").await;
    let (technician, _) = create_technician(&pool, &["gasfiteria"], &["miraflores"]).await;
    let legacy = CreateJobUseCase::new(
        Arc::new(PostgresJobRepository::new(pool.clone())),
        Arc::new(PostgresTechnicianRepository::new(pool.clone())),
    )
    .execute(CreateJobInput {
        client_id: client,
        technician_profile_id: None,
        tech_team_id: None,
        job_kind: "bidding".to_string(),
        title: Some("Trabajo antiguo".to_string()),
        address: None,
        mobility_included: None,
        category: None,
        district: None,
    })
    .await
    .unwrap();

    assert_eq!(open_for_bid(&pool, technician).await, vec![legacy.id]);
    let (status, json) = offer(&pool, technician, legacy.id).await;
    assert!(status.is_success(), "{status} {json}");
}

async fn offers_by(pool: &PgPool, profile_id: i32) -> i64 {
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM job_offers WHERE technician_profile_id = $1")
        .bind(profile_id)
        .fetch_one(pool)
        .await
        .unwrap();
    count
}

// ---- Creating a job names its trade and district ----------------------

#[sqlx::test(migrations = "./migrations")]
async fn a_new_job_must_name_a_known_trade_and_district(pool: PgPool) {
    let client = create_user(&pool, "client", "Cliente").await;
    let (_, profile_id) = create_technician(&pool, &["gasfiteria"], &["miraflores"]).await;

    let cases = [
        ("licitación sin especialidad", r#"{"job_kind":"bidding","district":"miraflores"}"#.to_string(), "especialidad"),
        ("licitación sin distrito", r#"{"job_kind":"bidding","category":"gasfiteria"}"#.to_string(), "distrito"),
        ("especialidad inventada", r#"{"job_kind":"bidding","category":"magia","district":"miraflores"}"#.to_string(), "category"),
        ("distrito inventado", r#"{"job_kind":"bidding","category":"gasfiteria","district":"Miraflores"}"#.to_string(), "district"),
        (
            "directo sin distrito",
            format!(r#"{{"job_kind":"direct","technician_profile_id":{profile_id},"category":"gasfiteria"}}"#),
            "distrito",
        ),
    ];

    for (what, body, named) in cases {
        let (status, json) = call(&pool, Some((client, Role::Client)), "POST", "/jobs", Some(body)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{what}: {json}");
        assert!(json.to_string().contains(named), "{what} must name {named}: {json}");
    }

    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM job_requests")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0, "nothing may be written for a refused request");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_direct_job_keeps_its_trade_and_district(pool: PgPool) {
    let client = create_user(&pool, "client", "Cliente").await;
    let (_, profile_id) = create_technician(&pool, &["gasfiteria"], &["miraflores"]).await;

    let body = format!(
        r#"{{"job_kind":"direct","technician_profile_id":{profile_id},"category":" gasfiteria ","district":" miraflores "}}"#
    );
    let (status, json) = call(&pool, Some((client, Role::Client)), "POST", "/jobs", Some(body)).await;

    assert_eq!(status, StatusCode::CREATED, "{json}");
    // Matching is equality, so the stored value is the trimmed slug.
    assert_eq!(json["category"], "gasfiteria");
    assert_eq!(json["district"], "miraflores");
}

// ---- MVP-02: the provider list by district ----------------------------

async fn provider_ids(pool: &PgPool, query: &str) -> (StatusCode, Vec<i64>) {
    let (status, json) = call(pool, None, "GET", &format!("/providers{query}"), None).await;
    let ids = json["technicians"]
        .as_array()
        .map(|list| list.iter().map(|t| t["id"].as_i64().unwrap()).collect())
        .unwrap_or_default();
    (status, ids)
}

#[sqlx::test(migrations = "./migrations")]
async fn the_provider_list_can_be_filtered_by_district(pool: PgPool) {
    let (_, south) = create_technician(&pool, &["gasfiteria"], &["miraflores", "barranco"]).await;
    let (_, north) = create_technician(&pool, &["gasfiteria"], &["comas"]).await;
    let (_, electrician) = create_technician(&pool, &["electricidad"], &["miraflores"]).await;

    let (status, in_miraflores) = provider_ids(&pool, "?district=miraflores").await;
    assert_eq!(status, StatusCode::OK);
    assert!(in_miraflores.contains(&(south as i64)));
    assert!(in_miraflores.contains(&(electrician as i64)));
    assert!(!in_miraflores.contains(&(north as i64)));

    let (_, plumbers_in_miraflores) = provider_ids(&pool, "?category=gasfiteria&district=miraflores").await;
    assert_eq!(plumbers_in_miraflores, vec![south as i64]);

    // Migration 0002 leaves demo technicians in every database, so the
    // check is that nobody of ours is filtered out, not an exact count.
    let (_, everyone) = provider_ids(&pool, "").await;
    for id in [south, north, electrician] {
        assert!(everyone.contains(&(id as i64)), "without a district nobody is filtered out");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn the_provider_list_returns_districts_and_no_invented_distance(pool: PgPool) {
    let (_, profile_id) = create_technician(&pool, &["gasfiteria"], &["miraflores"]).await;

    let (_, json) = call(&pool, None, "GET", "/providers", None).await;
    let technician = json["technicians"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == profile_id)
        .expect("the verified technician is listed");

    assert_eq!(technician["districts"], serde_json::json!(["miraflores"]));
    for gone in ["distance", "pin_top", "pin_left"] {
        assert!(technician.get(gone).is_none(), "{gone} was a placeholder shown as if it were real");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn an_unknown_district_in_the_provider_filter_is_a_422(pool: PgPool) {
    let (status, _) = provider_ids(&pool, "?district=narnia").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "a typo must not look like an empty district");
}

// ---- Addresses ---------------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn an_address_keeps_its_district_and_refuses_an_unknown_one(pool: PgPool) {
    let client = create_user(&pool, "client", "Cliente").await;
    let as_client = Some((client, Role::Client));

    let (status, json) = call(
        &pool,
        as_client,
        "POST",
        "/client/addresses",
        Some(r#"{"label":"Casa","detail":"Av. Larco 123","district":"miraflores"}"#.to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{json}");
    assert_eq!(json["district"], "miraflores");

    let (status, json) = call(
        &pool,
        as_client,
        "POST",
        "/client/addresses",
        Some(r#"{"label":"Oficina","detail":"Av. Arequipa 1"}"#.to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "the district stays optional: {json}");
    assert!(json["district"].is_null());

    let (status, _) = call(
        &pool,
        as_client,
        "POST",
        "/client/addresses",
        Some(r#"{"label":"Otra","detail":"Calle 2","district":"narnia"}"#.to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (_, list) = call(&pool, as_client, "GET", "/client/addresses", None).await;
    assert_eq!(list.as_array().unwrap().len(), 2);
}
