use async_trait::async_trait;
use uuid::Uuid;

use super::errors::JobError;
use super::expiry::ExpirySweep;
use super::job_offer::JobOffer;
use super::job_payment::JobPaymentRecord;
use super::job_request::JobRequest;
use crate::features::credits::domain::Wallet;

#[async_trait]
pub trait JobRepository: Send + Sync {
    async fn create_job_request(&self, job: &JobRequest) -> Result<(), JobError>;
    async fn find_job_request_by_id(&self, id: Uuid) -> Result<Option<JobRequest>, JobError>;
    async fn save_job_request(&self, job: &JobRequest) -> Result<(), JobError>;
    /// Saves a job whose auction was just won *and* debits the winner one
    /// credit, atomically. Retrying debits nothing more.
    async fn assign_winner(&self, job: &JobRequest) -> Result<(), JobError>;
    /// Saves an accepted direct hire and debits the technician one credit,
    /// atomically; InsufficientCredits when no free credit is available.
    async fn accept_direct_job(&self, job: &JobRequest) -> Result<(), JobError>;
    /// Saves a cancelled job and, when asked, refunds the credit the job
    /// charged its technician (at most once per job).
    async fn cancel_job(&self, job: &JobRequest, refund_technician_credit: bool) -> Result<(), JobError>;
    /// Pending or active jobs of a client (expired auctions excluded).
    async fn count_open_jobs_by_client(&self, client_id: Uuid) -> Result<i64, JobError>;
    /// The technician's credits (see `credits::Wallet`).
    async fn technician_wallet(&self, technician_profile_id: i32) -> Result<Wallet, JobError>;
    async fn find_offers_by_job_id(&self, job_request_id: Uuid) -> Result<Vec<JobOffer>, JobError>;
    async fn find_offer_by_id(&self, id: i32) -> Result<Option<JobOffer>, JobError>;
    async fn add_job_offer(&self, job_request_id: Uuid, technician_profile_id: i32, price: i32, eta: String) -> Result<(), JobError>;
    async fn find_client_history(&self, client_id: Uuid) -> Result<Vec<JobRequest>, JobError>;
    async fn find_assigned_jobs(&self, technician_profile_id: i32) -> Result<Vec<JobRequest>, JobError>;
    /// Open auctions the technician has not bid on yet, limited to their
    /// trades and districts (see `JobRequest::is_for_area`).
    /// Saves a withdrawal (MVP-09): the job as `JobRequest::withdraw` left
    /// it, the record of who left and why, and, for an auction, the
    /// leaver's offer removed so the client cannot pick it again. Nothing
    /// is refunded.
    async fn withdraw_job(&self, job: &JobRequest, technician_profile_id: i32, reason: &str) -> Result<(), JobError>;

    /// Whether this technician withdrew from this job before.
    async fn has_withdrawn(&self, job_request_id: Uuid, technician_profile_id: i32) -> Result<bool, JobError>;

    /// One pass of the expiry rules (MVP-11) as of `now`: ends what has
    /// lapsed and flags active jobs about to. Idempotent: a job is ended
    /// or warned once.
    async fn expire_jobs(&self, now: chrono::DateTime<chrono::Utc>) -> Result<ExpirySweep, JobError>;

    async fn find_open_bidding_jobs(
        &self,
        technician_profile_id: i32,
        categories: &[String],
        districts: &[String],
    ) -> Result<Vec<JobRequest>, JobError>;
    async fn record_job_payment(&self, payment: &JobPaymentRecord) -> Result<(), JobError>;
    async fn find_job_payment_by_idempotency_key(
        &self,
        idempotency_key: Uuid,
    ) -> Result<Option<JobPaymentRecord>, JobError>;
}
