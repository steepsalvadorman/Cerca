use std::sync::Arc;

use crate::features::technician::domain::{TechTeam, TechnicianError, TechnicianProfile, TechnicianRepository};

pub struct ListProvidersOutput {
    pub technicians: Vec<TechnicianProfile>,
    pub teams: Vec<TechTeam>,
}

pub struct GetProvidersUseCase {
    technician_repo: Arc<dyn TechnicianRepository>,
}

impl GetProvidersUseCase {
    pub fn new(technician_repo: Arc<dyn TechnicianRepository>) -> Self {
        Self { technician_repo }
    }

    pub async fn execute(
        &self,
        category: Option<String>,
        district: Option<String>,
    ) -> Result<ListProvidersOutput, TechnicianError> {
        // Only verified technicians are listed (the repository filters):
        // the list is what a client hires from, and a direct hire to an
        // unreviewed account is refused anyway (vacios-mvp.md, MVP-05).
        // With a district, only technicians who cover it: the client is
        // looking for someone who will come to them (MVP-02).
        let technicians = self
            .technician_repo
            .list_profiles(category.as_deref(), district.as_deref())
            .await?;
        // Teams are retired with project jobs (MVP-04). The field stays,
        // empty, so app builds that still read it keep parsing.
        Ok(ListProvidersOutput { technicians, teams: Vec::new() })
    }
}
