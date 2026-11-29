//! Outgoing email: password reset and verification codes, and the copies
//! of each Libro de Reclamaciones sheet (docs/qa/vacios-mvp.md, MVP-06).
//!
//! One small port with three adapters: Resend in production, a logger for
//! local development (so a code can be read from the console), and a
//! recorder for tests.

use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::json;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email {
    pub to: String,
    pub subject: String,
    /// Plain text: codes and legal copies read fine without markup, and
    /// plain text is what lands in the inbox instead of in spam.
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EmailError {
    /// No provider configured: the feature that needs email answers 503.
    #[error("el envío de correos no está disponible")]
    Unavailable,
    #[error("no se pudo enviar el correo: {0}")]
    Failed(String),
}

#[async_trait]
pub trait EmailSender: Send + Sync {
    async fn send(&self, email: &Email) -> Result<(), EmailError>;

    /// False when nothing can be sent. Asked up front by endpoints that
    /// must answer the same whether or not an account exists: failing only
    /// when there was someone to write to would tell a caller exactly that.
    fn is_available(&self) -> bool {
        true
    }
}

/// Sends through Resend's HTTP API (https://resend.com/docs/api-reference).
pub struct ResendEmailSender {
    api_key: String,
    from: String,
    http: reqwest::Client,
}

impl ResendEmailSender {
    /// `from` must be an address on a domain verified in Resend, e.g.
    /// `Cerca <no-responder@cercadeti.pe>`.
    pub fn new(api_key: String, from: String) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("an HTTP client with a timeout always builds");
        Self { api_key, from, http }
    }
}

#[async_trait]
impl EmailSender for ResendEmailSender {
    async fn send(&self, email: &Email) -> Result<(), EmailError> {
        let response = self
            .http
            .post("https://api.resend.com/emails")
            .bearer_auth(&self.api_key)
            .json(&json!({
                "from": self.from,
                "to": [email.to],
                "subject": email.subject,
                "text": email.body,
            }))
            .send()
            .await
            .map_err(|e| EmailError::Failed(e.to_string()))?;
        if response.status().is_success() {
            return Ok(());
        }
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        Err(EmailError::Failed(format!("Resend answered {status}: {body}")))
    }
}

/// Local development only: writes the email to the log instead of sending
/// it, so a password reset can be tried without an email provider. `main`
/// refuses to use it with `APP_ENV=production`, where it would print codes
/// that unlock accounts into the logs.
pub struct LogEmailSender;

#[async_trait]
impl EmailSender for LogEmailSender {
    async fn send(&self, email: &Email) -> Result<(), EmailError> {
        tracing::warn!(to = %email.to, subject = %email.subject, "email NOT sent (no provider, development):\n{}", email.body);
        Ok(())
    }
}

/// No provider and not in development: everything that needs email fails
/// with [`EmailError::Unavailable`].
pub struct UnconfiguredEmailSender;

#[async_trait]
impl EmailSender for UnconfiguredEmailSender {
    async fn send(&self, _email: &Email) -> Result<(), EmailError> {
        Err(EmailError::Unavailable)
    }

    fn is_available(&self) -> bool {
        false
    }
}

/// Keeps every email instead of sending it, for tests.
#[derive(Default)]
pub struct RecordingEmailSender {
    sent: Mutex<Vec<Email>>,
}

impl RecordingEmailSender {
    pub fn sent(&self) -> Vec<Email> {
        self.sent.lock().unwrap().clone()
    }

    /// The last email sent to `to`, if any.
    pub fn last_to(&self, to: &str) -> Option<Email> {
        self.sent().into_iter().rev().find(|e| e.to == to)
    }
}

#[async_trait]
impl EmailSender for RecordingEmailSender {
    async fn send(&self, email: &Email) -> Result<(), EmailError> {
        self.sent.lock().unwrap().push(email.clone());
        Ok(())
    }
}
