use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use crate::features::account::application::{
    DeleteAccountUseCase, RequestEmailVerificationUseCase, RequestPasswordResetUseCase, ResetPasswordUseCase,
    VerifyEmailUseCase,
};
use crate::features::auth::interfaces::http::middleware::CurrentUser;
use crate::shared::AppError;
use crate::state::AppState;

use super::dto::{DeleteAccountRequest, ForgotPasswordRequest, ResetPasswordRequest, VerifyEmailRequest};

/// Always 202, account or not (see `RequestPasswordResetUseCase`).
pub async fn forgot_password(
    State(state): State<AppState>,
    Json(body): Json<ForgotPasswordRequest>,
) -> Result<StatusCode, AppError> {
    body.validate()?;
    RequestPasswordResetUseCase::new(
        state.user_repository.clone(),
        state.account_repository.clone(),
        state.email_sender.clone(),
    )
    .execute(&body.email)
    .await?;
    Ok(StatusCode::ACCEPTED)
}

pub async fn reset_password(
    State(state): State<AppState>,
    Json(body): Json<ResetPasswordRequest>,
) -> Result<StatusCode, AppError> {
    body.validate()?;
    ResetPasswordUseCase::new(
        state.user_repository.clone(),
        state.account_repository.clone(),
        state.password_hasher.clone(),
    )
    .execute(&body.email, &body.code, body.new_password)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn request_email_verification(
    State(state): State<AppState>,
    current_user: CurrentUser,
) -> Result<StatusCode, AppError> {
    RequestEmailVerificationUseCase::new(
        state.user_repository.clone(),
        state.account_repository.clone(),
        state.email_sender.clone(),
    )
    .execute(current_user.user_id)
    .await?;
    Ok(StatusCode::ACCEPTED)
}

pub async fn verify_email(
    State(state): State<AppState>,
    current_user: CurrentUser,
    Json(body): Json<VerifyEmailRequest>,
) -> Result<StatusCode, AppError> {
    VerifyEmailUseCase::new(state.user_repository.clone(), state.account_repository.clone())
        .execute(current_user.user_id, &body.code)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /me`. Mounted by `auth_routes`, next to `GET /me`.
pub async fn delete_account(
    State(state): State<AppState>,
    current_user: CurrentUser,
    Json(body): Json<DeleteAccountRequest>,
) -> Result<StatusCode, AppError> {
    DeleteAccountUseCase::new(state.account_repository.clone(), state.object_storage.clone())
        .execute(current_user.user_id, &body.confirmation)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
