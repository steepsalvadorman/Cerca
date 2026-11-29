use async_trait::async_trait;
use uuid::Uuid;

use super::errors::NotificationError;
use super::push::DevicePlatform;

/// Most devices kept per account. A person has a phone or two; past this
/// the oldest registrations are dropped, so a client that re-registers
/// in a loop cannot make every event fan out to hundreds of sends.
pub const MAX_DEVICES_PER_USER: i64 = 5;

#[async_trait]
pub trait DeviceTokenRepository: Send + Sync {
    /// Registers `token` for `user_id`, or moves it there if another
    /// account had it (same phone, different person signed in). Keeps at
    /// most [`MAX_DEVICES_PER_USER`] per account, newest first.
    async fn register(&self, user_id: Uuid, token: &str, platform: DevicePlatform) -> Result<(), NotificationError>;

    /// Forgets `token`, but only if it belongs to `user_id`: signing out
    /// must not let one account unregister another's device.
    async fn unregister(&self, user_id: Uuid, token: &str) -> Result<(), NotificationError>;

    /// The tokens to notify `user_id` on, newest first.
    async fn tokens_for(&self, user_id: Uuid) -> Result<Vec<String>, NotificationError>;

    /// Drops a token FCM reported as no longer valid (app uninstalled,
    /// data cleared), whoever it belonged to.
    async fn remove(&self, token: &str) -> Result<(), NotificationError>;
}
