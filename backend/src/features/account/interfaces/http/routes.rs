use std::sync::Arc;

use axum::routing::post;
use axum::Router;

use crate::features::auth::interfaces::http::routes::AUTH_ATTEMPTS_PER_MINUTE;
use crate::shared::rate_limit::{self, RateLimiter};
use crate::state::AppState;

use super::handlers::{forgot_password, request_email_verification, reset_password, verify_email};

pub fn account_routes() -> Router<AppState> {
    // The same tight budget as login: each of these either sends an email
    // or checks a code, and both are what an attacker would hammer.
    let limiter = Arc::new(RateLimiter::new(AUTH_ATTEMPTS_PER_MINUTE));

    Router::new()
        .route("/auth/password/forgot", post(forgot_password))
        .route("/auth/password/reset", post(reset_password))
        .route("/me/email/verification", post(request_email_verification))
        .route("/me/email/verify", post(verify_email))
        .layer(axum::middleware::from_fn_with_state(limiter, rate_limit::enforce))
}
