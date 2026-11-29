use serde::Deserialize;

use crate::features::notifications::domain::DevicePlatform;
use crate::shared::{validation, AppError};

/// FCM registration tokens are around 160 characters today; the bound is
/// loose on purpose, it only keeps a megabyte out of the table.
pub const MAX_TOKEN_CHARS: usize = 4096;

#[derive(Deserialize)]
pub struct RegisterDeviceRequest {
    pub token: String,
    pub platform: String,
}

impl RegisterDeviceRequest {
    pub fn validated(&self) -> Result<(String, DevicePlatform), AppError> {
        let token = validated_token(&self.token)?;
        let platform = DevicePlatform::parse(self.platform.trim())
            .ok_or_else(|| AppError::Validation("platform debe ser uno de: android, ios".to_string()))?;
        Ok((token, platform))
    }
}

#[derive(Deserialize)]
pub struct UnregisterDeviceRequest {
    pub token: String,
}

impl UnregisterDeviceRequest {
    pub fn validated(&self) -> Result<String, AppError> {
        validated_token(&self.token)
    }
}

fn validated_token(raw: &str) -> Result<String, AppError> {
    let token = validation::required_text("token", raw, MAX_TOKEN_CHARS)?;
    if token.chars().any(char::is_whitespace) {
        return Err(AppError::Validation("token no es válido".to_string()));
    }
    Ok(token)
}
