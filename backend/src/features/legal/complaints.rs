//! Libro de Reclamaciones virtual (Código de Protección y Defensa del
//! Consumidor, art. 150; docs/qa/vacios-mvp.md, MVP-06).
//!
//! Anyone may file, with or without an account: the book is for every
//! consumer, and the form also lives on a public page. Each sheet is kept
//! as filed and copied by email to the consumer and to the team, who must
//! answer within 15 business days.

use std::sync::Arc;

use async_trait::async_trait;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use chrono::{DateTime, Datelike, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use thiserror::Error;

use crate::features::auth::interfaces::http::dto::MAX_EMAIL_CHARS;
use crate::shared::email::{Email, EmailSender};
use crate::shared::rate_limit::{self, RateLimiter};
use crate::shared::{validation, AppError};
use crate::state::AppState;

/// Sheets a single caller may file per minute: a person files one, a
/// script files hundreds, and each one sends two emails.
const COMPLAINTS_PER_MINUTE: u32 = 3;

#[derive(Debug, Error, Clone)]
pub enum ComplaintError {
    #[error("database error: {0}")]
    Repository(String),
}

/// A sheet as filed, already validated.
#[derive(Debug, Clone, PartialEq)]
pub struct NewComplaint {
    pub kind: String,
    pub consumer_name: String,
    pub document_type: String,
    pub document_number: String,
    pub address: String,
    pub phone: Option<String>,
    pub email: String,
    pub guardian_name: Option<String>,
    pub service_description: String,
    pub amount_soles: Option<f64>,
    pub detail: String,
    pub request: String,
}

#[async_trait]
pub trait ComplaintRepository: Send + Sync {
    /// Stores the sheet and returns its number and filing time.
    async fn file(&self, complaint: &NewComplaint) -> Result<(String, DateTime<Utc>), ComplaintError>;
}

pub struct PostgresComplaintRepository {
    pool: PgPool,
}

impl PostgresComplaintRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ComplaintRepository for PostgresComplaintRepository {
    async fn file(&self, c: &NewComplaint) -> Result<(String, DateTime<Utc>), ComplaintError> {
        let repo = |e: sqlx::Error| ComplaintError::Repository(e.to_string());
        let (sequence,): (i64,) = sqlx::query_as("SELECT nextval('complaints_number_seq')")
            .fetch_one(&self.pool)
            .await
            .map_err(repo)?;
        let now = Utc::now();
        // Correlative, as the regulation asks, and readable over the phone.
        let number = format!("{}-{:06}", now.year(), sequence);

        sqlx::query(
            "INSERT INTO complaints (number, kind, consumer_name, document_type, document_number, address, phone, \
             email, guardian_name, service_description, amount_soles, detail, request, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11::numeric, $12, $13, $14)",
        )
        .bind(&number)
        .bind(&c.kind)
        .bind(&c.consumer_name)
        .bind(&c.document_type)
        .bind(&c.document_number)
        .bind(&c.address)
        .bind(&c.phone)
        .bind(&c.email)
        .bind(&c.guardian_name)
        .bind(&c.service_description)
        .bind(c.amount_soles)
        .bind(&c.detail)
        .bind(&c.request)
        .bind(now)
        .execute(&self.pool)
        .await
        .map_err(repo)?;
        Ok((number, now))
    }
}

#[derive(Deserialize)]
pub struct FileComplaintRequest {
    pub kind: String,
    pub consumer_name: String,
    pub document_type: String,
    pub document_number: String,
    pub address: String,
    #[serde(default)]
    pub phone: Option<String>,
    pub email: String,
    #[serde(default)]
    pub guardian_name: Option<String>,
    pub service_description: String,
    /// A string, as typed ("120.50"), so "S/ 120" is a clear 422 rather
    /// than a JSON error.
    #[serde(default)]
    pub amount_soles: Option<String>,
    pub detail: String,
    pub request: String,
}

impl FileComplaintRequest {
    pub fn validated(self) -> Result<NewComplaint, AppError> {
        validation::one_of("kind", &self.kind, &["reclamo", "queja"])?;
        validation::one_of("document_type", &self.document_type, &["dni", "ce", "pasaporte", "ruc"])?;
        let email = validation::required_text("email", &self.email, MAX_EMAIL_CHARS)?;
        if !email.contains('@') {
            return Err(AppError::Validation("email no es válido".to_string()));
        }
        let amount_soles = match validation::optional_text("amount_soles", self.amount_soles.as_deref(), 12)? {
            None => None,
            Some(raw) => {
                let amount: f64 = raw
                    .replace(',', ".")
                    .parse()
                    .map_err(|_| AppError::Validation("amount_soles debe ser un monto en soles, como 120.50".to_string()))?;
                if !(0.0..=1_000_000.0).contains(&amount) {
                    return Err(AppError::Validation("amount_soles está fuera de rango".to_string()));
                }
                Some((amount * 100.0).round() / 100.0)
            }
        };
        Ok(NewComplaint {
            kind: self.kind,
            consumer_name: validation::required_text("consumer_name", &self.consumer_name, 120)?,
            document_type: self.document_type,
            document_number: validation::required_text("document_number", &self.document_number, 20)?,
            address: validation::required_text("address", &self.address, 300)?,
            phone: validation::optional_text("phone", self.phone.as_deref(), 20)?,
            email,
            guardian_name: validation::optional_text("guardian_name", self.guardian_name.as_deref(), 120)?,
            service_description: validation::required_text("service_description", &self.service_description, 300)?,
            amount_soles,
            detail: validation::required_text("detail", &self.detail, 2000)?,
            request: validation::required_text("request", &self.request, 1000)?,
        })
    }
}

#[derive(Serialize)]
pub struct FileComplaintResponse {
    pub number: String,
    pub created_at: String,
}

/// Files the sheet, then sends the copies. The sheet is the legal record,
/// so it is stored first; a copy that fails to send is logged and does not
/// undo it.
pub async fn file_complaint(
    State(state): State<AppState>,
    Json(body): Json<FileComplaintRequest>,
) -> Result<(StatusCode, Json<FileComplaintResponse>), AppError> {
    let complaint = body.validated()?;
    let (number, created_at) = state
        .complaint_repository
        .file(&complaint)
        .await?;

    let copy = sheet_text(&number, created_at, &complaint);
    send_copies(state.email_sender.clone(), state.complaints_inbox.clone(), &number, &complaint.email, copy).await;

    Ok((
        StatusCode::CREATED,
        Json(FileComplaintResponse { number, created_at: created_at.to_rfc3339() }),
    ))
}

async fn send_copies(email: Arc<dyn EmailSender>, inbox: Option<String>, number: &str, consumer: &str, copy: String) {
    let mut recipients = vec![(consumer.to_string(), format!("Tu hoja de reclamación N.° {number} · Cerca"))];
    match inbox {
        Some(inbox) => recipients.push((inbox, format!("Nueva hoja de reclamación N.° {number}"))),
        None => tracing::error!(%number, "COMPLAINTS_INBOX is not set: nobody on the team was sent this sheet"),
    }
    for (to, subject) in recipients {
        if let Err(error) = email.send(&Email { to, subject, body: copy.clone() }).await {
            tracing::error!(%error, %number, "could not send a copy of a complaint sheet");
        }
    }
}

fn sheet_text(number: &str, created_at: DateTime<Utc>, c: &NewComplaint) -> String {
    let lima = created_at.with_timezone(&chrono::FixedOffset::west_opt(5 * 3600).expect("UTC-5 is a valid offset"));
    let kind = if c.kind == "reclamo" { "Reclamo" } else { "Queja" };
    let amount = c.amount_soles.map(|a| format!("S/ {a:.2}")).unwrap_or_else(|| "—".to_string());
    format!(
        "LIBRO DE RECLAMACIONES · HOJA N.° {number}\n\
         Fecha: {date}\n\n\
         1. CONSUMIDOR\n\
         Nombre: {name}\nDocumento: {doc_type} {doc}\nDomicilio: {address}\nTeléfono: {phone}\nCorreo: {email}\n\
         Padre, madre o apoderado: {guardian}\n\n\
         2. SERVICIO\n{service}\nMonto reclamado: {amount}\n\n\
         3. DETALLE\nTipo: {kind}\n{detail}\n\nPedido:\n{request}\n\n\
         El proveedor deberá dar respuesta en un plazo no mayor a quince (15) días hábiles. \
         La formulación del reclamo no impide acudir a otras vías de solución de controversias \
         ni es requisito previo para interponer una denuncia ante el INDECOPI.\n",
        date = lima.format("%d/%m/%Y %H:%M"),
        name = c.consumer_name,
        doc_type = c.document_type.to_uppercase(),
        doc = c.document_number,
        address = c.address,
        phone = c.phone.as_deref().unwrap_or("—"),
        email = c.email,
        guardian = c.guardian_name.as_deref().unwrap_or("—"),
        service = c.service_description,
        detail = c.detail,
        request = c.request,
    )
}

pub fn complaint_routes() -> Router<AppState> {
    let limiter = Arc::new(RateLimiter::new(COMPLAINTS_PER_MINUTE));
    Router::new()
        .route("/complaints", post(file_complaint))
        .layer(axum::middleware::from_fn_with_state(limiter, rate_limit::enforce))
}
