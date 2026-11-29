//! Week 5 of the MVP plan (docs/qa/vacios-mvp.md, MVP-06): what the stores
//! and Peruvian law require before launch.
//!
//! * Deleting the account, from the app, ending every session.
//! * Recovering the password with a code sent by email.
//! * Verifying the email.
//! * Accepting the terms and privacy policy to sign up.
//! * The Libro de Reclamaciones.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use backend::features::account::infrastructure::PostgresAccountRepository;
use backend::features::auth::domain::TERMS_VERSION;
use backend::features::auth::infrastructure::{
    Argon2PasswordHasher, JwtTokenService, PostgresUserRepository, UnconfiguredIdentityVerifier,
};
use backend::features::chat::infrastructure::PostgresChatRepository;
use backend::features::client::infrastructure::PostgresClientRepository;
use backend::features::credits::infrastructure::PostgresCreditRepository;
use backend::features::job::infrastructure::{FakePaymentGateway, PostgresJobRepository};
use backend::features::legal::complaints::PostgresComplaintRepository;
use backend::features::notifications::infrastructure::{PostgresDeviceTokenRepository, UnconfiguredPushSender};
use backend::features::technician::application::{ObjectMetadata, ObjectStorage};
use backend::features::technician::domain::TechnicianError;
use backend::features::technician::infrastructure::PostgresTechnicianRepository;
use backend::features::tracking::infrastructure::PostgresTrackingRepository;
use backend::routes::app_router;
use backend::shared::email::{EmailSender, RecordingEmailSender, UnconfiguredEmailSender};
use backend::state::AppState;

const TEST_JWT_SECRET: &str = "test-secret-for-account-and-legal";
const PASSWORD: &str = "contraseña-segura-1";

/// A bucket that only remembers what it was asked to delete.
#[derive(Default)]
struct RecordingStorage {
    deleted: Mutex<Vec<String>>,
}

#[async_trait]
impl ObjectStorage for RecordingStorage {
    fn presign_put(&self, _key: &str, _content_type: &str, _max_bytes: u64) -> Result<String, TechnicianError> {
        Err(TechnicianError::StorageUnavailable)
    }
    fn presign_get(&self, _key: &str) -> Result<String, TechnicianError> {
        Err(TechnicianError::StorageUnavailable)
    }
    async fn head_object(&self, _key: &str) -> Result<Option<ObjectMetadata>, TechnicianError> {
        Ok(None)
    }
    async fn read_prefix(&self, _key: &str, _first_bytes: usize) -> Result<Option<Vec<u8>>, TechnicianError> {
        Ok(None)
    }
    async fn delete_object(&self, key: &str) -> Result<(), TechnicianError> {
        self.deleted.lock().unwrap().push(key.to_string());
        Ok(())
    }
}

struct World {
    pool: PgPool,
    email: Arc<RecordingEmailSender>,
    storage: Arc<RecordingStorage>,
    email_works: bool,
}

type Caller = Option<String>;

impl World {
    fn new(pool: PgPool) -> Self {
        Self { pool, email: Arc::default(), storage: Arc::default(), email_works: true }
    }

    fn state(&self) -> AppState {
        let pool = self.pool.clone();
        let email: Arc<dyn EmailSender> =
            if self.email_works { self.email.clone() } else { Arc::new(UnconfiguredEmailSender) };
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
            object_storage: self.storage.clone(),
            device_token_repository: Arc::new(PostgresDeviceTokenRepository::new(pool.clone())),
            push_sender: Arc::new(UnconfiguredPushSender),
            account_repository: Arc::new(PostgresAccountRepository::new(pool.clone())),
            email_sender: email,
            report_repository: Arc::new(backend::features::moderation::PostgresReportRepository::new(pool.clone())),
            complaint_repository: Arc::new(PostgresComplaintRepository::new(pool)),
            complaints_inbox: Some("reclamos@cerca.test".to_string()),
            reports_inbox: None,
            culqi_webhook_secret: None,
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
        let json = serde_json::from_slice(&bytes).unwrap_or_else(|_| serde_json::Value::String(String::from_utf8_lossy(&bytes).into()));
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

    async fn login(&self, email: &str, password: &str) -> StatusCode {
        let body = serde_json::json!({ "email": email, "password": password });
        self.call(&None, "POST", "/auth/login", Some(&body.to_string())).await.0
    }

    async fn forgot(&self, email: &str) -> StatusCode {
        let body = serde_json::json!({ "email": email });
        self.call(&None, "POST", "/auth/password/forgot", Some(&body.to_string())).await.0
    }

    async fn reset(&self, email: &str, code: &str, new_password: &str) -> StatusCode {
        let body = serde_json::json!({ "email": email, "code": code, "new_password": new_password });
        self.call(&None, "POST", "/auth/password/reset", Some(&body.to_string())).await.0
    }

    /// The six digits in the last email to `to`.
    fn code_sent_to(&self, to: &str) -> String {
        let email = self.email.last_to(to).unwrap_or_else(|| panic!("no email to {to}"));
        email.subject.split_whitespace().next().unwrap().to_string()
    }

    async fn delete(&self, token: &Caller, confirmation: &str) -> (StatusCode, serde_json::Value) {
        let body = serde_json::json!({ "confirmation": confirmation });
        self.call(token, "DELETE", "/me", Some(&body.to_string())).await
    }

    async fn scalar<T: for<'r> sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + Unpin>(
        &self,
        query: &'static str,
        id: Uuid,
    ) -> T {
        let (value,): (T,) = sqlx::query_as(query).bind(id).fetch_one(&self.pool).await.unwrap();
        value
    }
}

// ---- Terms -----------------------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn signing_up_requires_accepting_the_terms_and_records_the_version(pool: PgPool) {
    let world = World::new(pool);

    let body = r#"{"email":"rosa@example.com","password":"contraseña-segura-1","name":"Rosa","role":"client"}"#;
    let (status, json) = world.call(&None, "POST", "/auth/register", Some(body)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(json.to_string().contains("términos"), "{json}");

    let (user, token) = world.sign_up("rosa@example.com", "client").await;
    let version: Option<String> = world.scalar("SELECT terms_version FROM users WHERE id = $1", user).await;
    assert_eq!(version.as_deref(), Some(TERMS_VERSION));

    let (_, me) = world.call(&token, "GET", "/me", None).await;
    assert_eq!(me["needs_terms"], false);
    assert_eq!(me["email_verified"], false);
}

#[sqlx::test(migrations = "./migrations")]
async fn an_account_from_before_the_terms_is_asked_and_can_accept(pool: PgPool) {
    let world = World::new(pool);
    let (user, token) = world.sign_up("antes@example.com", "client").await;
    sqlx::query("UPDATE users SET terms_version = NULL WHERE id = $1").bind(user).execute(&world.pool).await.unwrap();

    assert_eq!(world.call(&token, "GET", "/me", None).await.1["needs_terms"], true);
    assert_eq!(world.call(&token, "POST", "/me/terms", None).await.0, StatusCode::NO_CONTENT);
    assert_eq!(world.call(&token, "GET", "/me", None).await.1["needs_terms"], false);
}

// ---- Password recovery -----------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn a_forgotten_password_is_reset_with_the_emailed_code(pool: PgPool) {
    let world = World::new(pool);
    let (user, old_token) = world.sign_up("rosa@example.com", "client").await;

    assert_eq!(world.forgot("rosa@example.com").await, StatusCode::ACCEPTED);
    let code = world.code_sent_to("rosa@example.com");
    assert_eq!(code.len(), 6);
    let sent = world.email.last_to("rosa@example.com").unwrap();
    assert!(sent.body.contains(&code) && sent.body.contains("15 minutos"), "{}", sent.body);

    // Sessions issued before this second are refused afterwards; make sure
    // the reset lands in a later second than the sign-up token.
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    assert_eq!(world.reset("rosa@example.com", &code, "otra-clave-larga").await, StatusCode::NO_CONTENT);

    assert_eq!(world.login("rosa@example.com", PASSWORD).await, StatusCode::UNAUTHORIZED, "the old password is gone");
    assert_eq!(world.login("rosa@example.com", "otra-clave-larga").await, StatusCode::OK);
    assert_eq!(world.call(&old_token, "GET", "/me", None).await.0, StatusCode::UNAUTHORIZED, "old sessions end");
    let verified: bool = world.scalar("SELECT email_verified_at IS NOT NULL FROM users WHERE id = $1", user).await;
    assert!(verified, "reading the code proved the inbox");

    assert_eq!(world.reset("rosa@example.com", &code, "y-otra-mas-larga").await, StatusCode::BAD_REQUEST, "a code works once");
}

#[sqlx::test(migrations = "./migrations")]
async fn asking_for_an_unknown_address_looks_exactly_the_same(pool: PgPool) {
    let world = World::new(pool);
    world.sign_up("rosa@example.com", "client").await;

    assert_eq!(world.forgot("nadie@example.com").await, StatusCode::ACCEPTED);
    assert_eq!(world.forgot("no es un correo").await, StatusCode::ACCEPTED);
    assert!(world.email.sent().is_empty(), "nothing is sent to an address with no account");
    assert_eq!(world.reset("nadie@example.com", "123456", "otra-clave-larga").await, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "./migrations")]
async fn without_email_the_answer_does_not_depend_on_the_address(pool: PgPool) {
    let mut world = World::new(pool);
    world.sign_up("rosa@example.com", "client").await;
    world.email_works = false;

    let known = world.forgot("rosa@example.com").await;
    let unknown = world.forgot("nadie@example.com").await;
    assert_eq!(known, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(known, unknown);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_code_dies_after_five_wrong_guesses(pool: PgPool) {
    let world = World::new(pool);
    world.sign_up("rosa@example.com", "client").await;
    world.forgot("rosa@example.com").await;
    let code = world.code_sent_to("rosa@example.com");
    let wrong = if code == "000000" { "111111" } else { "000000" };

    for _ in 0..5 {
        assert_eq!(world.reset("rosa@example.com", wrong, "otra-clave-larga").await, StatusCode::BAD_REQUEST);
    }
    assert_eq!(world.reset("rosa@example.com", &code, "otra-clave-larga").await, StatusCode::BAD_REQUEST, "not even the right one");
    assert_eq!(world.login("rosa@example.com", PASSWORD).await, StatusCode::OK, "the password did not change");
}

#[sqlx::test(migrations = "./migrations")]
async fn only_the_latest_code_works_and_codes_are_not_sent_back_to_back(pool: PgPool) {
    let world = World::new(pool);
    let (user, _) = world.sign_up("rosa@example.com", "client").await;

    world.forgot("rosa@example.com").await;
    world.forgot("rosa@example.com").await;
    assert_eq!(world.email.sent().len(), 1, "a second request within a minute sends nothing");

    let first = world.code_sent_to("rosa@example.com");
    sqlx::query("UPDATE account_codes SET created_at = created_at - interval '2 minutes' WHERE user_id = $1")
        .bind(user)
        .execute(&world.pool)
        .await
        .unwrap();
    world.forgot("rosa@example.com").await;
    let second = world.code_sent_to("rosa@example.com");

    if first != second {
        assert_eq!(world.reset("rosa@example.com", &first, "otra-clave-larga").await, StatusCode::BAD_REQUEST);
    }
    assert_eq!(world.reset("rosa@example.com", &second, "otra-clave-larga").await, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_new_password_must_be_long_enough(pool: PgPool) {
    let world = World::new(pool);
    world.sign_up("rosa@example.com", "client").await;
    world.forgot("rosa@example.com").await;
    let code = world.code_sent_to("rosa@example.com");

    assert_eq!(world.reset("rosa@example.com", &code, "corta").await, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(world.reset("rosa@example.com", &code, "otra-clave-larga").await, StatusCode::NO_CONTENT, "the short try cost nothing");
}

// ---- Email verification ----------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn the_email_is_verified_with_a_code(pool: PgPool) {
    let world = World::new(pool);
    let (_, token) = world.sign_up("rosa@example.com", "client").await;

    assert_eq!(world.call(&token, "POST", "/me/email/verification", None).await.0, StatusCode::ACCEPTED);
    let code = world.code_sent_to("rosa@example.com");
    assert_eq!(world.call(&token, "POST", "/me/email/verify", Some(r#"{"code":"999999x"}"#)).await.0, StatusCode::BAD_REQUEST);

    let body = format!(r#"{{"code":"{code}"}}"#);
    assert_eq!(world.call(&token, "POST", "/me/email/verify", Some(&body)).await.0, StatusCode::NO_CONTENT);
    assert_eq!(world.call(&token, "GET", "/me", None).await.1["email_verified"], true);
}

#[sqlx::test(migrations = "./migrations")]
async fn a_password_reset_code_cannot_verify_the_email(pool: PgPool) {
    let world = World::new(pool);
    let (_, token) = world.sign_up("rosa@example.com", "client").await;
    world.forgot("rosa@example.com").await;
    let reset_code = world.code_sent_to("rosa@example.com");

    let body = format!(r#"{{"code":"{reset_code}"}}"#);
    assert_eq!(world.call(&token, "POST", "/me/email/verify", Some(&body)).await.0, StatusCode::BAD_REQUEST);
}

// ---- Deleting the account --------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn deleting_the_account_erases_the_person_and_ends_their_sessions(pool: PgPool) {
    let world = World::new(pool);
    let (user, token) = world.sign_up("rosa@example.com", "client").await;
    world
        .call(&token, "POST", "/client/addresses", Some(r#"{"label":"Casa","detail":"Av. Larco 123","district":"miraflores"}"#))
        .await;
    let (_, job) = world
        .call(&token, "POST", "/jobs", Some(r#"{"job_kind":"bidding","title":"Gasfitería: fuga","address":"Av. Larco 123","category":"gasfiteria","district":"miraflores"}"#))
        .await;
    let job_id: Uuid = job["id"].as_str().unwrap().parse().unwrap();

    assert_eq!(world.delete(&token, "eliminar").await.0, StatusCode::UNPROCESSABLE_ENTITY, "the exact word is required");
    let (status, json) = world.delete(&token, "ELIMINAR").await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{json}");

    assert_eq!(world.call(&token, "GET", "/me", None).await.0, StatusCode::UNAUTHORIZED, "the session ended");
    assert_eq!(world.login("rosa@example.com", PASSWORD).await, StatusCode::UNAUTHORIZED);

    let (name, email): (String, String) = sqlx::query_as("SELECT name, email FROM users WHERE id = $1")
        .bind(user)
        .fetch_one(&world.pool)
        .await
        .unwrap();
    assert_eq!(name, "Cuenta eliminada");
    assert!(email.ends_with("@cerca.invalid"), "{email}");
    let addresses: i64 = world.scalar("SELECT COUNT(*) FROM client_addresses WHERE client_id = $1", user).await;
    assert_eq!(addresses, 0);

    let (status, reason, address): (String, Option<String>, Option<String>) =
        sqlx::query_as("SELECT status, cancellation_reason, address FROM job_requests WHERE id = $1")
            .bind(job_id)
            .fetch_one(&world.pool)
            .await
            .unwrap();
    assert_eq!(status, "cancelled", "an open request does not outlive its client");
    assert_eq!(reason.as_deref(), Some("El cliente eliminó su cuenta"));
    assert!(address.is_none(), "where they live is erased from their jobs too");

    // The address is free again.
    world.sign_up("rosa@example.com", "client").await;
}

#[sqlx::test(migrations = "./migrations")]
async fn a_technician_account_leaves_the_listings_and_its_documents_the_bucket(pool: PgPool) {
    let world = World::new(pool);
    let (user, token) = world.sign_up("tecnico@example.com", "technician").await;
    let (profile_id,): (i32,) = sqlx::query_as(
        "INSERT INTO technician_profiles (user_id, oficio, categories, districts, is_verified, phone) \
         VALUES ($1, 'Gasfitero', ARRAY['gasfiteria'], ARRAY['miraflores'], TRUE, '+51987654321') RETURNING id",
    )
    .bind(user)
    .fetch_one(&world.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO technician_documents (technician_profile_id, document_key, status, storage_key) \
         VALUES ($1, 'cedula', 'uploaded', 'documents/dni.jpg'), ($1, 'antecedentes', 'uploaded', 'documents/antecedentes.pdf')",
    )
    .bind(profile_id)
    .execute(&world.pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO credit_ledger (technician_profile_id, delta, reason) VALUES ($1, 5, 'adjustment')")
        .bind(profile_id)
        .execute(&world.pool)
        .await
        .unwrap();

    assert_eq!(world.delete(&token, "ELIMINAR").await.0, StatusCode::NO_CONTENT);

    let (_, providers) = world.call(&None, "GET", "/providers", None).await;
    assert!(!providers["technicians"].as_array().unwrap().iter().any(|t| t["id"] == profile_id));
    let phone: Option<String> = world.scalar("SELECT phone FROM technician_profiles WHERE user_id = $1", user).await;
    assert!(phone.is_none());

    let mut deleted = world.storage.deleted.lock().unwrap().clone();
    deleted.sort();
    assert_eq!(deleted, ["documents/antecedentes.pdf", "documents/dni.jpg"], "identity papers leave the bucket");

    let (kept,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM credit_ledger WHERE technician_profile_id = $1")
        .bind(profile_id)
        .fetch_one(&world.pool)
        .await
        .unwrap();
    assert!(kept > 0, "the credit ledger is an accounting record and stays");
}

#[sqlx::test(migrations = "./migrations")]
async fn an_account_with_a_job_under_way_cannot_be_deleted(pool: PgPool) {
    let world = World::new(pool);
    let (client, token) = world.sign_up("rosa@example.com", "client").await;
    let (technician_user, _) = world.sign_up("tecnico@example.com", "technician").await;
    let (profile_id,): (i32,) = sqlx::query_as(
        "INSERT INTO technician_profiles (user_id, oficio, is_verified) VALUES ($1, 'Gasfitero', TRUE) RETURNING id",
    )
    .bind(technician_user)
    .fetch_one(&world.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO job_requests (id, client_id, technician_profile_id, job_kind, status, fee_type, fee_amount, fee_paid) \
         VALUES ($1, $2, $3, 'direct', 'active', 'direct', 0, TRUE)",
    )
    .bind(Uuid::new_v4())
    .bind(client)
    .bind(profile_id)
    .execute(&world.pool)
    .await
    .unwrap();

    let (status, json) = world.delete(&token, "ELIMINAR").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(json.to_string().contains("trabajos en curso"), "{json}");
    assert_eq!(world.call(&token, "GET", "/me", None).await.0, StatusCode::OK, "nothing was deleted");
}

// ---- Libro de Reclamaciones ------------------------------------------------

fn sheet(kind: &str) -> String {
    serde_json::json!({
        "kind": kind,
        "consumer_name": "Rosa Quispe",
        "document_type": "dni",
        "document_number": "45678912",
        "address": "Av. Larco 123, Miraflores",
        "email": "rosa@example.com",
        "service_description": "Compra de créditos",
        "amount_soles": "45,00",
        "detail": "Pagué el paquete y no recibí los créditos.",
        "request": "Que me acrediten los créditos o me devuelvan el dinero.",
    })
    .to_string()
}

#[sqlx::test(migrations = "./migrations")]
async fn anyone_can_file_a_numbered_sheet_and_both_sides_get_a_copy(pool: PgPool) {
    let world = World::new(pool);

    let (status, json) = world.call(&None, "POST", "/complaints", Some(&sheet("reclamo"))).await;
    assert_eq!(status, StatusCode::CREATED, "{json}");
    let number = json["number"].as_str().unwrap().to_string();
    assert!(number.ends_with("-000001"), "{number}");

    let copy = world.email.last_to("rosa@example.com").expect("the consumer gets a copy");
    assert!(copy.subject.contains(&number));
    assert!(copy.body.contains("quince (15) días hábiles") && copy.body.contains("INDECOPI"));
    assert!(copy.body.contains("S/ 45.00"));
    assert!(world.email.last_to("reclamos@cerca.test").is_some(), "and so does the team");

    let (_, second) = world.call(&None, "POST", "/complaints", Some(&sheet("queja"))).await;
    assert!(second["number"].as_str().unwrap().ends_with("-000002"), "numbers are correlative");
}

#[sqlx::test(migrations = "./migrations")]
async fn an_incomplete_sheet_names_what_is_missing(pool: PgPool) {
    let world = World::new(pool);
    for (field, bad) in [("kind", "\"sugerencia\""), ("detail", "\"  \""), ("amount_soles", "\"S/ 45\""), ("document_type", "\"licencia\"")] {
        let mut body: serde_json::Value = serde_json::from_str(&sheet("reclamo")).unwrap();
        body[field] = serde_json::from_str(bad).unwrap();
        let (status, json) = world.call(&None, "POST", "/complaints", Some(&body.to_string())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{field}");
        assert!(json.to_string().contains(field), "{field}: {json}");
    }
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM complaints").fetch_one(&world.pool).await.unwrap();
    assert_eq!(count, 0);
}

// ---- Public pages ----------------------------------------------------------

#[sqlx::test(migrations = "./migrations")]
async fn the_legal_pages_are_public(pool: PgPool) {
    let world = World::new(pool);
    for page in ["/legal/terminos", "/legal/privacidad", "/eliminar-cuenta", "/libro-de-reclamaciones"] {
        let (status, body) = world.call(&None, "GET", page, None).await;
        assert_eq!(status, StatusCode::OK, "{page}");
        assert!(body.as_str().unwrap_or_default().contains("<html"), "{page} is a page");
    }
}
