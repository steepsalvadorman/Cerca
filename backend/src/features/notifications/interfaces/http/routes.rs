use axum::routing::post;
use axum::Router;

use crate::state::AppState;

use super::handlers::{register_device, unregister_device};

pub fn notification_routes() -> Router<AppState> {
    // A body on DELETE rather than the token in the path: FCM tokens
    // contain `:` and are long, and a path is what access logs record.
    Router::new().route("/me/devices", post(register_device).delete(unregister_device))
}
