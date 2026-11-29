use std::sync::Arc;
use uuid::Uuid;

use crate::features::job::domain::{JobError, JobRequest, JobRepository};
use crate::features::technician::domain::TechnicianRepository;

/// Pending or active jobs a client may hold at once.
pub const MAX_OPEN_JOBS_PER_CLIENT: i64 = 10;

pub struct CreateJobInput {
    pub client_id: Uuid,
    pub technician_profile_id: Option<i32>,
    pub tech_team_id: Option<i32>,
    pub job_kind: String, // "direct", "bidding", "project"
    pub title: Option<String>,
    pub address: Option<String>,
    /// Required for direct and bidding jobs by the HTTP layer
    /// (`CreateJobRequest::validate`), which also checks both against the
    /// catalog. Optional here so the use case can still build the
    /// legacy shape.
    pub category: Option<String>,
    pub district: Option<String>,
    pub mobility_included: Option<bool>,
}

pub struct CreateJobUseCase {
    job_repo: Arc<dyn JobRepository>,
    technician_repo: Arc<dyn TechnicianRepository>,
}

impl CreateJobUseCase {
    pub fn new(job_repo: Arc<dyn JobRepository>, technician_repo: Arc<dyn TechnicianRepository>) -> Self {
        Self { job_repo, technician_repo }
    }

    pub async fn execute(&self, input: CreateJobInput) -> Result<JobRequest, JobError> {
        // Validate job kind
        if input.job_kind != "direct" && input.job_kind != "bidding" && input.job_kind != "project" {
            return Err(JobError::InvalidStatusTransition);
        }

        let valid_assignment = match input.job_kind.as_str() {
            "direct" => input.technician_profile_id.is_some() && input.tech_team_id.is_none(),
            "bidding" => input.technician_profile_id.is_none() && input.tech_team_id.is_none(),
            "project" => input.technician_profile_id.is_none() && input.tech_team_id.is_some(),
            _ => false,
        };
        if !valid_assignment {
            return Err(JobError::InvalidStatusTransition);
        }

        // Retired for the MVP: a project names a seed team that no user
        // operates, so the job could never be advanced, discussed or
        // finished (vacios-mvp.md, MVP-04). Refused after the shape check
        // so a malformed request still gets the generic answer.
        if input.job_kind == "project" {
            return Err(JobError::ProjectsUnavailable);
        }

        // A direct hire puts a stranger in the client's home, so it may
        // only name a technician a person has reviewed. Accepting is gated
        // too (`respond_direct_job.rs`); refusing here means the client
        // hears it now instead of waiting on a request nobody can take.
        if let Some(technician_profile_id) = input.technician_profile_id {
            let technician = self
                .technician_repo
                .find_profile_by_id(technician_profile_id)
                .await
                .map_err(|e| JobError::Repository(e.to_string()))?;
            if !technician.is_some_and(|t| t.is_verified) {
                return Err(JobError::TechnicianUnavailable);
            }
        }

        // Every open job lands in somebody else's list (the named
        // technician's inbox, or every technician's bidding feed). Without
        // a cap one account could flood those lists without limit.
        if self.job_repo.count_open_jobs_by_client(input.client_id).await? >= MAX_OPEN_JOBS_PER_CLIENT {
            return Err(JobError::TooManyOpenJobs);
        }

        // fee type matches the job kind
        let fee_type = input.job_kind.clone();

        let mut job = JobRequest::new(
            input.client_id,
            input.technician_profile_id,
            input.tech_team_id,
            input.job_kind,
            fee_type,
            input.title,
            input.address,
            input.mobility_included.unwrap_or(true),
        );
        job.category = input.category;
        job.district = input.district;

        self.job_repo.create_job_request(&job).await?;
        Ok(job)
    }
}
