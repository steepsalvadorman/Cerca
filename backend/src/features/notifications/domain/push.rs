use std::collections::BTreeMap;

use async_trait::async_trait;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DevicePlatform {
    Android,
    Ios,
}

impl DevicePlatform {
    pub fn as_str(&self) -> &'static str {
        match self {
            DevicePlatform::Android => "android",
            DevicePlatform::Ios => "ios",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "android" => Some(DevicePlatform::Android),
            "ios" => Some(DevicePlatform::Ios),
            _ => None,
        }
    }
}

/// What happened, from the point of view of the request that did it.
/// [`crate::features::notifications::application::Notifier`] turns each
/// one into a message for whoever is on the other side.
///
/// These are the six events MVP-01 lists. Each carries the job id; the
/// notifier reads the job itself, so a handler cannot get the recipient
/// wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushEvent {
    /// A client sent a direct request → the named technician.
    DirectRequestReceived { job_id: Uuid },
    /// The technician answered a direct request → the client.
    DirectRequestAnswered { job_id: Uuid, accepted: bool },
    /// A technician bid on an open auction → the client.
    OfferReceived { job_id: Uuid },
    /// The client picked an offer → the technician who won it.
    OfferChosen { job_id: Uuid },
    /// A chat message → the other participant.
    NewMessage { job_id: Uuid, sender_id: Uuid, preview: String },
    /// The client cancelled → the technician who was on it, if any.
    JobCancelled { job_id: Uuid },
}

impl PushEvent {
    pub fn job_id(&self) -> Uuid {
        match self {
            PushEvent::DirectRequestReceived { job_id }
            | PushEvent::DirectRequestAnswered { job_id, .. }
            | PushEvent::OfferReceived { job_id }
            | PushEvent::OfferChosen { job_id }
            | PushEvent::NewMessage { job_id, .. }
            | PushEvent::JobCancelled { job_id } => *job_id,
        }
    }

    /// The `type` the app reads to decide which screen a tap opens.
    pub fn kind(&self) -> &'static str {
        match self {
            PushEvent::DirectRequestReceived { .. } => "direct_request",
            PushEvent::DirectRequestAnswered { accepted: true, .. } => "direct_accepted",
            PushEvent::DirectRequestAnswered { accepted: false, .. } => "direct_declined",
            PushEvent::OfferReceived { .. } => "offer_received",
            PushEvent::OfferChosen { .. } => "offer_chosen",
            PushEvent::NewMessage { .. } => "new_message",
            PushEvent::JobCancelled { .. } => "job_cancelled",
        }
    }
}

/// One notification as the device shows it, plus the data the app needs
/// to open the right screen when it is tapped. FCM requires `data` values
/// to be strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushMessage {
    pub title: String,
    pub body: String,
    pub data: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushError {
    /// The provider says this token will never work again: forget it.
    InvalidToken,
    /// Anything else (network, quota, credentials). Logged and dropped:
    /// a lost notification is not worth failing or retrying a request for.
    Unavailable(String),
}

#[async_trait]
pub trait PushSender: Send + Sync {
    /// False for the placeholder used when FCM is not configured, so the
    /// notifier can skip the database work for messages nobody will send.
    fn is_configured(&self) -> bool;

    async fn send(&self, token: &str, message: &PushMessage) -> Result<(), PushError>;
}
