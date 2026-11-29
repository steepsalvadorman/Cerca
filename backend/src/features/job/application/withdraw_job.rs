use std::sync::Arc;
use uuid::Uuid;

use crate::features::job::domain::{JobError, JobRepository, WithdrawalOutcome};
use crate::features::technician::domain::TechnicianRepository;

pub struct WithdrawJobInput {
    pub job_request_id: Uuid,
    pub technician_user_id: Uuid,
    /// Already validated by the HTTP layer: required, bounded.
    pub reason: String,
}

/// The technician on a job leaves it (docs/qa/vacios-mvp.md, MVP-09).
///
/// Before this the only way out was the client cancelling. A technician
/// who could not go had no way to say so in the app, so the client waited
/// on someone who was not coming; and if the client then cancelled before
/// any work, the technician even got their credit back, so not showing up
/// cost nothing.
///
/// Now leaving is an action of its own, with a reason, recorded on the
/// technician's profile and without a refund.
pub struct WithdrawJobUseCase {
    job_repo: Arc<dyn JobRepository>,
    technician_repo: Arc<dyn TechnicianRepository>,
}

impl WithdrawJobUseCase {
    pub fn new(job_repo: Arc<dyn JobRepository>, technician_repo: Arc<dyn TechnicianRepository>) -> Self {
        Self { job_repo, technician_repo }
    }

    pub async fn execute(&self, input: WithdrawJobInput) -> Result<WithdrawalOutcome, JobError> {
        let profile = self
            .technician_repo
            .find_profile_by_user_id(input.technician_user_id)
            .await
            .map_err(|e| JobError::Repository(e.to_string()))?
            .ok_or(JobError::Unauthorized)?;

        let mut job = self
            .job_repo
            .find_job_request_by_id(input.job_request_id)
            .await?
            .ok_or(JobError::JobNotFound)?;

        let outcome = job.withdraw(profile.id, input.technician_user_id, &input.reason)?;
        self.job_repo.withdraw_job(&job, profile.id, &input.reason).await?;
        Ok(outcome)
    }
}
