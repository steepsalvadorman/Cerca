use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::features::notifications::domain::repository::MAX_DEVICES_PER_USER;
use crate::features::notifications::domain::{DevicePlatform, DeviceTokenRepository, NotificationError};

pub struct PostgresDeviceTokenRepository {
    pool: PgPool,
}

impl PostgresDeviceTokenRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn repo_error(e: sqlx::Error) -> NotificationError {
    NotificationError::Repository(e.to_string())
}

#[async_trait]
impl DeviceTokenRepository for PostgresDeviceTokenRepository {
    async fn register(&self, user_id: Uuid, token: &str, platform: DevicePlatform) -> Result<(), NotificationError> {
        let mut tx = self.pool.begin().await.map_err(repo_error)?;

        // `ON CONFLICT (token)` moves a token to whoever registers it last:
        // a token is an app installation, and the account signed in on it
        // now is the one that should hear about things.
        sqlx::query(
            "INSERT INTO device_tokens (user_id, token, platform) VALUES ($1, $2, $3) \
             ON CONFLICT (token) DO UPDATE SET user_id = EXCLUDED.user_id, \
                platform = EXCLUDED.platform, updated_at = now()",
        )
        .bind(user_id)
        .bind(token)
        .bind(platform.as_str())
        .execute(&mut *tx)
        .await
        .map_err(repo_error)?;

        sqlx::query(
            "DELETE FROM device_tokens WHERE user_id = $1 AND id NOT IN ( \
                SELECT id FROM device_tokens WHERE user_id = $1 ORDER BY updated_at DESC, id DESC LIMIT $2)",
        )
        .bind(user_id)
        .bind(MAX_DEVICES_PER_USER)
        .execute(&mut *tx)
        .await
        .map_err(repo_error)?;

        tx.commit().await.map_err(repo_error)
    }

    async fn unregister(&self, user_id: Uuid, token: &str) -> Result<(), NotificationError> {
        sqlx::query("DELETE FROM device_tokens WHERE user_id = $1 AND token = $2")
            .bind(user_id)
            .bind(token)
            .execute(&self.pool)
            .await
            .map_err(repo_error)?;
        Ok(())
    }

    async fn tokens_for(&self, user_id: Uuid) -> Result<Vec<String>, NotificationError> {
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT token FROM device_tokens WHERE user_id = $1 ORDER BY updated_at DESC, id DESC LIMIT $2",
        )
        .bind(user_id)
        .bind(MAX_DEVICES_PER_USER)
        .fetch_all(&self.pool)
        .await
        .map_err(repo_error)?;
        Ok(rows.into_iter().map(|(token,)| token).collect())
    }

    async fn remove(&self, token: &str) -> Result<(), NotificationError> {
        sqlx::query("DELETE FROM device_tokens WHERE token = $1")
            .bind(token)
            .execute(&self.pool)
            .await
            .map_err(repo_error)?;
        Ok(())
    }
}
