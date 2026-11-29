use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::features::account::domain::{
    AccountError, AccountRepository, CodePurpose, DeletedAccount, MAX_CODE_ATTEMPTS,
};

pub struct PostgresAccountRepository {
    pool: PgPool,
}

impl PostgresAccountRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn repo_err(e: sqlx::Error) -> AccountError {
    AccountError::Repository(e.to_string())
}

#[async_trait]
impl AccountRepository for PostgresAccountRepository {
    async fn last_code_at(&self, user_id: Uuid, purpose: CodePurpose) -> Result<Option<DateTime<Utc>>, AccountError> {
        let row: Option<(DateTime<Utc>,)> = sqlx::query_as(
            "SELECT created_at FROM account_codes WHERE user_id = $1 AND purpose = $2 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(user_id)
        .bind(purpose.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(repo_err)?;
        Ok(row.map(|(at,)| at))
    }

    async fn issue_code(
        &self,
        user_id: Uuid,
        purpose: CodePurpose,
        code_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<(), AccountError> {
        let mut tx = self.pool.begin().await.map_err(repo_err)?;
        sqlx::query(
            "UPDATE account_codes SET expires_at = LEAST(expires_at, now()) \
             WHERE user_id = $1 AND purpose = $2 AND used_at IS NULL",
        )
        .bind(user_id)
        .bind(purpose.as_str())
        .execute(&mut *tx)
        .await
        .map_err(repo_err)?;
        sqlx::query("INSERT INTO account_codes (user_id, purpose, code_hash, expires_at) VALUES ($1, $2, $3, $4)")
            .bind(user_id)
            .bind(purpose.as_str())
            .bind(code_hash)
            .bind(expires_at)
            .execute(&mut *tx)
            .await
            .map_err(repo_err)?;
        tx.commit().await.map_err(repo_err)
    }

    async fn consume_code(&self, user_id: Uuid, purpose: CodePurpose, code_hash: &str) -> Result<bool, AccountError> {
        let mut tx = self.pool.begin().await.map_err(repo_err)?;
        // The row lock makes two concurrent guesses take turns, so the
        // attempt counter cannot be raced past its limit.
        let live: Option<(i64, String, i32)> = sqlx::query_as(
            "SELECT id, code_hash, attempts FROM account_codes \
             WHERE user_id = $1 AND purpose = $2 AND used_at IS NULL AND expires_at > now() \
             ORDER BY created_at DESC LIMIT 1 FOR UPDATE",
        )
        .bind(user_id)
        .bind(purpose.as_str())
        .fetch_optional(&mut *tx)
        .await
        .map_err(repo_err)?;

        let Some((id, stored_hash, attempts)) = live else {
            return Ok(false);
        };
        if attempts >= MAX_CODE_ATTEMPTS {
            return Ok(false);
        }
        let matches = stored_hash == code_hash;
        let query = if matches {
            "UPDATE account_codes SET used_at = now() WHERE id = $1"
        } else {
            "UPDATE account_codes SET attempts = attempts + 1 WHERE id = $1"
        };
        sqlx::query(query).bind(id).execute(&mut *tx).await.map_err(repo_err)?;
        tx.commit().await.map_err(repo_err)?;
        Ok(matches)
    }

    async fn reset_password(&self, user_id: Uuid, password_hash: &str) -> Result<(), AccountError> {
        sqlx::query(
            "UPDATE users SET password_hash = $2, sessions_valid_after = now(), \
             email_verified_at = COALESCE(email_verified_at, now()) \
             WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(user_id)
        .bind(password_hash)
        .execute(&self.pool)
        .await
        .map_err(repo_err)?;
        Ok(())
    }

    async fn active_job_count(&self, user_id: Uuid) -> Result<i64, AccountError> {
        let (count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM job_requests jr \
             LEFT JOIN technician_profiles tp ON tp.id = jr.technician_profile_id \
             WHERE jr.status = 'active' AND (jr.client_id = $1 OR tp.user_id = $1)",
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(repo_err)?;
        Ok(count)
    }

    async fn delete_account(&self, user_id: Uuid) -> Result<DeletedAccount, AccountError> {
        let mut tx = self.pool.begin().await.map_err(repo_err)?;

        // Held for the whole transaction: no new job, offer or session can
        // slip in for this account while it is being erased.
        let found: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE id = $1 AND deleted_at IS NULL FOR UPDATE")
            .bind(user_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(repo_err)?;
        if found.is_none() {
            return Ok(DeletedAccount::default());
        }

        // Checked again under the lock: the use case's check could be stale.
        let (active,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM job_requests jr \
             LEFT JOIN technician_profiles tp ON tp.id = jr.technician_profile_id \
             WHERE jr.status = 'active' AND (jr.client_id = $1 OR tp.user_id = $1)",
        )
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(repo_err)?;
        if active > 0 {
            return Err(AccountError::ActiveJobs);
        }

        let statements: [&'static str; 14] = [
            // Work not yet started ends: their own requests, and direct
            // requests that named them.
            "UPDATE job_requests SET status = 'cancelled', cancelled_at = now(), cancelled_by = NULL, \
             cancellation_reason = 'El cliente eliminó su cuenta', version = version + 1 \
             WHERE client_id = $1 AND status = 'pending'",
            "UPDATE job_requests SET status = 'cancelled', cancelled_at = now(), cancelled_by = NULL, \
             cancellation_reason = 'El técnico eliminó su cuenta', version = version + 1 \
             WHERE status = 'pending' AND technician_profile_id IN (SELECT id FROM technician_profiles WHERE user_id = $1)",
            "DELETE FROM job_offers jo USING job_requests jr \
             WHERE jo.job_request_id = jr.id AND jr.status = 'pending' \
               AND jo.technician_profile_id IN (SELECT id FROM technician_profiles WHERE user_id = $1)",
            // Where they live, and what they said, on jobs that stay as the
            // other person's history.
            "UPDATE job_requests SET address = NULL WHERE client_id = $1",
            "UPDATE chat_messages SET text = 'Mensaje eliminado' WHERE sender_id = $1",
            "DELETE FROM tracking_locations WHERE job_request_id IN ( \
                SELECT jr.id FROM job_requests jr JOIN technician_profiles tp ON tp.id = jr.technician_profile_id \
                WHERE tp.user_id = $1)",
            // Everything that only describes them.
            "DELETE FROM client_addresses WHERE client_id = $1",
            "DELETE FROM client_payment_methods WHERE client_id = $1",
            "DELETE FROM client_profiles WHERE user_id = $1",
            "DELETE FROM auth_identities WHERE user_id = $1",
            "DELETE FROM device_tokens WHERE user_id = $1",
            "DELETE FROM account_codes WHERE user_id = $1",
            // The profile row stays (reviews and past jobs point at it) but
            // leaves every listing and keeps nothing personal.
            "UPDATE technician_profiles SET phone = NULL, is_verified = FALSE, districts = '{}', \
             categories = '{}', available_days = '{}', oficio = '', price_label = '' WHERE user_id = $1",
            // The person: gone, with their sessions. The email is freed for
            // a new sign-up, and the row keeps the ledger and jobs whole.
            "UPDATE users SET email = 'eliminada-' || id || '@cerca.invalid', name = 'Cuenta eliminada', \
             password_hash = NULL, email_verified_at = NULL, deleted_at = now(), sessions_valid_after = now() \
             WHERE id = $1",
        ];
        for statement in statements {
            sqlx::query(statement).bind(user_id).execute(&mut *tx).await.map_err(repo_err)?;
        }

        // Identity papers: the rows go now, the files right after commit.
        let keys: Vec<(Option<String>,)> = sqlx::query_as(
            "DELETE FROM technician_documents WHERE technician_profile_id IN \
             (SELECT id FROM technician_profiles WHERE user_id = $1) \
             RETURNING storage_key",
        )
        .bind(user_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(repo_err)?;

        tx.commit().await.map_err(repo_err)?;
        Ok(DeletedAccount { document_keys: keys.into_iter().filter_map(|(key,)| key).collect() })
    }
}
