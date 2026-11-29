//! Push notifications (docs/qa/vacios-mvp.md, MVP-01).
//!
//! Devices register an FCM token; the job and chat handlers report what
//! happened through [`application::Notifier`], which works out who should
//! hear about it and sends in the background. Without FCM credentials the
//! sender is [`infrastructure::UnconfiguredPushSender`] and every event is
//! a no-op, so the rest of the API works the same.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;
