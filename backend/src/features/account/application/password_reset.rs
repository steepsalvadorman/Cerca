use std::sync::Arc;

use chrono::{Duration, Utc};

use crate::features::account::domain::{
    generate_code, hash_code, AccountError, AccountRepository, CodePurpose, CODE_COOLDOWN_SECONDS, CODE_TTL_MINUTES,
};
use crate::features::auth::application::ports::hash_password;
use crate::features::auth::application::PasswordHasher;
use crate::features::auth::domain::{Email, UserRepository};
use crate::shared::email::{Email as OutgoingEmail, EmailSender};

/// Same floor as sign-up (`RegisterUserUseCase`).
pub const MIN_PASSWORD_CHARS: usize = 8;

/// "¿Olvidaste tu contraseña?" (MVP-06): emails a six-digit code to the
/// account's address.
///
/// Always answers the same, whether the address has an account or not,
/// so the endpoint cannot be used to find out who is registered. Before
/// this, a person who forgot their password lost the account, and support
/// had no way to help.
pub struct RequestPasswordResetUseCase {
    users: Arc<dyn UserRepository>,
    accounts: Arc<dyn AccountRepository>,
    email: Arc<dyn EmailSender>,
}

impl RequestPasswordResetUseCase {
    pub fn new(users: Arc<dyn UserRepository>, accounts: Arc<dyn AccountRepository>, email: Arc<dyn EmailSender>) -> Self {
        Self { users, accounts, email }
    }

    pub async fn execute(&self, raw_email: &str) -> Result<(), AccountError> {
        // Decided before looking anyone up, so it says nothing about them.
        if !self.email.is_available() {
            return Err(AccountError::EmailUnavailable);
        }
        let Ok(address) = Email::parse(raw_email) else {
            return Ok(());
        };
        let Some(user) = self
            .users
            .find_by_email(&address)
            .await
            .map_err(|e| AccountError::Repository(e.to_string()))?
        else {
            return Ok(());
        };

        let now = Utc::now();
        if let Some(last) = self.accounts.last_code_at(user.id, CodePurpose::PasswordReset).await?
            && now - last < Duration::seconds(CODE_COOLDOWN_SECONDS)
        {
            // The previous email is still on its way; do not send another.
            return Ok(());
        }

        let code = generate_code();
        self.accounts
            .issue_code(
                user.id,
                CodePurpose::PasswordReset,
                &hash_code(user.id, CodePurpose::PasswordReset, &code),
                now + Duration::minutes(CODE_TTL_MINUTES),
            )
            .await?;

        let sent = self
            .email
            .send(&OutgoingEmail {
                to: address.as_str().to_string(),
                subject: format!("{code} es tu código para cambiar la contraseña de Cerca"),
                body: format!(
                    "Hola, {name}:\n\n\
                     Tu código para crear una nueva contraseña es:\n\n    {code}\n\n\
                     Vence en {CODE_TTL_MINUTES} minutos. Si no lo pediste tú, ignora este correo: \
                     tu contraseña sigue siendo la misma.\n\n— Cerca",
                    name = user.name,
                ),
            })
            .await;
        if let Err(error) = sent {
            // Logged, not returned: an error only for real accounts would
            // give away which addresses have one.
            tracing::error!(%error, "could not send a password reset code");
        }
        Ok(())
    }
}

/// Sets a new password with the emailed code. Ends every session issued
/// before, so whoever had the old password is signed out too.
pub struct ResetPasswordUseCase {
    users: Arc<dyn UserRepository>,
    accounts: Arc<dyn AccountRepository>,
    hasher: Arc<dyn PasswordHasher>,
}

impl ResetPasswordUseCase {
    pub fn new(users: Arc<dyn UserRepository>, accounts: Arc<dyn AccountRepository>, hasher: Arc<dyn PasswordHasher>) -> Self {
        Self { users, accounts, hasher }
    }

    /// `new_password` is already bounded by the HTTP layer.
    pub async fn execute(&self, raw_email: &str, code: &str, new_password: String) -> Result<(), AccountError> {
        // Unknown address, wrong code, expired code: one answer for all.
        let user = match Email::parse(raw_email) {
            Ok(address) => self
                .users
                .find_by_email(&address)
                .await
                .map_err(|e| AccountError::Repository(e.to_string()))?,
            Err(_) => None,
        }
        .ok_or(AccountError::InvalidCode)?;

        let code_hash = hash_code(user.id, CodePurpose::PasswordReset, code);
        if !self.accounts.consume_code(user.id, CodePurpose::PasswordReset, &code_hash).await? {
            return Err(AccountError::InvalidCode);
        }

        let hash = hash_password(self.hasher.clone(), new_password)
            .await
            .map_err(|_| AccountError::Repository("could not hash the new password".to_string()))?;
        self.accounts.reset_password(user.id, &hash).await
    }
}
