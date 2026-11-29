//! Operator tool for what still needs a person (docs/qa/vacios-mvp.md,
//! MVP-13 and MVP-16). Until there is an admin panel, this is it.
//!
//! ```bash
//! # Reports ("Reportar un problema")
//! cargo run --bin admin -- reports                          # open reports
//! cargo run --bin admin -- resolve <report-id> --note "…"   # acted on it
//! cargo run --bin admin -- dismiss <report-id> --note "…"   # nothing to do
//!
//! # Suspension: refused at login and on every request
//! cargo run --bin admin -- suspend <user-id|email> --reason "…"
//! cargo run --bin admin -- unsuspend <user-id|email>
//!
//! # Credit purchases Culqi left uncertain
//! cargo run --bin admin -- purchases                         # still pending
//! cargo run --bin admin -- sweep                             # ask Culqi now
//! cargo run --bin admin -- purchase-paid <purchase-id> --charge chr_…
//! cargo run --bin admin -- purchase-failed <purchase-id> --reason "…"
//! ```
//!
//! Reads `DATABASE_URL` (and, for `sweep`, `CULQI_SECRET_KEY`) from the
//! environment or `.env`.

use std::sync::Arc;

use backend::features::credits::application::ReconcilePurchasesUseCase;
use backend::features::credits::domain::{CreditRepository, ReconciledBy};
use backend::features::credits::infrastructure::PostgresCreditRepository;
use backend::features::job::infrastructure::CulqiPaymentGateway;
use backend::features::moderation::reports::reason_label;
use backend::features::moderation::suspension;
use chrono::{DateTime, Utc};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use uuid::Uuid;

fn usage() -> ! {
    eprintln!(
        "usage: admin reports | resolve <id> --note <text> | dismiss <id> --note <text>\n       \
         admin suspend <user-id|email> --reason <text> | unsuspend <user-id|email>\n       \
         admin purchases | sweep | purchase-paid <id> --charge <chr_…> | purchase-failed <id> --reason <text>"
    );
    std::process::exit(2);
}

fn fail(message: impl std::fmt::Display) -> ! {
    eprintln!("{message}");
    std::process::exit(1);
}

/// The value after `--flag`, which must be there and not be blank.
fn flag(args: &[String], name: &str) -> String {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| usage())
}

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| fail("DATABASE_URL is required"));
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await
        .unwrap_or_else(|e| fail(format!("could not connect to the database: {e}")));

    let command = args.first().map(String::as_str).unwrap_or_else(|| usage());
    let target = args.get(1).cloned();
    match command {
        "reports" => list_reports(&pool).await,
        "resolve" | "dismiss" => {
            let id: i64 = target.and_then(|t| t.parse().ok()).unwrap_or_else(|| usage());
            close_report(&pool, id, if command == "resolve" { "resolved" } else { "dismissed" }, &flag(&args, "--note")).await
        }
        "suspend" => {
            let user = find_user(&pool, &target.unwrap_or_else(|| usage())).await;
            suspend(&pool, user, &flag(&args, "--reason")).await
        }
        "unsuspend" => {
            let user = find_user(&pool, &target.unwrap_or_else(|| usage())).await;
            unsuspend(&pool, user).await
        }
        "purchases" => list_pending_purchases(&pool).await,
        "sweep" => sweep(&pool).await,
        "purchase-paid" => {
            let id = target.and_then(|t| Uuid::parse_str(&t).ok()).unwrap_or_else(|| usage());
            purchase_paid(&pool, id, &flag(&args, "--charge")).await
        }
        "purchase-failed" => {
            let id = target.and_then(|t| Uuid::parse_str(&t).ok()).unwrap_or_else(|| usage());
            purchase_failed(&pool, id, &flag(&args, "--reason")).await
        }
        _ => usage(),
    }
}

/// A user by id or by email. Exits when there is none.
async fn find_user(pool: &PgPool, who: &str) -> (Uuid, String, String) {
    let row: Option<(Uuid, String, String)> = match Uuid::parse_str(who) {
        Ok(id) => sqlx::query_as("SELECT id, name, email FROM users WHERE id = $1").bind(id),
        Err(_) => sqlx::query_as("SELECT id, name, email FROM users WHERE lower(email) = lower($1)").bind(who),
    }
    .fetch_optional(pool)
    .await
    .unwrap_or_else(|e| fail(e));
    row.unwrap_or_else(|| fail(format!("No account matches {who}.")))
}

async fn list_reports(pool: &PgPool) {
    #[derive(sqlx::FromRow)]
    struct Row {
        id: i64,
        created_at: DateTime<Utc>,
        reason: String,
        detail: Option<String>,
        job_request_id: Option<Uuid>,
        reporter: Option<String>,
        target_id: Option<Uuid>,
        target: Option<String>,
        target_suspended: Option<bool>,
        reports_against_target: i64,
    }
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT r.id, r.created_at, r.reason, r.detail, r.job_request_id, \
         rep.name || ' <' || rep.email || '>' AS reporter, \
         r.target_user_id AS target_id, tgt.name || ' <' || tgt.email || '>' AS target, \
         tgt.suspended_at IS NOT NULL AS target_suspended, \
         (SELECT COUNT(*) FROM reports o WHERE o.target_user_id = r.target_user_id) AS reports_against_target \
         FROM reports r \
         LEFT JOIN users rep ON rep.id = r.reporter_id \
         LEFT JOIN users tgt ON tgt.id = r.target_user_id \
         WHERE r.status = 'open' ORDER BY (r.reason = 'safety') DESC, r.created_at",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_else(|e| fail(e));
    if rows.is_empty() {
        println!("No open reports.");
    }
    for r in rows {
        let dash = || "—".to_string();
        println!(
            "#{id}  {date}  {reason}\n  trabajo:   {job}\n  reporta:   {reporter}\n  reportado: {target} ({target_id}){suspended}, {count} reporte(s) en total\n  detalle:   {detail}\n",
            id = r.id,
            date = r.created_at.format("%Y-%m-%d %H:%M UTC"),
            reason = reason_label(&r.reason),
            job = r.job_request_id.map(|j| j.to_string()).unwrap_or_else(dash),
            reporter = r.reporter.unwrap_or_else(dash),
            target = r.target.unwrap_or_else(dash),
            target_id = r.target_id.map(|t| t.to_string()).unwrap_or_else(dash),
            suspended = if r.target_suspended == Some(true) { ", SUSPENDIDO" } else { "" },
            count = r.reports_against_target,
            detail = r.detail.unwrap_or_else(|| "(sin detalle)".to_string()),
        );
    }
}

async fn close_report(pool: &PgPool, id: i64, status: &str, note: &str) {
    let result = sqlx::query(
        "UPDATE reports SET status = $2, resolution = $3, resolved_at = now() WHERE id = $1 AND status = 'open'",
    )
    .bind(id)
    .bind(status)
    .bind(note)
    .execute(pool)
    .await
    .unwrap_or_else(|e| fail(e));
    if result.rows_affected() == 0 {
        fail(format!("No open report #{id}."));
    }
    println!("Report #{id}: {status}.");
}

async fn suspend(pool: &PgPool, (id, name, email): (Uuid, String, String), reason: &str) {
    let summary = suspension::suspend(pool, id, reason)
        .await
        .unwrap_or_else(|e| fail(e))
        .unwrap_or_else(|| fail(format!("{email} was deleted; there is nothing to suspend.")));
    println!("Suspended {name} <{email}> ({id}).");
    println!("  Pending requests cancelled: {}", summary.cancelled_jobs);
    println!("  Offers on open auctions removed: {}", summary.removed_offers);
    if summary.lost_verification {
        println!("  The technician is no longer verified, and stays that way if the suspension is lifted.");
    }
    if summary.active_jobs.is_empty() {
        println!("  No jobs under way.");
    } else {
        println!("  Jobs under way, untouched — call the other party and decide:");
        for job in summary.active_jobs {
            println!("    {job}");
        }
    }
}

async fn unsuspend(pool: &PgPool, (id, name, email): (Uuid, String, String)) {
    if !suspension::lift_suspension(pool, id).await.unwrap_or_else(|e| fail(e)) {
        fail(format!("{email} is not suspended."));
    }
    println!("Lifted the suspension of {name} <{email}>.");
    let technician: Option<(i32,)> = sqlx::query_as("SELECT id FROM technician_profiles WHERE user_id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .unwrap_or_else(|e| fail(e));
    if let Some((profile_id,)) = technician {
        println!("Verification is not restored. Once reviewed: cargo run --bin verify_technician -- --profile-id {profile_id}");
    }
}

async fn list_pending_purchases(pool: &PgPool) {
    type PendingRow = (Uuid, DateTime<Utc>, String, i32, Option<String>, Option<String>);
    let rows: Vec<PendingRow> = sqlx::query_as(
        "SELECT cp.id, cp.created_at, cp.pack_id, cp.amount_cents, u.email, u.name \
         FROM credit_purchases cp \
         JOIN technician_profiles tp ON tp.id = cp.technician_profile_id \
         JOIN users u ON u.id = tp.user_id \
         WHERE cp.status = 'pending' ORDER BY cp.created_at",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_else(|e| fail(e));
    if rows.is_empty() {
        println!("No pending purchases.");
        return;
    }
    println!("Look each one up in the Culqi panel (metadata purchase_id), then purchase-paid or purchase-failed.\n");
    for (id, created_at, pack, cents, email, name) in rows {
        let age = Utc::now() - created_at;
        println!(
            "{id}  {date} (hace {hours} h)  {pack}  S/ {soles:.2}  {name} <{email}>",
            date = created_at.format("%Y-%m-%d %H:%M UTC"),
            hours = age.num_hours(),
            soles = f64::from(cents) / 100.0,
            name = name.unwrap_or_default(),
            email = email.unwrap_or_default(),
        );
    }
}

async fn sweep(pool: &PgPool) {
    let secret = std::env::var("CULQI_SECRET_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| fail("CULQI_SECRET_KEY is required to ask Culqi"));
    let report = ReconcilePurchasesUseCase::new(
        Arc::new(PostgresCreditRepository::new(pool.clone())),
        Arc::new(CulqiPaymentGateway::new(secret)),
    )
    .sweep()
    .await
    .unwrap_or_else(|e| fail(e));
    println!("Checked {} pending purchase(s); credited {}.", report.checked, report.credited);
}

async fn purchase_paid(pool: &PgPool, id: Uuid, charge: &str) {
    if !charge.starts_with("chr_") {
        fail("--charge must be the Culqi charge id (chr_…) that paid for it");
    }
    let credited = PostgresCreditRepository::new(pool.clone())
        .reconcile_purchase(id, charge, ReconciledBy::Manual)
        .await
        .unwrap_or_else(|e| fail(e));
    if !credited {
        fail(format!("Purchase {id} is not pending (or does not exist); nothing changed."));
    }
    println!("Purchase {id}: paid with {charge}; its credits are in the technician's wallet.");
}

async fn purchase_failed(pool: &PgPool, id: Uuid, reason: &str) {
    let result = sqlx::query(
        "UPDATE credit_purchases SET status = 'failed', failure_message = $2, reconciled_by = 'manual' \
         WHERE id = $1 AND status = 'pending'",
    )
    .bind(id)
    .bind(reason)
    .execute(pool)
    .await
    .unwrap_or_else(|e| fail(e));
    if result.rows_affected() == 0 {
        fail(format!("Purchase {id} is not pending (or does not exist); nothing changed."));
    }
    println!("Purchase {id}: failed. The technician sees: {reason}");
}
