use std::time::{Duration, Instant};

use async_trait::async_trait;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::Mutex;

use crate::features::notifications::domain::{PushError, PushMessage, PushSender};

const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const FCM_SCOPE: &str = "https://www.googleapis.com/auth/firebase.messaging";
/// Google issues access tokens for an hour; ask for a new one a little
/// before, so a send never goes out with a token about to expire.
const TOKEN_LIFETIME: Duration = Duration::from_secs(3600);
const TOKEN_REFRESH_MARGIN: Duration = Duration::from_secs(300);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// The service account the server sends as, from the JSON key Firebase
/// hands out (Project settings → Service accounts → Generate new private
/// key). Only the fields this adapter needs are read.
#[derive(Clone, Deserialize)]
pub struct FcmConfig {
    pub project_id: String,
    pub client_email: String,
    pub private_key: String,
}

impl std::fmt::Debug for FcmConfig {
    // Never print the private key, not even in a panic message.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FcmConfig")
            .field("project_id", &self.project_id)
            .field("client_email", &self.client_email)
            .finish_non_exhaustive()
    }
}

impl FcmConfig {
    /// Parses the whole key file, as stored in `FCM_SERVICE_ACCOUNT_JSON`.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        serde_json::from_str(raw).map_err(|e| format!("FCM_SERVICE_ACCOUNT_JSON is not a service account key: {e}"))
    }
}

/// Sends through Firebase Cloud Messaging's HTTP v1 API.
///
/// Authenticates the way Google's own libraries do, without them: a JWT
/// signed with the service account's key is exchanged for an OAuth access
/// token, which is cached until shortly before it expires.
pub struct FcmPushSender {
    config: FcmConfig,
    key: EncodingKey,
    http: reqwest::Client,
    access_token: Mutex<Option<(String, Instant)>>,
}

#[derive(Serialize)]
struct AssertionClaims<'a> {
    iss: &'a str,
    scope: &'a str,
    aud: &'a str,
    iat: u64,
    exp: u64,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: Option<u64>,
}

impl FcmPushSender {
    /// Fails if the private key is not a usable RSA key, so a bad secret
    /// stops the server at startup instead of at the first notification.
    pub fn new(config: FcmConfig) -> Result<Self, String> {
        let key = EncodingKey::from_rsa_pem(config.private_key.as_bytes())
            .map_err(|e| format!("FCM service account private_key is not a valid RSA key: {e}"))?;
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self { config, key, http, access_token: Mutex::new(None) })
    }

    async fn access_token(&self) -> Result<String, PushError> {
        let mut cached = self.access_token.lock().await;
        if let Some((token, expires_at)) = cached.as_ref()
            && Instant::now() + TOKEN_REFRESH_MARGIN < *expires_at
        {
            return Ok(token.clone());
        }

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| PushError::Unavailable(e.to_string()))?
            .as_secs();
        let assertion = jsonwebtoken::encode(
            &Header::new(Algorithm::RS256),
            &AssertionClaims {
                iss: &self.config.client_email,
                scope: FCM_SCOPE,
                aud: TOKEN_URL,
                iat: now,
                exp: now + TOKEN_LIFETIME.as_secs(),
            },
            &self.key,
        )
        .map_err(|e| PushError::Unavailable(format!("could not sign the OAuth assertion: {e}")))?;

        let response = self
            .http
            .post(TOKEN_URL)
            .form(&[("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"), ("assertion", &assertion)])
            .send()
            .await
            .map_err(|e| PushError::Unavailable(format!("OAuth token request failed: {e}")))?;
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(PushError::Unavailable(format!("OAuth token request answered {status}: {body}")));
        }
        let token: TokenResponse = response
            .json()
            .await
            .map_err(|e| PushError::Unavailable(format!("unexpected OAuth token response: {e}")))?;

        let lifetime = token.expires_in.map(Duration::from_secs).unwrap_or(TOKEN_LIFETIME);
        *cached = Some((token.access_token.clone(), Instant::now() + lifetime));
        Ok(token.access_token)
    }
}

#[async_trait]
impl PushSender for FcmPushSender {
    fn is_configured(&self) -> bool {
        true
    }

    async fn send(&self, token: &str, message: &PushMessage) -> Result<(), PushError> {
        let access_token = self.access_token().await?;
        let url = format!(
            "https://fcm.googleapis.com/v1/projects/{}/messages:send",
            self.config.project_id
        );
        let body = json!({
            "message": {
                "token": token,
                "notification": { "title": message.title, "body": message.body },
                "data": message.data,
                // High priority so a direct request or a won auction
                // wakes the phone instead of waiting for the next
                // maintenance window.
                "android": { "priority": "HIGH" },
            }
        });

        let response = self
            .http
            .post(url)
            .bearer_auth(access_token)
            .json(&body)
            .send()
            .await
            .map_err(|e| PushError::Unavailable(format!("FCM request failed: {e}")))?;

        let status = response.status();
        if status.is_success() {
            return Ok(());
        }
        let body = response.text().await.unwrap_or_default();
        Err(classify_failure(status.as_u16(), &body))
    }
}

/// FCM answers `404 UNREGISTERED` for an app that was uninstalled, and
/// `400 INVALID_ARGUMENT` naming the registration token for one that was
/// never valid. Both mean "forget this token"; everything else is a
/// problem on our side or theirs and the token may still be good.
fn classify_failure(status: u16, body: &str) -> PushError {
    let unregistered = body.contains("UNREGISTERED");
    let bad_token = status == 400 && body.contains("registration token");
    if status == 404 || unregistered || bad_token {
        PushError::InvalidToken
    } else {
        PushError::Unavailable(format!("FCM answered {status}: {body}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_uninstalled_app_is_an_invalid_token() {
        let body = r#"{"error":{"code":404,"status":"NOT_FOUND","details":[{"errorCode":"UNREGISTERED"}]}}"#;
        assert_eq!(classify_failure(404, body), PushError::InvalidToken);
    }

    #[test]
    fn a_malformed_token_is_an_invalid_token() {
        let body = r#"{"error":{"code":400,"message":"The registration token is not a valid FCM registration token","status":"INVALID_ARGUMENT"}}"#;
        assert_eq!(classify_failure(400, body), PushError::InvalidToken);
    }

    #[test]
    fn a_quota_or_credentials_problem_keeps_the_token() {
        assert!(matches!(classify_failure(429, "QUOTA_EXCEEDED"), PushError::Unavailable(_)));
        assert!(matches!(classify_failure(401, "UNAUTHENTICATED"), PushError::Unavailable(_)));
        assert!(matches!(classify_failure(400, "invalid data payload"), PushError::Unavailable(_)));
    }

    #[test]
    fn a_bad_key_is_refused_up_front_and_never_printed() {
        let config = FcmConfig {
            project_id: "cerca".to_string(),
            client_email: "push@cerca.iam.gserviceaccount.com".to_string(),
            private_key: "-----BEGIN PRIVATE KEY-----\nnot a key\n-----END PRIVATE KEY-----\n".to_string(),
        };
        assert!(!format!("{config:?}").contains("not a key"));
        assert!(FcmPushSender::new(config).is_err());
    }

    #[test]
    fn reads_a_firebase_key_file() {
        let raw = r#"{"type":"service_account","project_id":"cerca-app","private_key_id":"x",
            "private_key":"-----BEGIN PRIVATE KEY-----\nabc\n-----END PRIVATE KEY-----\n",
            "client_email":"firebase-adminsdk@cerca-app.iam.gserviceaccount.com","client_id":"1"}"#;
        let config = FcmConfig::from_json(raw).unwrap();
        assert_eq!(config.project_id, "cerca-app");
        assert!(FcmConfig::from_json("{}").is_err());
    }
}
