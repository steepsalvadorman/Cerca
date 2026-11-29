use thiserror::Error;

#[derive(Debug, Error, Clone)]
pub enum NotificationError {
    #[error("database error: {0}")]
    Repository(String),
}
