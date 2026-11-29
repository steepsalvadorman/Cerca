use std::sync::Arc;

use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::features::account::domain::{
    generate_code, hash_code, AccountError, AccountRepository, CodePurpose, CODE_COOLDOWN_SECONDS, CODE_TTL_MINUTES,
};
use crate::features::auth::domain::UserRepository;
use crate::shared::email::{Email as OutgoingEmail, EmailSender};

/// Emails a code to the signed-in person's own address (GAP-125). Proving
/// the inbox is what makes password recovery by email trustworthy.
pub struct RequestEmailVerificationUseCase {
    users: Arc<dyn UserRepository>,
    accounts: Arc<dyn AccountRepository>,
    email: Arc<dyn EmailSender>,
}

impl RequestEmailVerificationUseCase {
    pub fn new(users: Arc<dyn UserRepository>, accounts: Arc<dyn AccountRepository>, email: Arc<dyn EmailSender>) -> Self {
        Self { users, accounts, email }
    }

    pub async fn execute(&self, user_id: Uuid) -> Result<(), AccountError> {
        if !self.email.is_available() {
            return Err(AccountError::EmailUnavailable);
        }
        let repo = |e: crate::features::auth::domain::AuthError| AccountError::Repository(e.to_string());
        let user = self.users.find_by_id(user_id).await.map_err(repo)?.ok_or(AccountError::InvalidCode)?;

        let now = Utc::now();
        if let Some(last) = self.accounts.last_code_at(user_id, CodePurpose::EmailVerification).await?
            && now - last < Duration::seconds(CODE_COOLDOWN_SECONDS)
        {
            return Ok(());
        }

        let code = generate_code();
        self.accounts
            .issue_code(
                user_id,
                CodePurpose::EmailVerification,
                &hash_code(user_id, CodePurpose::EmailVerification, &code),
                now + Duration::minutes(CODE_TTL_MINUTES),
            )
            .await?;
        self.email
            .send(&OutgoingEmail {
                to: user.email.as_str().to_string(),
                subject: format!("{code} es tu código para verificar tu correo en Cerca"),
                body: format!(
                    "Hola, {name}:\n\nTu código de verificación es:\n\n    {code}\n\n\
                     Vence en {CODE_TTL_MINUTES} minutos.\n\n— Cerca",
                    name = user.name,
                ),
            })
            .await
            .map_err(|_| AccountError::EmailUnavailable)
    }
}

pub struct VerifyEmailUseCase {
    users: Arc<dyn UserRepository>,
    accounts: Arc<dyn AccountRepository>,
}

impl VerifyEmailUseCase {
    pub fn new(users: Arc<dyn UserRepository>, accounts: Arc<dyn AccountRepository>) -> Self {
        Self { users, accounts }
    }

    pub async fn execute(&self, user_id: Uuid, code: &str) -> Result<(), AccountError> {
        let code_hash = hash_code(user_id, CodePurpose::EmailVerification, code);
        if !self.accounts.consume_code(user_id, CodePurpose::EmailVerification, &code_hash).await? {
            return Err(AccountError::InvalidCode);
        }
        self.users
            .mark_email_verified(user_id)
            .await
            .map_err(|e| AccountError::Repository(e.to_string()))
    }
}
