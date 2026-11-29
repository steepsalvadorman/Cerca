use async_trait::async_trait;
use uuid::Uuid;

use super::errors::CreditError;
use super::purchase::CreditPurchase;
use super::wallet::Wallet;

#[async_trait]
pub trait CreditRepository: Send + Sync {
    /// Reads the wallet, granting the one-time welcome credits first if
    /// this technician is verified and never had them.
    async fn wallet(&self, technician_profile_id: i32) -> Result<Wallet, CreditError>;
    async fn find_purchase(&self, id: Uuid) -> Result<Option<CreditPurchase>, CreditError>;
    async fn create_purchase(&self, purchase: &CreditPurchase) -> Result<(), CreditError>;
    /// Marks the purchase paid and adds its credits to the ledger, in one
    /// transaction. Safe to call twice: the second call adds nothing.
    async fn complete_purchase(
        &self,
        id: Uuid,
        gateway: &str,
        gateway_reference: &str,
        simulated: bool,
    ) -> Result<(), CreditError>;
    async fn fail_purchase(&self, id: Uuid, gateway: &str, message: &str) -> Result<(), CreditError>;

    /// Settles a purchase that is still `pending` as paid, crediting it
    /// once (MVP-16). Returns false, and changes nothing, when it was
    /// already settled one way or the other.
    async fn reconcile_purchase(
        &self,
        id: Uuid,
        gateway_reference: &str,
        reconciled_by: ReconciledBy,
    ) -> Result<bool, CreditError>;

    /// Purchases still `pending` that were created between `max_age` and
    /// `min_age` ago, oldest first, with the buyer's email when the account
    /// still has one.
    async fn stale_pending_purchases(
        &self,
        min_age: chrono::Duration,
        max_age: chrono::Duration,
        limit: i64,
    ) -> Result<Vec<PendingPurchase>, CreditError>;
}

/// Who settled a purchase the charge request itself left uncertain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReconciledBy {
    Webhook,
    Sweep,
    Manual,
}

impl ReconciledBy {
    pub fn as_str(&self) -> &'static str {
        match self {
            ReconciledBy::Webhook => "webhook",
            ReconciledBy::Sweep => "sweep",
            ReconciledBy::Manual => "manual",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PendingPurchase {
    pub purchase: CreditPurchase,
    pub email: Option<String>,
}
