//! Settles credit purchases whose charge request ended without a clear
//! answer (docs/qa/vacios-mvp.md, MVP-16).
//!
//! `purchase_credits` leaves a purchase `pending` when Culqi timed out or
//! failed on its side: the card may or may not have been charged. Until
//! now nothing ever looked again, so a technician could pay and never get
//! the credits, and a retry with the same id answered "pending" forever.
//!
//! Two things look again, both through here:
//!
//! * Culqi's webhook (`POST /webhooks/culqi`), as soon as the charge exists.
//! * A sweep every few minutes, for the purchases no webhook settled.
//!
//! Neither trusts what it was told. The charge is read back from Culqi with
//! the secret key, and it is credited only if Culqi says it succeeded, for
//! this purchase, for the amount and currency of the pack. A forged webhook
//! can therefore do no more than make the server ask Culqi a question.
//!
//! Nothing here marks a purchase `failed`. "Culqi has no charge for it" is
//! not proof that no money moved (the search could miss it), and failing a
//! paid purchase costs the technician real money, while leaving a pending
//! one costs nothing. Those are settled by a person:
//! `cargo run --bin admin -- purchases`.

use std::sync::Arc;
use std::time::Duration;

use uuid::Uuid;

use crate::features::credits::domain::{CreditError, CreditPurchase, CreditRepository, PurchaseStatus, ReconciledBy};
use crate::features::job::application::{ChargeFound, ChargeLookup, PaymentError, PaymentGateway};

/// A purchase younger than this may still be in flight: the charge request
/// waits up to 20 seconds for Culqi, and a webhook usually lands within a
/// minute. The sweep leaves it alone.
pub const SWEEP_MIN_AGE_MINUTES: i64 = 15;
/// Older pending purchases are left for a person to settle.
pub const SWEEP_MAX_AGE_DAYS: i64 = 30;
const SWEEP_BATCH: i64 = 50;
const SWEEP_INTERVAL: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReconcileOutcome {
    /// It was pending, Culqi confirmed the charge, and the credits are in.
    Credited,
    /// Already paid or failed: nothing to do.
    AlreadySettled,
    /// Culqi has no successful charge for it (yet).
    NotCharged,
    /// Culqi has a charge, but not one that pays for this purchase: another
    /// purchase's tag, another amount or another currency. Logged loudly.
    Mismatch,
    /// No purchase with that id here.
    UnknownPurchase,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SweepReport {
    pub checked: usize,
    pub credited: usize,
}

pub struct ReconcilePurchasesUseCase {
    credit_repo: Arc<dyn CreditRepository>,
    payment_gateway: Arc<dyn PaymentGateway>,
}

impl ReconcilePurchasesUseCase {
    pub fn new(credit_repo: Arc<dyn CreditRepository>, payment_gateway: Arc<dyn PaymentGateway>) -> Self {
        Self { credit_repo, payment_gateway }
    }

    /// Asks Culqi about one purchase. `charge_id` is the charge a webhook
    /// named, if any; it only says where to look.
    pub async fn reconcile(
        &self,
        purchase_id: Uuid,
        charge_id: Option<String>,
        by: ReconciledBy,
    ) -> Result<ReconcileOutcome, CreditError> {
        let Some(purchase) = self.credit_repo.find_purchase(purchase_id).await? else {
            return Ok(ReconcileOutcome::UnknownPurchase);
        };
        self.reconcile_purchase(&purchase, charge_id, None, by).await
    }

    async fn reconcile_purchase(
        &self,
        purchase: &CreditPurchase,
        charge_id: Option<String>,
        email: Option<String>,
        by: ReconciledBy,
    ) -> Result<ReconcileOutcome, CreditError> {
        if purchase.status != PurchaseStatus::Pending {
            return Ok(ReconcileOutcome::AlreadySettled);
        }

        let lookup = ChargeLookup { purchase_id: purchase.id, charge_id, amount_cents: purchase.amount_cents, email };
        let found = match self.payment_gateway.find_charge(&lookup).await {
            Ok(found) => found,
            Err(PaymentError::Internal(reason)) => {
                tracing::error!(purchase_id = %purchase.id, %reason, "could not ask Culqi about a pending purchase");
                return Err(CreditError::PaymentUnavailable);
            }
            Err(_) => return Err(CreditError::PaymentUnavailable),
        };

        let Some(charge) = found else {
            return Ok(ReconcileOutcome::NotCharged);
        };
        match judge(purchase, &charge) {
            Judgement::Pays => {
                let credited = self
                    .credit_repo
                    .reconcile_purchase(purchase.id, &charge.gateway_reference, by)
                    .await?;
                if credited {
                    tracing::info!(
                        purchase_id = %purchase.id,
                        charge = %charge.gateway_reference,
                        by = by.as_str(),
                        "pending credit purchase settled as paid"
                    );
                    Ok(ReconcileOutcome::Credited)
                } else {
                    Ok(ReconcileOutcome::AlreadySettled)
                }
            }
            Judgement::NotCharged => Ok(ReconcileOutcome::NotCharged),
            Judgement::Mismatch(why) => {
                tracing::error!(
                    purchase_id = %purchase.id,
                    charge = %charge.gateway_reference,
                    why,
                    "a Culqi charge was offered for a purchase it does not pay for"
                );
                Ok(ReconcileOutcome::Mismatch)
            }
        }
    }

    /// One pass over the stale pending purchases. A purchase Culqi cannot be
    /// asked about right now is skipped and tried on the next pass.
    pub async fn sweep(&self) -> Result<SweepReport, CreditError> {
        let pending = self
            .credit_repo
            .stale_pending_purchases(
                chrono::Duration::minutes(SWEEP_MIN_AGE_MINUTES),
                chrono::Duration::days(SWEEP_MAX_AGE_DAYS),
                SWEEP_BATCH,
            )
            .await?;
        let mut report = SweepReport::default();
        for item in pending {
            report.checked += 1;
            match self.reconcile_purchase(&item.purchase, None, item.email, ReconciledBy::Sweep).await {
                Ok(ReconcileOutcome::Credited) => report.credited += 1,
                Ok(_) => {}
                // Culqi down: the rest would fail the same way.
                Err(CreditError::PaymentUnavailable) => break,
                Err(error) => return Err(error),
            }
        }
        Ok(report)
    }

    /// Runs [`Self::sweep`] every [`SWEEP_INTERVAL`] for the life of the
    /// process. Conditional updates make two machines sweeping harmless.
    pub fn spawn(self) {
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(SWEEP_INTERVAL);
            loop {
                ticker.tick().await;
                match self.sweep().await {
                    Ok(report) if report.checked > 0 => {
                        tracing::info!(checked = report.checked, credited = report.credited, "pending purchase sweep");
                    }
                    Ok(_) => {}
                    Err(error) => tracing::warn!(%error, "pending purchase sweep failed"),
                }
            }
        });
    }
}

enum Judgement {
    Pays,
    NotCharged,
    Mismatch(&'static str),
}

/// Whether `charge` is the payment for `purchase`. Pure, so every refusal
/// is tested without a database.
fn judge(purchase: &CreditPurchase, charge: &ChargeFound) -> Judgement {
    if charge.purchase_id != Some(purchase.id) {
        return Judgement::Mismatch("the charge is tagged with another purchase, or none");
    }
    if !charge.succeeded {
        return Judgement::NotCharged;
    }
    if charge.amount_cents != i64::from(purchase.amount_cents) {
        return Judgement::Mismatch("the amount differs from the pack's");
    }
    if charge.currency != "PEN" {
        return Judgement::Mismatch("the currency is not PEN");
    }
    Judgement::Pays
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn purchase() -> CreditPurchase {
        CreditPurchase {
            id: Uuid::new_v4(),
            technician_profile_id: 1,
            pack_id: "pack_5".to_string(),
            credits: 5,
            amount_cents: 2000,
            status: PurchaseStatus::Pending,
            gateway: None,
            gateway_reference: None,
            failure_message: None,
            simulated: false,
            created_at: Utc::now(),
        }
    }

    fn charge_for(p: &CreditPurchase) -> ChargeFound {
        ChargeFound {
            gateway_reference: "chr_test_1".to_string(),
            amount_cents: i64::from(p.amount_cents),
            currency: "PEN".to_string(),
            purchase_id: Some(p.id),
            succeeded: true,
        }
    }

    #[test]
    fn only_a_successful_charge_for_this_purchase_amount_and_currency_pays_for_it() {
        let p = purchase();
        assert!(matches!(judge(&p, &charge_for(&p)), Judgement::Pays));

        let other = ChargeFound { purchase_id: Some(Uuid::new_v4()), ..charge_for(&p) };
        assert!(matches!(judge(&p, &other), Judgement::Mismatch(_)));
        let untagged = ChargeFound { purchase_id: None, ..charge_for(&p) };
        assert!(matches!(judge(&p, &untagged), Judgement::Mismatch(_)));
        let cheaper = ChargeFound { amount_cents: 100, ..charge_for(&p) };
        assert!(matches!(judge(&p, &cheaper), Judgement::Mismatch(_)));
        let dollars = ChargeFound { currency: "USD".to_string(), ..charge_for(&p) };
        assert!(matches!(judge(&p, &dollars), Judgement::Mismatch(_)));
        let declined = ChargeFound { succeeded: false, ..charge_for(&p) };
        assert!(matches!(judge(&p, &declined), Judgement::NotCharged));
    }
}
