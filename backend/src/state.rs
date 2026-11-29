use std::sync::Arc;

use crate::features::account::domain::AccountRepository;
use crate::features::auth::application::{IdentityVerifier, PasswordHasher, TokenService};
use crate::shared::email::EmailSender;
use crate::features::auth::domain::UserRepository;
use crate::features::technician::application::ObjectStorage;
use crate::features::technician::domain::TechnicianRepository;
use crate::features::client::domain::ClientRepository;
use crate::features::credits::application::PaymentsPublicConfig;
use crate::features::credits::domain::CreditRepository;
use crate::features::job::application::PaymentGateway;
use crate::features::job::domain::JobRepository;
use crate::features::notifications::domain::{DeviceTokenRepository, PushSender};
use crate::features::chat::domain::ChatRepository;
use crate::features::tracking::domain::TrackingRepository;

/// Shared application state injected into every handler via axum's
/// `State` extractor. Holds ports as trait objects so infrastructure
/// (Postgres, argon2, JWT) stays swappable behind the interfaces.
#[derive(Clone)]
pub struct AppState {
    pub user_repository: Arc<dyn UserRepository>,
    pub password_hasher: Arc<dyn PasswordHasher>,
    pub token_service: Arc<dyn TokenService>,
    pub identity_verifier: Arc<dyn IdentityVerifier>,
    pub technician_repository: Arc<dyn TechnicianRepository>,
    pub client_repository: Arc<dyn ClientRepository>,
    pub job_repository: Arc<dyn JobRepository>,
    pub payment_gateway: Arc<dyn PaymentGateway>,
    pub credit_repository: Arc<dyn CreditRepository>,
    pub payments_public: PaymentsPublicConfig,
    pub chat_repository: Arc<dyn ChatRepository>,
    pub tracking_repository: Arc<dyn TrackingRepository>,
    pub object_storage: Arc<dyn ObjectStorage>,
    pub device_token_repository: Arc<dyn DeviceTokenRepository>,
    /// `UnconfiguredPushSender` until `FCM_SERVICE_ACCOUNT_JSON` is set.
    pub push_sender: Arc<dyn PushSender>,
    pub account_repository: Arc<dyn AccountRepository>,
    /// Resend in production; `LogEmailSender` in local development.
    pub email_sender: Arc<dyn EmailSender>,
    pub complaint_repository: Arc<dyn crate::features::legal::complaints::ComplaintRepository>,
    /// Team inbox for Libro de Reclamaciones copies (`COMPLAINTS_INBOX`).
    pub complaints_inbox: Option<String>,
    pub report_repository: Arc<dyn crate::features::moderation::ReportRepository>,
    /// Where each "Reportar un problema" is copied (`REPORTS_INBOX`, or
    /// `COMPLAINTS_INBOX` when it is not set).
    pub reports_inbox: Option<String>,
    /// `CULQI_WEBHOOK_SECRET`: the `?token=` the Culqi webhook URL carries.
    /// `None` accepts any caller, which is safe (the charge is read back
    /// from Culqi) but lets anyone make the server ask.
    pub culqi_webhook_secret: Option<String>,
}
