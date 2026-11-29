use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::features::job::domain::expiry::{DIRECT_RESPONSE_HOURS, STALE_EXPIRY_DAYS, STALE_WARNING_DAYS};
use crate::features::job::domain::{
    ExpiryReason, ExpirySweep, JobError, JobOffer, JobPaymentRecord, JobRequest, JobRepository, JobStatus,
};
use crate::features::credits::domain::Wallet;
use crate::features::credits::domain::OPEN_AUCTION_TTL_DAYS;
use crate::features::credits::infrastructure::{read_wallet, wallet_on};
use crate::features::technician::domain::TechnicianProfile;

#[derive(sqlx::FromRow)]
struct JobRequestRow {
    id: Uuid,
    client_id: Uuid,
    technician_profile_id: Option<i32>,
    tech_team_id: Option<i32>,
    job_kind: String,
    status: String,
    timeline_step: i32,
    fee_type: String,
    fee_amount: i32,
    fee_paid: bool,
    payment_method: Option<String>,
    payment_done: bool,
    mobility_included: bool,
    agreed_price: Option<i32>,
    agreed_eta: Option<String>,
    rating: Option<i32>,
    title: Option<String>,
    address: Option<String>,
    category: Option<String>,
    district: Option<String>,
    comment: Option<String>,
    cancelled_at: Option<DateTime<Utc>>,
    cancelled_by: Option<Uuid>,
    cancellation_reason: Option<String>,
    version: i32,
    created_at: DateTime<Utc>,
}

impl TryFrom<JobRequestRow> for JobRequest {
    type Error = String;

    fn try_from(row: JobRequestRow) -> Result<Self, Self::Error> {
        let status = JobStatus::parse(&row.status)?;
        Ok(Self {
            id: row.id,
            client_id: row.client_id,
            technician_profile_id: row.technician_profile_id,
            tech_team_id: row.tech_team_id,
            job_kind: row.job_kind,
            status,
            timeline_step: row.timeline_step,
            fee_type: row.fee_type,
            fee_amount: row.fee_amount,
            fee_paid: row.fee_paid,
            payment_method: row.payment_method,
            payment_done: row.payment_done,
            mobility_included: row.mobility_included,
            agreed_price: row.agreed_price,
            agreed_eta: row.agreed_eta,
            rating: row.rating,
            title: row.title,
            address: row.address,
            category: row.category,
            district: row.district,
            comment: row.comment,
            cancelled_at: row.cancelled_at,
            cancelled_by: row.cancelled_by,
            cancellation_reason: row.cancellation_reason,
            version: row.version,
            created_at: row.created_at,
        })
    }
}

#[derive(sqlx::FromRow)]
struct JobOfferRow {
    id: i32,
    job_request_id: Uuid,
    technician_profile_id: i32,
    price: i32,
    eta: String,
    name: String,
    oficio: String,
    rating: f64,
    reviews: i32,
    verified: bool,
}

impl From<JobOfferRow> for JobOffer {
    fn from(row: JobOfferRow) -> Self {
        Self {
            id: row.id,
            job_request_id: row.job_request_id,
            technician_profile_id: row.technician_profile_id,
            price: row.price,
            eta: row.eta,
            mono: TechnicianProfile::get_mono(&row.name),
            name: row.name,
            oficio: row.oficio,
            rating: row.rating,
            reviews: row.reviews,
            verified: row.verified,
        }
    }
}

pub struct PostgresJobRepository {
    pool: PgPool,
}

impl PostgresJobRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}


/// The optimistic-concurrency UPDATE shared by `save_job_request` and
/// `assign_winner`: conditional on the version the caller read, so a
/// stale writer matches no rows instead of overwriting (GAP-07).
fn update_job_query(job: &JobRequest) -> sqlx::query::Query<'_, sqlx::Postgres, sqlx::postgres::PgArguments> {
    sqlx::query(
        "UPDATE job_requests SET \
         technician_profile_id = $2, \
         tech_team_id = $3, \
         status = $4, \
         timeline_step = $5, \
         fee_paid = $6, \
         payment_method = $7, \
         payment_done = $8, \
         agreed_price = $9, \
         rating = $10, \
         comment = $11, \
         cancelled_at = $12, \
         cancelled_by = $13, \
         cancellation_reason = $14, \
         title = $16, \
         address = $17, \
         agreed_eta = $18, \
         last_activity_at = now(), \
         stale_warned_at = NULL, \
         version = version + 1 \
         WHERE id = $1 AND version = $15",
    )
    .bind(job.id)
    .bind(job.technician_profile_id)
    .bind(job.tech_team_id)
    .bind(job.status.as_str())
    .bind(job.timeline_step)
    .bind(job.fee_paid)
    .bind(&job.payment_method)
    .bind(job.payment_done)
    .bind(job.agreed_price)
    .bind(job.rating)
    .bind(&job.comment)
    .bind(job.cancelled_at)
    .bind(job.cancelled_by)
    .bind(&job.cancellation_reason)
    .bind(job.version)
    // `title` and `address` were write-once: the INSERT set them and
    // every later UPDATE ignored them, so an edit through any future
    // use case would have been silently dropped. Included so the
    // repository persists the whole aggregate it is handed.
    .bind(&job.title)
    .bind(&job.address)
    .bind(&job.agreed_eta)
}

/// Serializes every credit-moving operation of one technician (offer,
/// auction win, direct acceptance) on their profile row.
async fn lock_technician(tx: &mut sqlx::PgConnection, technician_profile_id: i32) -> Result<(), JobError> {
    sqlx::query("SELECT id FROM technician_profiles WHERE id = $1 FOR UPDATE")
        .bind(technician_profile_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?
        .ok_or(JobError::Unauthorized)?;
    Ok(())
}

impl PostgresJobRepository {
    /// Saves a job that just started for its technician and debits them
    /// one credit, atomically and under their row lock. With
    /// `require_free_credit`, refuses (InsufficientCredits) unless a credit
    /// not held by open offers is available.
    async fn start_job_charging_credit(&self, job: &JobRequest, require_free_credit: bool) -> Result<(), JobError> {
        let technician_profile_id = job
            .technician_profile_id
            .ok_or_else(|| JobError::Repository("starting a job without a technician".to_string()))?;
        let repo_err = |e: sqlx::Error| JobError::Repository(e.to_string());

        let mut tx = self.pool.begin().await.map_err(repo_err)?;
        lock_technician(&mut tx, technician_profile_id).await?;

        if require_free_credit {
            let wallet = wallet_on(&mut tx, technician_profile_id).await.map_err(repo_err)?;
            if !wallet.can_bid() {
                return Err(JobError::InsufficientCredits);
            }
        }

        let result = update_job_query(job).execute(&mut *tx).await.map_err(repo_err)?;
        if result.rows_affected() == 0 {
            return Err(JobError::ConcurrentModification);
        }

        sqlx::query(
            "INSERT INTO credit_ledger (technician_profile_id, delta, reason, job_request_id) \
             VALUES ($1, -1, 'job_won', $2) \
             ON CONFLICT (job_request_id, technician_profile_id) WHERE reason = 'job_won' DO NOTHING",
        )
        .bind(technician_profile_id)
        .bind(job.id)
        .execute(&mut *tx)
        .await
        .map_err(repo_err)?;

        tx.commit().await.map_err(repo_err)
    }
}

#[async_trait]
impl JobRepository for PostgresJobRepository {
    async fn create_job_request(&self, job: &JobRequest) -> Result<(), JobError> {
        sqlx::query(
            "INSERT INTO job_requests (id, client_id, technician_profile_id, tech_team_id, job_kind, status, timeline_step, fee_type, fee_amount, fee_paid, payment_method, payment_done, mobility_included, agreed_price, agreed_eta, rating, title, address, category, district, comment, cancelled_at, cancelled_by, cancellation_reason, version, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26)",
        )
        .bind(job.id)
        .bind(job.client_id)
        .bind(job.technician_profile_id)
        .bind(job.tech_team_id)
        .bind(&job.job_kind)
        .bind(job.status.as_str())
        .bind(job.timeline_step)
        .bind(&job.fee_type)
        .bind(job.fee_amount)
        .bind(job.fee_paid)
        .bind(&job.payment_method)
        .bind(job.payment_done)
        .bind(job.mobility_included)
        .bind(job.agreed_price)
        .bind(&job.agreed_eta)
        .bind(job.rating)
        .bind(&job.title)
        .bind(&job.address)
        .bind(&job.category)
        .bind(&job.district)
        .bind(&job.comment)
        .bind(job.cancelled_at)
        .bind(job.cancelled_by)
        .bind(&job.cancellation_reason)
        .bind(job.version)
        .bind(job.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?;

        Ok(())
    }

    async fn find_job_request_by_id(&self, id: Uuid) -> Result<Option<JobRequest>, JobError> {
        let row = sqlx::query_as::<_, JobRequestRow>(
            "SELECT id, client_id, technician_profile_id, tech_team_id, job_kind, status, timeline_step, \
             fee_type, fee_amount, fee_paid, payment_method, payment_done, mobility_included, agreed_price, agreed_eta, rating, title, address, category, district, comment, cancelled_at, cancelled_by, cancellation_reason, version, created_at \
             FROM job_requests WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?;

        match row {
            Some(r) => {
                let job = JobRequest::try_from(r).map_err(|err| JobError::Repository(err))?;
                Ok(Some(job))
            }
            None => Ok(None),
        }
    }

    async fn save_job_request(&self, job: &JobRequest) -> Result<(), JobError> {
        let result = update_job_query(job)
            .execute(&self.pool)
            .await
            .map_err(|e| JobError::Repository(e.to_string()))?;

        if result.rows_affected() == 0 {
            // Either someone else moved the job on, or it is gone. Both
            // mean this decision was made against stale information, and
            // both are a conflict rather than a server fault.
            return Err(JobError::ConcurrentModification);
        }

        Ok(())
    }

    async fn assign_winner(&self, job: &JobRequest) -> Result<(), JobError> {
        // The winner's offer already reserved this credit at submission
        // (wallet `reserved`), so no free credit is required here.
        self.start_job_charging_credit(job, false).await
    }

    async fn accept_direct_job(&self, job: &JobRequest) -> Result<(), JobError> {
        // A direct hire had no offer reserving a credit: acceptance needs
        // a free one, checked under the same lock as offers.
        self.start_job_charging_credit(job, true).await
    }

    async fn cancel_job(&self, job: &JobRequest, refund_technician_credit: bool) -> Result<(), JobError> {
        let repo_err = |e: sqlx::Error| JobError::Repository(e.to_string());
        let mut tx = self.pool.begin().await.map_err(repo_err)?;

        let result = update_job_query(job).execute(&mut *tx).await.map_err(repo_err)?;
        if result.rows_affected() == 0 {
            return Err(JobError::ConcurrentModification);
        }

        if refund_technician_credit {
            // Gives back exactly the credit this job charged the technician
            // now on it (if it did), once: the partial unique index on
            // refunds absorbs retries. Scoped to that technician because an
            // auction someone withdrew from can be won again (MVP-09), and
            // the one who left must not be paid back.
            sqlx::query(
                "INSERT INTO credit_ledger (technician_profile_id, delta, reason, job_request_id) \
                 SELECT technician_profile_id, 1, 'refund', job_request_id FROM credit_ledger \
                 WHERE job_request_id = $1 AND technician_profile_id = $2 AND reason = 'job_won' \
                 ON CONFLICT (job_request_id, technician_profile_id) WHERE reason = 'refund' DO NOTHING",
            )
            .bind(job.id)
            .bind(job.technician_profile_id)
            .execute(&mut *tx)
            .await
            .map_err(repo_err)?;
        }

        tx.commit().await.map_err(repo_err)
    }

    async fn count_open_jobs_by_client(&self, client_id: Uuid) -> Result<i64, JobError> {
        let (count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*)::BIGINT FROM job_requests \
             WHERE client_id = $1 AND status IN ('pending', 'active') \
               AND NOT (job_kind = 'bidding' AND status = 'pending' AND created_at <= now() - make_interval(days => $2))",
        )
        .bind(client_id)
        .bind(OPEN_AUCTION_TTL_DAYS)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?;
        Ok(count)
    }

    async fn technician_wallet(&self, technician_profile_id: i32) -> Result<Wallet, JobError> {
        read_wallet(&self.pool, technician_profile_id)
            .await
            .map_err(|e| JobError::Repository(e.to_string()))
    }

    async fn find_offers_by_job_id(&self, job_request_id: Uuid) -> Result<Vec<JobOffer>, JobError> {
        let rows = sqlx::query_as::<_, JobOfferRow>(
            "SELECT jo.id, jo.job_request_id, jo.technician_profile_id, jo.price, jo.eta, \
             u.name, tp.oficio, tp.rating, tp.reviews, tp.is_verified as verified \
             FROM job_offers jo \
             JOIN technician_profiles tp ON jo.technician_profile_id = tp.id \
             JOIN users u ON tp.user_id = u.id \
             WHERE jo.job_request_id = $1",
        )
        .bind(job_request_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?;

        Ok(rows.into_iter().map(JobOffer::from).collect())
    }

    async fn find_offer_by_id(&self, id: i32) -> Result<Option<JobOffer>, JobError> {
        let row = sqlx::query_as::<_, JobOfferRow>(
            "SELECT jo.id, jo.job_request_id, jo.technician_profile_id, jo.price, jo.eta, \
             u.name, tp.oficio, tp.rating, tp.reviews, tp.is_verified as verified \
             FROM job_offers jo \
             JOIN technician_profiles tp ON jo.technician_profile_id = tp.id \
             JOIN users u ON tp.user_id = u.id \
             WHERE jo.id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?;

        Ok(row.map(JobOffer::from))
    }

    async fn add_job_offer(&self, job_request_id: Uuid, technician_profile_id: i32, price: i32, eta: String) -> Result<(), JobError> {
        let repo_err = |e: sqlx::Error| JobError::Repository(e.to_string());

        // Check-and-insert under the technician's row lock. Before audit
        // run-1 the wallet was read in one statement and the offer
        // inserted in another, so concurrent submissions all saw the same
        // free credit and the balance could go arbitrarily negative.
        let mut tx = self.pool.begin().await.map_err(repo_err)?;
        lock_technician(&mut tx, technician_profile_id).await?;

        let wallet = wallet_on(&mut tx, technician_profile_id).await.map_err(repo_err)?;
        if !wallet.can_bid() {
            return Err(JobError::InsufficientCredits);
        }

        sqlx::query(
            "INSERT INTO job_offers (job_request_id, technician_profile_id, price, eta) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(job_request_id)
        .bind(technician_profile_id)
        .bind(price)
        .bind(&eta)
        .execute(&mut *tx)
        .await
        .map_err(repo_err)?;

        tx.commit().await.map_err(repo_err)
    }

    async fn find_client_history(&self, client_id: Uuid) -> Result<Vec<JobRequest>, JobError> {
        let rows = sqlx::query_as::<_, JobRequestRow>(
            "SELECT id, client_id, technician_profile_id, tech_team_id, job_kind, status, timeline_step, \
             fee_type, fee_amount, fee_paid, payment_method, payment_done, mobility_included, agreed_price, agreed_eta, rating, title, address, category, district, comment, cancelled_at, cancelled_by, cancellation_reason, version, created_at \
             FROM job_requests WHERE client_id = $1 ORDER BY created_at DESC",
        )
        .bind(client_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?;

        let mut jobs = Vec::new();
        for r in rows {
            let job = JobRequest::try_from(r).map_err(|err| JobError::Repository(err))?;
            jobs.push(job);
        }
        Ok(jobs)
    }

    async fn find_assigned_jobs(&self, technician_profile_id: i32) -> Result<Vec<JobRequest>, JobError> {
        let rows = sqlx::query_as::<_, JobRequestRow>(
            "SELECT id, client_id, technician_profile_id, tech_team_id, job_kind, status, timeline_step, \
             fee_type, fee_amount, fee_paid, payment_method, payment_done, mobility_included, agreed_price, agreed_eta, rating, title, address, category, district, comment, cancelled_at, cancelled_by, cancellation_reason, version, created_at \
             FROM job_requests WHERE technician_profile_id = $1 ORDER BY created_at DESC LIMIT 100",
        )
        .bind(technician_profile_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?;

        let mut jobs = Vec::new();
        for r in rows {
            let job = JobRequest::try_from(r).map_err(|err| JobError::Repository(err))?;
            jobs.push(job);
        }
        Ok(jobs)
    }

    async fn withdraw_job(&self, job: &JobRequest, technician_profile_id: i32, reason: &str) -> Result<(), JobError> {
        let repo_err = |e: sqlx::Error| JobError::Repository(e.to_string());
        let mut tx = self.pool.begin().await.map_err(repo_err)?;

        let result = update_job_query(job).execute(&mut *tx).await.map_err(repo_err)?;
        if result.rows_affected() == 0 {
            return Err(JobError::ConcurrentModification);
        }

        sqlx::query(
            "INSERT INTO job_withdrawals (job_request_id, technician_profile_id, reason) VALUES ($1, $2, $3) \
             ON CONFLICT (job_request_id, technician_profile_id) DO NOTHING",
        )
        .bind(job.id)
        .bind(technician_profile_id)
        .bind(reason)
        .execute(&mut *tx)
        .await
        .map_err(repo_err)?;

        // Their offer would otherwise still be on the client's list, and
        // choosing it again would hand the job back to the person who left.
        sqlx::query("DELETE FROM job_offers WHERE job_request_id = $1 AND technician_profile_id = $2")
            .bind(job.id)
            .bind(technician_profile_id)
            .execute(&mut *tx)
            .await
            .map_err(repo_err)?;

        tx.commit().await.map_err(repo_err)
    }

    async fn has_withdrawn(&self, job_request_id: Uuid, technician_profile_id: i32) -> Result<bool, JobError> {
        let (exists,): (bool,) = sqlx::query_as(
            "SELECT EXISTS (SELECT 1 FROM job_withdrawals WHERE job_request_id = $1 AND technician_profile_id = $2)",
        )
        .bind(job_request_id)
        .bind(technician_profile_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?;
        Ok(exists)
    }

    async fn expire_jobs(&self, now: DateTime<Utc>) -> Result<ExpirySweep, JobError> {
        let repo_err = |e: sqlx::Error| JobError::Repository(e.to_string());
        let mut sweep = ExpirySweep::default();

        // Each rule is one UPDATE that also bumps `version`, so a client or
        // technician acting on the job at the same moment gets a clean
        // ConcurrentModification instead of overwriting the expiry. No
        // credit moves: an unanswered auction or direct request never
        // charged one, and a job left to go stale keeps it spent, as a
        // withdrawal does.
        // Written out whole rather than assembled: every query this server
        // runs is a literal that can be read and audited as is.
        let rules: [(ExpiryReason, &'static str, chrono::Duration); 3] = [
            (
                ExpiryReason::AuctionUnanswered,
                "UPDATE job_requests SET status = 'cancelled', cancelled_at = $2, cancelled_by = NULL, \
                 cancellation_reason = $3, version = version + 1 \
                 WHERE job_kind = 'bidding' AND status = 'pending' AND technician_profile_id IS NULL \
                   AND created_at <= $1 \
                 RETURNING id",
                chrono::Duration::days(OPEN_AUCTION_TTL_DAYS as i64),
            ),
            (
                ExpiryReason::DirectUnanswered,
                "UPDATE job_requests SET status = 'cancelled', cancelled_at = $2, cancelled_by = NULL, \
                 cancellation_reason = $3, version = version + 1 \
                 WHERE job_kind = 'direct' AND status = 'pending' AND created_at <= $1 \
                 RETURNING id",
                chrono::Duration::hours(DIRECT_RESPONSE_HOURS),
            ),
            (
                ExpiryReason::Stale,
                "UPDATE job_requests SET status = 'cancelled', cancelled_at = $2, cancelled_by = NULL, \
                 cancellation_reason = $3, version = version + 1 \
                 WHERE status = 'active' AND last_activity_at <= $1 \
                 RETURNING id",
                chrono::Duration::days(STALE_EXPIRY_DAYS),
            ),
        ];

        for (reason, query, age) in rules {
            let ids: Vec<(Uuid,)> = sqlx::query_as(query)
                .bind(now - age)
                .bind(now)
                .bind(reason.cancellation_reason())
                .fetch_all(&self.pool)
                .await
                .map_err(repo_err)?;
            sweep.expired.extend(ids.into_iter().map(|(id,)| (id, reason)));
        }

        // A reminder, not a change to the job: `version` and
        // `last_activity_at` stay as they are.
        let warned: Vec<(Uuid,)> = sqlx::query_as(
            "UPDATE job_requests SET stale_warned_at = $2 \
             WHERE status = 'active' AND stale_warned_at IS NULL AND last_activity_at <= $1 \
             RETURNING id",
        )
        .bind(now - chrono::Duration::days(STALE_WARNING_DAYS))
        .bind(now)
        .fetch_all(&self.pool)
        .await
        .map_err(repo_err)?;
        sweep.warned = warned.into_iter().map(|(id,)| id).collect();

        Ok(sweep)
    }

    async fn find_open_bidding_jobs(
        &self,
        technician_profile_id: i32,
        categories: &[String],
        districts: &[String],
    ) -> Result<Vec<JobRequest>, JobError> {
        let rows = sqlx::query_as::<_, JobRequestRow>(
            "SELECT id, client_id, technician_profile_id, tech_team_id, job_kind, status, timeline_step, \
             fee_type, fee_amount, fee_paid, payment_method, payment_done, mobility_included, agreed_price, agreed_eta, rating, title, address, category, district, comment, cancelled_at, cancelled_by, cancellation_reason, version, created_at \
             FROM job_requests \
             WHERE job_kind = 'bidding' AND status = 'pending' AND technician_profile_id IS NULL \
             AND created_at > now() - make_interval(days => $2) \
             AND NOT EXISTS (SELECT 1 FROM job_offers jo WHERE jo.job_request_id = job_requests.id AND jo.technician_profile_id = $1) \
             AND (category IS NULL OR category = ANY($3)) \
             AND (district IS NULL OR district = ANY($4)) \
             ORDER BY created_at DESC LIMIT 100",
        )
        .bind(technician_profile_id)
        .bind(OPEN_AUCTION_TTL_DAYS)
        .bind(categories)
        .bind(districts)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?;

        let mut jobs = Vec::new();
        for r in rows {
            let job = JobRequest::try_from(r).map_err(|err| JobError::Repository(err))?;
            jobs.push(job);
        }
        Ok(jobs)
    }

    async fn record_job_payment(&self, payment: &JobPaymentRecord) -> Result<(), JobError> {
        sqlx::query(
            "INSERT INTO job_payments \
             (job_request_id, gateway, gateway_reference, amount_soles, payment_method, status, idempotency_key, simulated) \
             VALUES ($1, $2, $3, $4, $5, 'captured', $6, $7)",
        )
        .bind(payment.job_request_id)
        .bind(&payment.gateway)
        .bind(&payment.gateway_reference)
        .bind(payment.amount_soles)
        .bind(&payment.payment_method)
        .bind(payment.idempotency_key)
        .bind(payment.simulated)
        .execute(&self.pool)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?;

        Ok(())
    }

    async fn find_job_payment_by_idempotency_key(
        &self,
        idempotency_key: Uuid,
    ) -> Result<Option<JobPaymentRecord>, JobError> {
        let row = sqlx::query_as::<_, JobPaymentRow>(
            "SELECT job_request_id, gateway, gateway_reference, amount_soles, payment_method, idempotency_key, simulated \
             FROM job_payments WHERE idempotency_key = $1",
        )
        .bind(idempotency_key)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| JobError::Repository(e.to_string()))?;

        Ok(row.map(|r| JobPaymentRecord {
            job_request_id: r.job_request_id,
            gateway: r.gateway,
            gateway_reference: r.gateway_reference,
            amount_soles: r.amount_soles,
            payment_method: r.payment_method,
            idempotency_key: r.idempotency_key,
            simulated: r.simulated,
        }))
    }
}

#[derive(sqlx::FromRow)]
struct JobPaymentRow {
    job_request_id: Uuid,
    gateway: String,
    gateway_reference: String,
    amount_soles: i32,
    payment_method: String,
    idempotency_key: Uuid,
    simulated: bool,
}
