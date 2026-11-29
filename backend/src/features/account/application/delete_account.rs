use std::sync::Arc;

use uuid::Uuid;

use crate::features::account::domain::{AccountError, AccountRepository};
use crate::features::technician::application::ObjectStorage;

/// What the person types to confirm. A word rather than a checkbox: this
/// cannot be undone, and a stray tap should not be enough.
pub const DELETE_CONFIRMATION: &str = "ELIMINAR";

/// Deletes the signed-in account (MVP-06; Google Play and the App Store
/// both require it, from inside the app).
///
/// Not a `DELETE FROM users`: the jobs, reviews and credit ledger it took
/// part in are also the other person's history and Cerca's accounting
/// records. Everything that describes the person goes; the row stays as
/// "Cuenta eliminada". The repository lists exactly what is erased.
///
/// Refused while a job is under way, because walking out of one by
/// deleting the account would skip the withdrawal and cancellation rules.
pub struct DeleteAccountUseCase {
    accounts: Arc<dyn AccountRepository>,
    storage: Arc<dyn ObjectStorage>,
}

impl DeleteAccountUseCase {
    pub fn new(accounts: Arc<dyn AccountRepository>, storage: Arc<dyn ObjectStorage>) -> Self {
        Self { accounts, storage }
    }

    pub async fn execute(&self, user_id: Uuid, confirmation: &str) -> Result<(), AccountError> {
        if confirmation.trim() != DELETE_CONFIRMATION {
            return Err(AccountError::ConfirmationRequired);
        }
        if self.accounts.active_job_count(user_id).await? > 0 {
            return Err(AccountError::ActiveJobs);
        }

        let deleted = self.accounts.delete_account(user_id).await?;

        // Identity papers in the bucket. After the commit, so a failure here
        // cannot leave the account half deleted; logged, so a file that
        // could not be removed is visible and can be removed by hand.
        for key in deleted.document_keys {
            if let Err(error) = self.storage.delete_object(&key).await {
                tracing::error!(%error, %key, "could not delete a document of a deleted account");
            }
        }
        Ok(())
    }
}
