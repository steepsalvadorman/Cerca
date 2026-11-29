use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use crate::features::auth::interfaces::http::middleware::CurrentUser;
use crate::shared::AppError;
use crate::state::AppState;

use super::dto::{RegisterDeviceRequest, UnregisterDeviceRequest};

/// Called by the app after sign-in and whenever FCM rotates the token.
/// Idempotent: registering the same token again only refreshes it.
pub async fn register_device(
    State(state): State<AppState>,
    current_user: CurrentUser,
    Json(body): Json<RegisterDeviceRequest>,
) -> Result<StatusCode, AppError> {
    let (token, platform) = body.validated()?;
    state
        .device_token_repository
        .register(current_user.user_id, &token, platform)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Called by the app on sign-out, so the next person on the phone does
/// not get this account's notifications.
pub async fn unregister_device(
    State(state): State<AppState>,
    current_user: CurrentUser,
    Json(body): Json<UnregisterDeviceRequest>,
) -> Result<StatusCode, AppError> {
    let token = body.validated()?;
    state
        .device_token_repository
        .unregister(current_user.user_id, &token)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
