use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use thiserror::Error;
use uuid::Uuid;

/// How long a code sent by email stays good.
pub const CODE_TTL_MINUTES: i64 = 15;
/// Wrong guesses allowed on one code before it stops working. Six digits
/// are a million possibilities; five guesses make guessing pointless.
pub const MAX_CODE_ATTEMPTS: i32 = 5;
/// Minimum wait between two codes for the same account and purpose, so the
/// endpoint cannot be used to flood someone's inbox.
pub const CODE_COOLDOWN_SECONDS: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodePurpose {
    PasswordReset,
    EmailVerification,
}

impl CodePurpose {
    pub fn as_str(&self) -> &'static str {
        match self {
            CodePurpose::PasswordReset => "password_reset",
            CodePurpose::EmailVerification => "email_verification",
        }
    }
}

/// Only this is stored, never the code. Bound to the account and purpose,
/// so a code for one cannot be replayed against the other.
pub fn hash_code(user_id: Uuid, purpose: CodePurpose, code: &str) -> String {
    let digest = Sha256::digest(format!("{}:{}:{}", purpose.as_str(), user_id, code.trim()));
    hex::encode(digest)
}

/// Six random digits, zero-padded.
pub fn generate_code() -> String {
    use rand_core::{OsRng, RngCore};
    format!("{:06}", OsRng.next_u32() % 1_000_000)
}

#[derive(Debug, Error, Clone)]
pub enum AccountError {
    /// Wrong, expired, used, or out of attempts: one answer for all, so a
    /// caller learns nothing about which.
    #[error("el código no es válido o ya venció; pide uno nuevo")]
    InvalidCode,
    /// The account still has work under way. Deleting it would leave a
    /// client without their technician, or a technician without the job
    /// they paid a credit for.
    #[error("tienes trabajos en curso: termínalos o cancélalos antes de eliminar tu cuenta")]
    ActiveJobs,
    #[error("escribe ELIMINAR para confirmar")]
    ConfirmationRequired,
    #[error("el envío de correos no está disponible en este momento")]
    EmailUnavailable,
    #[error("database error: {0}")]
    Repository(String),
}

/// What deleting an account left to clean up outside the database.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DeletedAccount {
    /// Verification documents (identity papers) to remove from the bucket.
    pub document_keys: Vec<String>,
}

#[async_trait]
pub trait AccountRepository: Send + Sync {
    /// When the last code of this purpose was issued, for the cooldown.
    async fn last_code_at(&self, user_id: Uuid, purpose: CodePurpose) -> Result<Option<DateTime<Utc>>, AccountError>;

    /// Stores a new code and retires any earlier unused one of the same
    /// purpose: only the latest email works.
    async fn issue_code(
        &self,
        user_id: Uuid,
        purpose: CodePurpose,
        code_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<(), AccountError>;

    /// Checks `code_hash` against the live code and spends it on a match.
    /// A miss counts as an attempt; past [`MAX_CODE_ATTEMPTS`] the code is
    /// dead. Atomic, so two guesses cannot race past the limit.
    async fn consume_code(&self, user_id: Uuid, purpose: CodePurpose, code_hash: &str) -> Result<bool, AccountError>;

    /// Sets a new password hash, proves the email (the person read the
    /// code there) and ends every session issued before now.
    async fn reset_password(&self, user_id: Uuid, password_hash: &str) -> Result<(), AccountError>;

    /// Jobs under way where this person is the client or the technician.
    async fn active_job_count(&self, user_id: Uuid) -> Result<i64, AccountError>;

    /// Erases the person's data and ends their sessions, in one
    /// transaction. See `DeleteAccountUseCase` for what goes and what stays.
    async fn delete_account(&self, user_id: Uuid) -> Result<DeletedAccount, AccountError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_six_digits() {
        for _ in 0..200 {
            let code = generate_code();
            assert_eq!(code.len(), 6);
            assert!(code.chars().all(|c| c.is_ascii_digit()));
        }
    }

    #[test]
    fn a_code_hash_is_bound_to_its_account_and_purpose() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let base = hash_code(a, CodePurpose::PasswordReset, "123456");
        assert_eq!(base, hash_code(a, CodePurpose::PasswordReset, " 123456 "));
        assert_ne!(base, hash_code(b, CodePurpose::PasswordReset, "123456"));
        assert_ne!(base, hash_code(a, CodePurpose::EmailVerification, "123456"));
    }
}
