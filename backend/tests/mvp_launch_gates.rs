//! Launch gates from week 1 of the MVP plan (docs/qa/vacios-mvp.md).
//!
//! * MVP-04: project jobs are retired. The teams they named were seed rows
//!   with no user behind them, so a project job was born active and nobody
//!   could ever advance, discuss or finish it.
//! * MVP-05: verification gates every way a technician reaches a client's
//!   home, not only bidding. Before this, an unreviewed account showed up
//!   in the provider list, could be hired directly and could accept with
//!   the welcome credits it was handed on its first wallet read.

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
use backend::features::credits::domain::{CreditRepository, WELCOME_CREDITS};
use backend::features::credits::infrastructure::PostgresCreditRepository;
use backend::features::job::application::{CreateJobInput, CreateJobUseCase, RespondDirectJobUseCase};
use backend::features::job::domain::{JobError, JobStatus};
use backend::features::job::infrastructure::{FakePaymentGateway, PostgresJobRepository};
use backend::features::technician::infrastructure::{
    PostgresTechnicianRepository, UnconfiguredObjectStorage,
};
use backend::features::tracking::infrastructure::PostgresTrackingRepository;
use backend::routes::app_router;
use backend::state::AppState;

const TEST_JWT_SECRET: &str = "test-secret-for-mvp-launch-gates";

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

fn create_job_use_case(pool: &PgPool) -> CreateJobUseCase {
    CreateJobUseCase::new(
        Arc::new(PostgresJobRepository::new(pool.clone())),
        Arc::new(PostgresTechnicianRepository::new(pool.clone())),
    )
}

fn respond_use_case(pool: &PgPool) -> RespondDirectJobUseCase {
    RespondDirectJobUseCase::new(
        Arc::new(PostgresJobRepository::new(pool.clone())),
        Arc::new(PostgresTechnicianRepository::new(pool.clone())),
    )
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

/// Returns `(user_id, profile_id)`.
async fn create_technician(pool: &PgPool, name: &str, is_verified: bool) -> (Uuid, i32) {
    let user_id = create_user(pool, "technician", name).await;
    let (profile_id,): (i32,) = sqlx::query_as(
        "INSERT INTO technician_profiles (user_id, oficio, pin_top, pin_left, is_verified) \
         VALUES ($1, 'Gasfitero', 0.5, 0.5, $2) RETURNING id",
    )
    .bind(user_id)
    .bind(is_verified)
    .fetch_one(pool)
    .await
    .unwrap();
    (user_id, profile_id)
}

async fn set_verified(pool: &PgPool, profile_id: i32, is_verified: bool) {
    sqlx::query("UPDATE technician_profiles SET is_verified = $2 WHERE id = $1")
        .bind(profile_id)
        .bind(is_verified)
        .execute(pool)
        .await
        .unwrap();
}

fn direct_job(client_id: Uuid, technician_profile_id: i32) -> CreateJobInput {
    CreateJobInput {
        client_id,
        technician_profile_id: Some(technician_profile_id),
        tech_team_id: None,
        job_kind: "direct".to_string(),
        title: Some("Fuga de agua".to_string()),
        address: Some("Av. Arequipa 123".to_string()),
        mobility_included: None,
        category: None,
        district: None,
    }
}

async fn status_of(pool: &PgPool, job_id: Uuid) -> String {
    let (status,): (String,) = sqlx::query_as("SELECT status FROM job_requests WHERE id = $1")
        .bind(job_id)
        .fetch_one(pool)
        .await
        .unwrap();
    status
}

// ---- MVP-04: project jobs ---------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn a_project_job_cannot_be_created(pool: PgPool) {
    let client_id = create_user(&pool, "client", "Cliente").await;
    let (team_id,): (i32,) = sqlx::query_as("SELECT id FROM tech_teams ORDER BY id LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    let result = create_job_use_case(&pool)
        .execute(CreateJobInput {
            client_id,
            technician_profile_id: None,
            tech_team_id: Some(team_id),
            job_kind: "project".to_string(),
            title: Some("Piscina".to_string()),
            address: Some("Av. Arequipa 123".to_string()),
            mobility_included: Some(true),
            category: None,
            district: None,
        })
        .await;

    assert!(matches!(result, Err(JobError::ProjectsUnavailable)), "got {result:?}");
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM job_requests WHERE job_kind = 'project'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0, "nothing may be written for a refused project");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_project_request_over_http_is_a_400_naming_the_reason(pool: PgPool) {
    let client_id = create_user(&pool, "client", "Cliente").await;
    let token = JwtTokenService::new(TEST_JWT_SECRET).issue(client_id, Role::Client).unwrap();

    let response = app_router(test_state(pool.clone()), &[])
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/jobs")
                .header("Authorization", format!("Bearer {token}"))
                .header("Content-Type", "application/json")
                .body(Body::from(
                    r#"{"job_kind":"project","tech_team_id":1,"title":"Piscina","address":"Av. Arequipa 123"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body = String::from_utf8_lossy(&body);
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(body.contains("proyectos"), "the app shows this message as is: {body}");
}

// ---- MVP-05: verification gates direct hires --------------------------

#[sqlx::test(migrations = "./migrations")]
async fn a_direct_job_to_an_unverified_technician_is_refused(pool: PgPool) {
    let client_id = create_user(&pool, "client", "Cliente").await;
    let (_, profile_id) = create_technician(&pool, "Sin Revisar", false).await;

    let result = create_job_use_case(&pool).execute(direct_job(client_id, profile_id)).await;

    assert!(matches!(result, Err(JobError::TechnicianUnavailable)), "got {result:?}");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_direct_job_to_an_unknown_technician_is_refused_not_a_500(pool: PgPool) {
    let client_id = create_user(&pool, "client", "Cliente").await;

    let result = create_job_use_case(&pool).execute(direct_job(client_id, 999_999)).await;

    assert!(matches!(result, Err(JobError::TechnicianUnavailable)), "got {result:?}");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_direct_job_to_a_verified_technician_waits_for_acceptance(pool: PgPool) {
    let client_id = create_user(&pool, "client", "Cliente").await;
    let (_, profile_id) = create_technician(&pool, "Revisado", true).await;

    let job = create_job_use_case(&pool).execute(direct_job(client_id, profile_id)).await.unwrap();

    assert_eq!(job.status, JobStatus::Pending);
}

/// Verification can be withdrawn after the request was sent (a document
/// replaced, or an operator revoking it): the technician may no longer
/// take the job, but may still decline it to clear their inbox.
#[sqlx::test(migrations = "./migrations")]
async fn a_technician_who_lost_verification_cannot_accept_but_can_decline(pool: PgPool) {
    let client_id = create_user(&pool, "client", "Cliente").await;
    let (tech_user, profile_id) = create_technician(&pool, "Revocado", true).await;
    let first = create_job_use_case(&pool).execute(direct_job(client_id, profile_id)).await.unwrap();
    let second = create_job_use_case(&pool).execute(direct_job(client_id, profile_id)).await.unwrap();
    set_verified(&pool, profile_id, false).await;

    let accepted = respond_use_case(&pool).accept(first.id, tech_user, 80, "Hoy").await;
    assert!(matches!(accepted, Err(JobError::TechnicianNotVerified)), "got {accepted:?}");
    assert_eq!(status_of(&pool, first.id).await, "pending", "a refused acceptance changes nothing");
    let (charged,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM credit_ledger WHERE job_request_id = $1")
        .bind(first.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(charged, 0, "no credit may move for a refused acceptance");

    respond_use_case(&pool).decline(second.id, tech_user).await.unwrap();
    assert_eq!(status_of(&pool, second.id).await, "cancelled");
}

#[sqlx::test(migrations = "./migrations")]
async fn a_verified_technician_can_accept_a_direct_job(pool: PgPool) {
    let client_id = create_user(&pool, "client", "Cliente").await;
    let (tech_user, profile_id) = create_technician(&pool, "Revisado", true).await;
    let job = create_job_use_case(&pool).execute(direct_job(client_id, profile_id)).await.unwrap();

    respond_use_case(&pool).accept(job.id, tech_user, 80, "Hoy").await.unwrap();

    assert_eq!(status_of(&pool, job.id).await, "active");
}

// ---- MVP-05: welcome credits wait for verification --------------------

#[sqlx::test(migrations = "./migrations")]
async fn welcome_credits_are_granted_on_verification_not_on_first_read(pool: PgPool) {
    let (_, profile_id) = create_technician(&pool, "Nuevo", false).await;
    let credits = PostgresCreditRepository::new(pool.clone());

    let before = credits.wallet(profile_id).await.unwrap();
    assert_eq!(before.balance, 0, "an unreviewed account gets nothing for signing up");

    set_verified(&pool, profile_id, true).await;
    let after = credits.wallet(profile_id).await.unwrap();
    assert_eq!(after.balance, WELCOME_CREDITS as i64);

    // Granted once, however often the wallet is read or verification is
    // withdrawn and given back.
    set_verified(&pool, profile_id, false).await;
    set_verified(&pool, profile_id, true).await;
    let again = credits.wallet(profile_id).await.unwrap();
    assert_eq!(again.balance, WELCOME_CREDITS as i64);
}

// ---- MVP-04 + MVP-05: what a client can hire from ---------------------

#[sqlx::test(migrations = "./migrations")]
async fn the_provider_list_shows_only_verified_technicians_and_no_teams(pool: PgPool) {
    create_technician(&pool, "Tecnico Revisado", true).await;
    create_technician(&pool, "Tecnico Sin Revisar", false).await;

    let response = app_router(test_state(pool.clone()), &[])
        .oneshot(Request::builder().uri("/providers").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    let names: Vec<&str> = json["technicians"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"Tecnico Revisado"), "{names:?}");
    assert!(!names.contains(&"Tecnico Sin Revisar"), "{names:?}");
    assert_eq!(
        json["teams"],
        serde_json::json!([]),
        "the field stays for older app builds, but empty"
    );
}
