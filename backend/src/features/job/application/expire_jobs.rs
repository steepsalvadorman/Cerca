use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::features::job::domain::{ExpirySweep, JobError, JobRepository};
use crate::features::notifications::application::Notifier;
use crate::features::notifications::domain::PushEvent;

/// How often the sweeper runs. The windows it enforces are days long, so
/// a few minutes of lag is invisible, and one pass is a handful of
/// indexed UPDATEs.
pub const SWEEP_INTERVAL: Duration = Duration::from_secs(10 * 60);

/// Ends the jobs nobody is going to move (docs/qa/vacios-mvp.md, MVP-11):
/// auctions nobody was chosen in, direct requests nobody answered, and
/// active jobs that stopped moving. Before this an unanswered direct
/// request held one of the client's ten slots for good, and an abandoned
/// active job could never be closed or rated.
pub struct ExpireJobsUseCase {
    job_repo: Arc<dyn JobRepository>,
    notifier: Notifier,
}

impl ExpireJobsUseCase {
    pub fn new(job_repo: Arc<dyn JobRepository>, notifier: Notifier) -> Self {
        Self { job_repo, notifier }
    }

    /// One pass as of `now`, telling each person concerned.
    pub async fn execute(&self, now: DateTime<Utc>) -> Result<ExpirySweep, JobError> {
        let sweep = self.job_repo.expire_jobs(now).await?;
        for (job_id, reason) in &sweep.expired {
            self.notifier.notify(PushEvent::JobExpired { job_id: *job_id, reason: *reason });
        }
        for job_id in &sweep.warned {
            self.notifier.notify(PushEvent::JobGoingStale { job_id: *job_id });
        }
        Ok(sweep)
    }

    /// Runs [`Self::execute`] every [`SWEEP_INTERVAL`] for the life of the
    /// process. A failed pass is logged and the next one tries again.
    /// One machine runs this (fly.toml keeps a single instance); with more,
    /// each would sweep, which is harmless (the UPDATEs are conditional) but
    /// would send each notification once per machine.
    pub fn spawn(self) {
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(SWEEP_INTERVAL);
            loop {
                ticker.tick().await;
                match self.execute(Utc::now()).await {
                    Ok(sweep) if !sweep.expired.is_empty() || !sweep.warned.is_empty() => {
                        tracing::info!(expired = sweep.expired.len(), warned = sweep.warned.len(), "job expiry pass");
                    }
                    Ok(_) => {}
                    Err(error) => tracing::warn!(%error, "job expiry pass failed"),
                }
            }
        });
    }
}
