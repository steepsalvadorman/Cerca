use serde::Deserialize;

use crate::features::account::application::MIN_PASSWORD_CHARS;
use crate::features::auth::interfaces::http::dto::{MAX_EMAIL_CHARS, MAX_PASSWORD_CHARS};
use crate::shared::AppError;

#[derive(Deserialize)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

impl ForgotPasswordRequest {
    /// Only a length cap: telling a caller that an address is malformed is
    /// fine, telling them whether it has an account is not.
    pub fn validate(&self) -> Result<(), AppError> {
        if self.email.chars().count() > MAX_EMAIL_CHARS {
            return Err(AppError::Validation("email no es válido".to_string()));
        }
        Ok(())
    }
}

#[derive(Deserialize)]
pub struct ResetPasswordRequest {
    pub email: String,
    pub code: String,
    pub new_password: String,
}

impl ResetPasswordRequest {
    pub fn validate(&self) -> Result<(), AppError> {
        let length = self.new_password.chars().count();
        if length < MIN_PASSWORD_CHARS {
            return Err(AppError::Validation(format!(
                "la contraseña debe tener al menos {MIN_PASSWORD_CHARS} caracteres"
            )));
        }
        if length > MAX_PASSWORD_CHARS {
            return Err(AppError::Validation(format!(
                "la contraseña no puede superar los {MAX_PASSWORD_CHARS} caracteres"
            )));
        }
        if self.email.chars().count() > MAX_EMAIL_CHARS || self.code.chars().count() > 12 {
            return Err(AppError::Validation("el código no es válido".to_string()));
        }
        Ok(())
    }
}

#[derive(Deserialize)]
pub struct VerifyEmailRequest {
    pub code: String,
}

#[derive(Deserialize)]
pub struct DeleteAccountRequest {
    /// Must be `ELIMINAR` (see `DELETE_CONFIRMATION`).
    #[serde(default)]
    pub confirmation: String,
}
