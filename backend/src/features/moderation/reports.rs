//! "Reportar un problema" (docs/qa/vacios-mvp.md, MVP-13).
//!
//! The client or the technician of a job reports the other one, from the
//! job or its chat. Each report is stored, copied by email to the team, and
//! reviewed by a person with `cargo run --bin admin -- reports`, which is
//! also where an account gets suspended.

use std::sync::Arc;

use async_trait::async_trait;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;

use crate::features::auth::interfaces::http::middleware::CurrentUser;
use crate::shared::email::{Email, EmailSender};
use crate::shared::rate_limit::{self, RateLimiter};
use crate::shared::{validation, AppError};
use crate::state::AppState;

/// Reports one person may file per minute. A real problem is one report;
/// more is a script, and each one sends an email.
const REPORTS_PER_MINUTE: u32 = 5;
pub const MAX_DETAIL_CHARS: usize = 1000;

/// What went wrong, as the app offers it. The label is what the team reads.
pub const REPORT_REASONS: &[(&str, &str)] = &[
    ("no_show", "No se presentó o no respondió"),
    ("safety", "Me sentí inseguro o hubo un riesgo"),
    ("harassment", "Acoso, insultos o trato ofensivo"),
    ("fraud", "Estafa, cobro indebido o pago por fuera"),
    ("quality", "Trabajo mal hecho o daños"),
    ("other", "Otro"),
];

pub fn reason_label(reason: &str) -> &'static str {
    REPORT_REASONS.iter().find(|(slug, _)| *slug == reason).map(|(_, label)| *label).unwrap_or("Otro")
}

#[derive(Debug, Error, Clone)]
pub enum ReportError {
    #[error("no encontramos ese trabajo")]
    JobNotFound,
    /// An open auction with nobody chosen: there is no one to report yet.
    #[error("este trabajo todavía no tiene técnico; si hay un problema, cancélalo")]
    NobodyToReport,
    #[error("ya enviaste un reporte de este trabajo; lo estamos revisando")]
    AlreadyReported,
    #[error("database error: {0}")]
    Repository(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewReport {
    pub reporter_id: Uuid,
    pub job_request_id: Uuid,
    pub target_user_id: Uuid,
    pub reason: String,
    pub detail: Option<String>,
}

#[async_trait]
pub trait ReportRepository: Send + Sync {
    /// Stores the report and returns its number. `AlreadyReported` when this
    /// person already has an open report on this job.
    async fn file(&self, report: &NewReport) -> Result<(i64, DateTime<Utc>), ReportError>;
}

pub struct PostgresReportRepository {
    pool: PgPool,
}

impl PostgresReportRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ReportRepository for PostgresReportRepository {
    async fn file(&self, r: &NewReport) -> Result<(i64, DateTime<Utc>), ReportError> {
        let result: Result<(i64, DateTime<Utc>), sqlx::Error> = sqlx::query_as(
            "INSERT INTO reports (reporter_id, job_request_id, target_user_id, reason, detail) \
             VALUES ($1, $2, $3, $4, $5) RETURNING id, created_at",
        )
        .bind(r.reporter_id)
        .bind(r.job_request_id)
        .bind(r.target_user_id)
        .bind(&r.reason)
        .bind(&r.detail)
        .fetch_one(&self.pool)
        .await;
        match result {
            Ok(row) => Ok(row),
            Err(sqlx::Error::Database(e)) if e.constraint() == Some("reports_one_open_per_reporter_and_job") => {
                Err(ReportError::AlreadyReported)
            }
            Err(e) => Err(ReportError::Repository(e.to_string())),
        }
    }
}

#[derive(Deserialize)]
pub struct FileReportRequest {
    pub reason: String,
    #[serde(default)]
    pub detail: Option<String>,
}

#[derive(Serialize)]
pub struct FileReportResponse {
    pub id: i64,
    pub created_at: String,
}

/// Works out who is being reported: the other participant of the job.
async fn target_of(state: &AppState, job_id: Uuid, reporter_id: Uuid) -> Result<Uuid, ReportError> {
    let repo = |e: String| ReportError::Repository(e);
    let job = state
        .job_repository
        .find_job_request_by_id(job_id)
        .await
        .map_err(|e| repo(e.to_string()))?
        .ok_or(ReportError::JobNotFound)?;

    let assigned = match job.technician_profile_id {
        Some(profile_id) => state
            .technician_repository
            .find_profile_by_id(profile_id)
            .await
            .map_err(|e| repo(e.to_string()))?,
        None => None,
    };

    if job.client_id == reporter_id {
        return assigned.map(|t| t.user_id).ok_or(ReportError::NobodyToReport);
    }
    if assigned.is_some_and(|t| t.user_id == reporter_id) {
        return Ok(job.client_id);
    }
    // Someone else's job: say it does not exist rather than confirm it.
    Err(ReportError::JobNotFound)
}

pub async fn file_report(
    State(state): State<AppState>,
    current_user: CurrentUser,
    Path(job_id): Path<Uuid>,
    Json(body): Json<FileReportRequest>,
) -> Result<(StatusCode, Json<FileReportResponse>), AppError> {
    let allowed: Vec<&str> = REPORT_REASONS.iter().map(|(slug, _)| *slug).collect();
    validation::one_of("reason", &body.reason, &allowed)?;
    let detail = validation::optional_text("detail", body.detail.as_deref(), MAX_DETAIL_CHARS)?;

    let target_user_id = target_of(&state, job_id, current_user.user_id).await?;
    let report = NewReport {
        reporter_id: current_user.user_id,
        job_request_id: job_id,
        target_user_id,
        reason: body.reason,
        detail,
    };
    let (id, created_at) = state.report_repository.file(&report).await?;

    notify_team(&state, id, &report).await;

    Ok((StatusCode::CREATED, Json(FileReportResponse { id, created_at: created_at.to_rfc3339() })))
}

/// Copies the report to the team inbox. The report is stored first; an
/// email that fails is logged and does not undo it.
async fn notify_team(state: &AppState, id: i64, report: &NewReport) {
    let Some(inbox) = state.reports_inbox.clone() else {
        tracing::error!(report = id, "REPORTS_INBOX is not set: nobody on the team was told about this report");
        return;
    };
    let describe = |user: Option<crate::features::auth::domain::User>, id: Uuid| match user {
        Some(u) => format!("{} <{}> ({}, {})", u.name, u.email.as_str(), u.role.as_str(), u.id),
        None => format!("cuenta {id}"),
    };
    let reporter = state.user_repository.find_by_id(report.reporter_id).await.ok().flatten();
    let target = state.user_repository.find_by_id(report.target_user_id).await.ok().flatten();
    let urgent = report.reason == "safety";
    let subject = format!(
        "{}Reporte N.° {id}: {}",
        if urgent { "[URGENTE] " } else { "" },
        reason_label(&report.reason)
    );
    let body = format!(
        "Reporte N.° {id}\n\
         Motivo: {reason}\n\
         Trabajo: {job}\n\
         Reporta: {reporter}\n\
         Reportado: {target}\n\n\
         Detalle:\n{detail}\n\n\
         Revisar: cargo run --bin admin -- reports\n\
         Suspender: cargo run --bin admin -- suspend {target_id} --reason \"…\"\n",
        reason = reason_label(&report.reason),
        job = report.job_request_id,
        reporter = describe(reporter, report.reporter_id),
        target = describe(target, report.target_user_id),
        detail = report.detail.as_deref().unwrap_or("(sin detalle)"),
        target_id = report.target_user_id,
    );
    send(state.email_sender.clone(), inbox, subject, body, id).await;
}

async fn send(email: Arc<dyn EmailSender>, to: String, subject: String, body: String, id: i64) {
    if let Err(error) = email.send(&Email { to, subject, body }).await {
        tracing::error!(%error, report = id, "could not email a report to the team");
    }
}

pub fn report_routes() -> Router<AppState> {
    let limiter = Arc::new(RateLimiter::new(REPORTS_PER_MINUTE));
    Router::new()
        .route("/jobs/{id}/reports", post(file_report))
        .layer(axum::middleware::from_fn_with_state(limiter, rate_limit::enforce))
}
