use std::sync::Mutex;

use async_trait::async_trait;

use crate::features::notifications::domain::{PushError, PushMessage, PushSender};

/// Used when `FCM_SERVICE_ACCOUNT_JSON` is not set: nothing is sent and
/// nothing fails. The server logs one warning at startup instead.
pub struct UnconfiguredPushSender;

#[async_trait]
impl PushSender for UnconfiguredPushSender {
    fn is_configured(&self) -> bool {
        false
    }

    async fn send(&self, _token: &str, _message: &PushMessage) -> Result<(), PushError> {
        Ok(())
    }
}

/// Keeps every message instead of sending it. For tests: they assert on
/// who would have been notified and with what. Tokens listed in
/// `invalid_tokens` answer like an uninstalled app would.
#[derive(Default)]
pub struct RecordingPushSender {
    sent: Mutex<Vec<(String, PushMessage)>>,
    invalid_tokens: Vec<String>,
}

impl RecordingPushSender {
    pub fn with_invalid_tokens(tokens: &[&str]) -> Self {
        Self {
            sent: Mutex::new(Vec::new()),
            invalid_tokens: tokens.iter().map(|t| t.to_string()).collect(),
        }
    }

    /// Every `(token, message)` accepted so far, in order.
    pub fn sent(&self) -> Vec<(String, PushMessage)> {
        self.sent.lock().unwrap().clone()
    }
}

#[async_trait]
impl PushSender for RecordingPushSender {
    fn is_configured(&self) -> bool {
        true
    }

    async fn send(&self, token: &str, message: &PushMessage) -> Result<(), PushError> {
        if self.invalid_tokens.iter().any(|t| t == token) {
            return Err(PushError::InvalidToken);
        }
        self.sent.lock().unwrap().push((token.to_string(), message.clone()));
        Ok(())
    }
}
