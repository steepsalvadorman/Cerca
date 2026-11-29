use axum::response::Html;
use axum::routing::get;
use axum::Router;

use crate::state::AppState;

/// Bumped together with `auth::domain::TERMS_VERSION` whenever the texts
/// change, so accounts that accepted an older version are asked again.
const TERMS: &str = include_str!("pages/terminos.html");
const PRIVACY: &str = include_str!("pages/privacidad.html");
const DELETE_ACCOUNT: &str = include_str!("pages/eliminar-cuenta.html");
const COMPLAINTS_BOOK: &str = include_str!("pages/libro-de-reclamaciones.html");

pub fn legal_routes() -> Router<AppState> {
    Router::new()
        .route("/legal/terminos", get(|| async { Html(TERMS) }))
        .route("/legal/privacidad", get(|| async { Html(PRIVACY) }))
        .route("/eliminar-cuenta", get(|| async { Html(DELETE_ACCOUNT) }))
        .route("/libro-de-reclamaciones", get(|| async { Html(COMPLAINTS_BOOK) }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::auth::domain::TERMS_VERSION;

    #[test]
    fn the_terms_and_privacy_pages_state_the_version_users_accept() {
        for page in [TERMS, PRIVACY] {
            assert!(page.contains(TERMS_VERSION), "the page must show version {TERMS_VERSION}");
        }
    }

    #[test]
    fn every_page_says_it_is_a_draft_until_reviewed() {
        // Remove this test together with the drafts, once a lawyer has
        // signed off the final texts and the placeholders are filled in.
        for page in [TERMS, PRIVACY, DELETE_ACCOUNT, COMPLAINTS_BOOK] {
            assert!(page.contains("[RAZÓN SOCIAL]") || page.contains("BORRADOR"));
        }
    }
}
