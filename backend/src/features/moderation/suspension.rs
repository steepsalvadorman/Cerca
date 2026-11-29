//! Suspending an account (docs/qa/vacios-mvp.md, MVP-13 and MVP-22).
//!
//! A reviewer decides, from a report or otherwise, with
//! `cargo run --bin admin -- suspend <user-id> --reason "…"`. From then on:
//!
//! * login and every request with any token answer 403 with
//!   [`SUSPENDED_MESSAGE`](crate::features::auth::domain::SUSPENDED_MESSAGE);
//! * the work that had not started ends: their open requests, the direct
//!   requests that named them and their offers on open auctions;
//! * a technician loses the verification, which takes them out of the
//!   directory and stops anyone from hiring them. Lifting the suspension
//!   does not give it back: a person decides that again, with
//!   `verify_technician`.
//!
//! Jobs already under way are not touched: the reviewer gets the list and
//! decides what to do with each one, usually by calling the client.

use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Suspension {
    pub cancelled_jobs: u64,
    pub removed_offers: u64,
    /// The technician was verified and no longer is.
    pub lost_verification: bool,
    /// Jobs under way, left for the reviewer.
    pub active_jobs: Vec<Uuid>,
}

/// Suspends the account. `None` when there is no such account, or it was
/// deleted. Suspending twice updates the reason and changes nothing else.
pub async fn suspend(pool: &PgPool, user_id: Uuid, reason: &str) -> Result<Option<Suspension>, sqlx::Error> {
    let mut tx = pool.begin().await?;

    // The lock keeps a new job or offer from slipping in while this runs.
    let found: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE id = $1 AND deleted_at IS NULL FOR UPDATE")
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?;
    if found.is_none() {
        return Ok(None);
    }

    sqlx::query(
        "UPDATE users SET suspended_at = COALESCE(suspended_at, now()), suspension_reason = $2 WHERE id = $1",
    )
    .bind(user_id)
    .bind(reason)
    .execute(&mut *tx)
    .await?;

    let mut summary = Suspension::default();

    // What the other person reads on the cancelled request. It says what
    // they need to know (it will not happen) and nothing about why.
    summary.cancelled_jobs += sqlx::query(
        "UPDATE job_requests SET status = 'cancelled', cancelled_at = now(), cancelled_by = NULL, \
         cancellation_reason = 'Cerca canceló esta solicitud', version = version + 1 \
         WHERE client_id = $1 AND status = 'pending'",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    summary.cancelled_jobs += sqlx::query(
        "UPDATE job_requests SET status = 'cancelled', cancelled_at = now(), cancelled_by = NULL, \
         cancellation_reason = 'El técnico ya no está disponible', version = version + 1 \
         WHERE status = 'pending' AND technician_profile_id IN (SELECT id FROM technician_profiles WHERE user_id = $1)",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    summary.removed_offers = sqlx::query(
        "DELETE FROM job_offers jo USING job_requests jr \
         WHERE jo.job_request_id = jr.id AND jr.status = 'pending' \
           AND jo.technician_profile_id IN (SELECT id FROM technician_profiles WHERE user_id = $1)",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    summary.lost_verification = sqlx::query(
        "UPDATE technician_profiles SET is_verified = FALSE WHERE user_id = $1 AND is_verified",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        > 0;

    let active: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT jr.id FROM job_requests jr \
         LEFT JOIN technician_profiles tp ON tp.id = jr.technician_profile_id \
         WHERE jr.status = 'active' AND (jr.client_id = $1 OR tp.user_id = $1) ORDER BY jr.created_at",
    )
    .bind(user_id)
    .fetch_all(&mut *tx)
    .await?;
    summary.active_jobs = active.into_iter().map(|(id,)| id).collect();

    tx.commit().await?;
    Ok(Some(summary))
}

/// Lifts the suspension. False when the account was not suspended.
pub async fn lift_suspension(pool: &PgPool, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE users SET suspended_at = NULL, suspension_reason = NULL WHERE id = $1 AND suspended_at IS NOT NULL",
    )
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
