use chrono::{DateTime, Utc};

/// The version of the terms and privacy policy the app shows today. When
/// the texts change, this changes, and accounts that accepted an older one
/// are asked again (`/me` reports `needs_terms`). Kept in step with the
/// pages under `features::legal`.
pub const TERMS_VERSION: &str = "2026-11-29";

/// What an authenticated request needs to know about the account behind
/// its token, read on every request by the auth middleware.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionStatus {
    pub deleted: bool,
    pub sessions_valid_after: Option<DateTime<Utc>>,
    pub email_verified: bool,
    pub terms_version: Option<String>,
}

impl SessionStatus {
    /// Whether a token issued at `issued_at` (Unix seconds) still opens
    /// this account. Compared at whole seconds, as the token records them,
    /// so the session issued right after a reset is not refused for being
    /// a fraction of a second "early".
    pub fn accepts_token_issued_at(&self, issued_at: i64) -> bool {
        if self.deleted {
            return false;
        }
        match self.sessions_valid_after {
            Some(cut_off) => issued_at >= cut_off.timestamp(),
            None => true,
        }
    }

    pub fn needs_terms(&self) -> bool {
        self.terms_version.as_deref() != Some(TERMS_VERSION)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(deleted: bool, cut_off: Option<i64>) -> SessionStatus {
        SessionStatus {
            deleted,
            sessions_valid_after: cut_off.map(|s| DateTime::from_timestamp(s, 500_000_000).unwrap()),
            email_verified: false,
            terms_version: None,
        }
    }

    #[test]
    fn a_token_from_before_the_cut_off_is_refused() {
        assert!(status(false, None).accepts_token_issued_at(0));
        assert!(!status(false, Some(1_000)).accepts_token_issued_at(999));
        assert!(status(false, Some(1_000)).accepts_token_issued_at(1_000), "same second, issued after the reset");
        assert!(!status(true, None).accepts_token_issued_at(i64::MAX), "a deleted account opens for nobody");
    }
}
