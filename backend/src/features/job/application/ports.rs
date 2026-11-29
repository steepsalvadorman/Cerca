use async_trait::async_trait;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error, Clone)]
pub enum PaymentError {
    #[error("el proveedor de pagos no está disponible")]
    Unavailable,

    #[error("el pago fue rechazado")]
    Declined,

    /// Refused with a message meant for the payer ("fondos insuficientes",
    /// "tarjeta vencida"…), straight from the PSP.
    #[error("{user_message}")]
    Rejected { user_message: String },

    #[error("error interno de pagos: {0}")]
    Internal(String),
}

#[derive(Debug, Clone)]
pub struct PaymentCapture {
    pub gateway: String,
    pub gateway_reference: String,
    /// True when no real money moved (`PAYMENTS_MODE=fake`).
    pub simulated: bool,
}

/// A one-off charge against a token the app created with the PSP's
/// public key (card or Yape). Card data never reaches this server.
#[derive(Debug, Clone)]
pub struct TokenCharge {
    pub amount_cents: i32,
    pub email: String,
    pub source_id: String,
    pub description: String,
    pub idempotency_key: Uuid,
}

/// Port for charging Cerca's contact fee. Production will plug in a real
/// PSP; development and tests use `FakePaymentGateway` (GAP-14).
#[async_trait]
pub trait PaymentGateway: Send + Sync {
    async fn capture_fee(
        &self,
        amount_soles: i32,
        payment_method: &str,
        idempotency_key: Uuid,
    ) -> Result<PaymentCapture, PaymentError>;

    /// Charges a PSP token — how technicians pay for credit packs.
    async fn charge_token(&self, charge: &TokenCharge) -> Result<PaymentCapture, PaymentError>;

    /// Asks the PSP what became of a charge whose answer never arrived
    /// (MVP-16). `Ok(None)` means the PSP has no charge for it. Only an
    /// adapter that can ask answers; the rest say it is unavailable, and
    /// the purchase stays pending.
    async fn find_charge(&self, _lookup: &ChargeLookup) -> Result<Option<ChargeFound>, PaymentError> {
        Err(PaymentError::Unavailable)
    }
}

/// What is known about a purchase when asking the PSP for its charge.
#[derive(Debug, Clone)]
pub struct ChargeLookup {
    pub purchase_id: Uuid,
    /// The charge id, when a webhook named one. Without it the PSP is
    /// searched by amount and email for a charge tagged with `purchase_id`.
    pub charge_id: Option<String>,
    pub amount_cents: i32,
    pub email: Option<String>,
}

/// A charge as the PSP itself reports it, read with the secret key: never
/// what a webhook body claims.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChargeFound {
    pub gateway_reference: String,
    pub amount_cents: i64,
    pub currency: String,
    /// The `purchase_id` the charge was tagged with when it was created.
    pub purchase_id: Option<Uuid>,
    /// The PSP says the money was taken.
    pub succeeded: bool,
}
