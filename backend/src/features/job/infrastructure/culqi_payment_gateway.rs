//! Culqi adapter (API v2, https://apidocs.culqi.com).
//!
//! The app creates the token (card: `POST /v2/tokens`, Yape:
//! `POST /v2/tokens/yape`) with the *public* key, so card numbers never
//! reach this server. This adapter only turns that token into a charge
//! with the *secret* key.

use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::features::job::application::ports::{
    ChargeFound, ChargeLookup, PaymentCapture, PaymentError, PaymentGateway, TokenCharge,
};

const DEFAULT_BASE_URL: &str = "https://api.culqi.com";

pub struct CulqiPaymentGateway {
    http: reqwest::Client,
    secret_key: String,
    base_url: String,
}

impl CulqiPaymentGateway {
    pub fn new(secret_key: String) -> Self {
        Self::with_base_url(secret_key, DEFAULT_BASE_URL.to_string())
    }

    pub fn with_base_url(secret_key: String, base_url: String) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .expect("failed to build HTTP client");
        Self { http, secret_key, base_url }
    }
}

#[derive(Deserialize)]
struct ChargeResponse {
    id: Option<String>,
    object: Option<String>,
    action_code: Option<String>,
}

#[derive(Deserialize)]
struct ErrorResponse {
    #[serde(rename = "type")]
    kind: Option<String>,
    user_message: Option<String>,
    merchant_message: Option<String>,
}

/// Shown when the bank wants 3-D Secure, which the app does not drive yet.
const NEEDS_3DS_MESSAGE: &str =
    "Tu banco pide una verificación adicional que todavía no soportamos. Prueba con otra tarjeta o con Yape.";

/// Maps one Culqi HTTP answer to the port's outcome. Pure, so the mapping
/// is tested without a network.
pub(crate) fn interpret_charge_response(status: u16, body: &str) -> Result<PaymentCapture, PaymentError> {
    match status {
        200 | 201 => {
            let parsed: ChargeResponse = serde_json::from_str(body)
                .map_err(|e| PaymentError::Internal(format!("respuesta de Culqi ilegible: {e}")))?;
            if parsed.action_code.as_deref() == Some("REVIEW") {
                return Err(PaymentError::Rejected { user_message: NEEDS_3DS_MESSAGE.to_string() });
            }
            match (parsed.object.as_deref(), parsed.id) {
                (Some("charge"), Some(id)) => Ok(PaymentCapture {
                    gateway: "culqi".to_string(),
                    gateway_reference: id,
                    simulated: false,
                }),
                _ => Err(PaymentError::Internal("Culqi respondió sin un cargo".to_string())),
            }
        }
        400..=499 => {
            let parsed: ErrorResponse = serde_json::from_str(body).unwrap_or(ErrorResponse {
                kind: None,
                user_message: None,
                merchant_message: None,
            });
            match parsed.kind.as_deref() {
                // A decline the payer can act on: show Culqi's own words.
                Some("card_error") => Err(PaymentError::Rejected {
                    user_message: parsed
                        .user_message
                        .or(parsed.merchant_message)
                        .unwrap_or_else(|| "Tu pago fue rechazado. Prueba con otro medio de pago.".to_string()),
                }),
                Some("limit_api_error") => Err(PaymentError::Unavailable),
                // Bad key, bad parameters: our bug, not the payer's.
                _ => Err(PaymentError::Internal(
                    parsed.merchant_message.unwrap_or_else(|| format!("Culqi respondió {status}")),
                )),
            }
        }
        _ => Err(PaymentError::Unavailable),
    }
}

/// A charge as `GET /v2/charges/{id}` (or each item of the list) returns
/// it. Only what reconciliation needs.
#[derive(Deserialize)]
struct ChargeObject {
    object: Option<String>,
    id: Option<String>,
    amount: Option<i64>,
    currency_code: Option<String>,
    outcome: Option<ChargeOutcome>,
    metadata: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct ChargeOutcome {
    #[serde(rename = "type")]
    kind: Option<String>,
}

#[derive(Deserialize)]
struct ChargeList {
    #[serde(default)]
    data: Vec<serde_json::Value>,
}

/// Culqi's outcome for an authorized sale.
const SUCCESSFUL_SALE: &str = "venta_exitosa";

/// Reads one charge object. `None` when the value is not a charge at all.
pub(crate) fn parse_charge(value: &serde_json::Value) -> Option<ChargeFound> {
    let charge: ChargeObject = serde_json::from_value(value.clone()).ok()?;
    if charge.object.as_deref() != Some("charge") {
        return None;
    }
    let purchase_id = charge
        .metadata
        .as_ref()
        .and_then(|m| m.get("purchase_id"))
        .and_then(|v| v.as_str())
        .and_then(|raw| Uuid::parse_str(raw).ok());
    Some(ChargeFound {
        gateway_reference: charge.id?,
        amount_cents: charge.amount.unwrap_or(0),
        currency: charge.currency_code.unwrap_or_default(),
        purchase_id,
        succeeded: charge.outcome.and_then(|o| o.kind).as_deref() == Some(SUCCESSFUL_SALE),
    })
}

/// Maps the answer to `GET /v2/charges/{id}`.
pub(crate) fn interpret_charge_lookup(status: u16, body: &str) -> Result<Option<ChargeFound>, PaymentError> {
    match status {
        200 => {
            let value: serde_json::Value = serde_json::from_str(body)
                .map_err(|e| PaymentError::Internal(format!("respuesta de Culqi ilegible: {e}")))?;
            Ok(parse_charge(&value))
        }
        404 => Ok(None),
        429 | 500..=599 => Err(PaymentError::Unavailable),
        _ => Err(PaymentError::Internal(format!("Culqi respondió {status} al consultar un cargo"))),
    }
}

/// Maps the answer to `GET /v2/charges?…`, picking the charge tagged with
/// this purchase. Nothing else in the list is ours to settle.
pub(crate) fn interpret_charge_search(
    status: u16,
    body: &str,
    purchase_id: Uuid,
) -> Result<Option<ChargeFound>, PaymentError> {
    match status {
        200 => {
            let list: ChargeList = serde_json::from_str(body)
                .map_err(|e| PaymentError::Internal(format!("respuesta de Culqi ilegible: {e}")))?;
            Ok(list
                .data
                .iter()
                .filter_map(parse_charge)
                .filter(|c| c.purchase_id == Some(purchase_id))
                // A succeeded charge wins over a declined attempt.
                .max_by_key(|c| c.succeeded))
        }
        429 | 500..=599 => Err(PaymentError::Unavailable),
        _ => Err(PaymentError::Internal(format!("Culqi respondió {status} al buscar cargos"))),
    }
}

impl CulqiPaymentGateway {
    async fn get(&self, url: String, query: &[(&str, String)]) -> Result<(u16, String), PaymentError> {
        let response = self
            .http
            .get(url)
            .query(query)
            .bearer_auth(&self.secret_key)
            .send()
            .await
            .map_err(|e| {
                tracing::warn!(error = %e, "Culqi unreachable");
                PaymentError::Unavailable
            })?;
        let status = response.status().as_u16();
        Ok((status, response.text().await.unwrap_or_default()))
    }
}

#[async_trait]
impl PaymentGateway for CulqiPaymentGateway {
    /// The per-job client fee no longer exists (migration 0016); nothing
    /// should call this with Culqi wired.
    async fn capture_fee(
        &self,
        _amount_soles: i32,
        _payment_method: &str,
        _idempotency_key: Uuid,
    ) -> Result<PaymentCapture, PaymentError> {
        Err(PaymentError::Unavailable)
    }

    async fn charge_token(&self, charge: &TokenCharge) -> Result<PaymentCapture, PaymentError> {
        let response = self
            .http
            .post(format!("{}/v2/charges", self.base_url))
            .bearer_auth(&self.secret_key)
            .json(&json!({
                "amount": charge.amount_cents,
                "currency_code": "PEN",
                "email": charge.email,
                "source_id": charge.source_id,
                "description": charge.description,
                // Lets a charge be traced back to its purchase when
                // reconciling against the Culqi panel.
                "metadata": { "purchase_id": charge.idempotency_key.to_string() },
            }))
            .send()
            .await
            .map_err(|e| {
                tracing::warn!(error = %e, "Culqi unreachable");
                PaymentError::Unavailable
            })?;

        let status = response.status().as_u16();
        let body = response.text().await.unwrap_or_default();
        let outcome = interpret_charge_response(status, &body);
        if let Err(PaymentError::Internal(reason)) = &outcome {
            tracing::error!(status, %reason, "Culqi charge failed on our side");
        }
        outcome
    }

    async fn find_charge(&self, lookup: &ChargeLookup) -> Result<Option<ChargeFound>, PaymentError> {
        if let Some(charge_id) = &lookup.charge_id {
            // Only ever a path segment of Culqi's own API: anything that is
            // not a charge id is refused before it reaches the URL.
            if !charge_id.starts_with("chr_") || !charge_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return Ok(None);
            }
            let (status, body) = self.get(format!("{}/v2/charges/{charge_id}", self.base_url), &[]).await?;
            return interpret_charge_lookup(status, &body);
        }
        // No id: the request timed out before Culqi answered. Search the
        // charges of that amount (and email) for the one tagged with this
        // purchase when it was created.
        let mut query = vec![("amount", lookup.amount_cents.to_string()), ("limit", "100".to_string())];
        if let Some(email) = &lookup.email {
            query.push(("email", email.clone()));
        }
        let (status, body) = self.get(format!("{}/v2/charges", self.base_url), &query).await?;
        interpret_charge_search(status, &body, lookup.purchase_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_created_charge_is_captured() {
        let body = r#"{"object":"charge","id":"chr_test_HuVDSH10IoLKtYMa","outcome":{"type":"venta_exitosa"}}"#;
        let capture = interpret_charge_response(201, body).unwrap();
        assert_eq!(capture.gateway, "culqi");
        assert_eq!(capture.gateway_reference, "chr_test_HuVDSH10IoLKtYMa");
        assert!(!capture.simulated);
    }

    #[test]
    fn a_card_decline_carries_culqis_message_for_the_payer() {
        let body = r#"{"object":"error","type":"card_error","code":"DNGA0019","decline_code":"insufficient_funds",
            "merchant_message":"La tarjeta no tiene fondos suficientes.","user_message":"Su tarjeta no tiene fondos suficientes."}"#;
        match interpret_charge_response(402, body) {
            Err(PaymentError::Rejected { user_message }) => {
                assert_eq!(user_message, "Su tarjeta no tiene fondos suficientes.")
            }
            other => panic!("expected a rejection, got {other:?}"),
        }
    }

    #[test]
    fn a_3ds_review_is_a_rejection_not_a_capture() {
        let body = r#"{"user_message":"El usuario necesita autenticarse","action_code":"REVIEW"}"#;
        assert!(matches!(interpret_charge_response(200, body), Err(PaymentError::Rejected { .. })));
    }

    #[test]
    fn a_bad_key_is_our_bug_and_an_outage_is_retryable() {
        let auth = r#"{"object":"error","type":"authentication_error","merchant_message":"Llave inválida"}"#;
        assert!(matches!(interpret_charge_response(401, auth), Err(PaymentError::Internal(_))));
        assert!(matches!(interpret_charge_response(503, ""), Err(PaymentError::Unavailable)));
    }

    #[test]
    fn a_looked_up_charge_reports_its_purchase_and_whether_it_succeeded() {
        let purchase = Uuid::new_v4();
        let body = format!(
            r#"{{"object":"charge","id":"chr_test_abc","amount":2000,"currency_code":"PEN",
               "outcome":{{"type":"venta_exitosa","code":"AUT0000"}},"metadata":{{"purchase_id":"{purchase}"}}}}"#
        );
        let found = interpret_charge_lookup(200, &body).unwrap().unwrap();
        assert_eq!(found.gateway_reference, "chr_test_abc");
        assert_eq!(found.amount_cents, 2000);
        assert_eq!(found.purchase_id, Some(purchase));
        assert!(found.succeeded);

        assert_eq!(interpret_charge_lookup(404, "{}").unwrap(), None);
        assert!(matches!(interpret_charge_lookup(503, ""), Err(PaymentError::Unavailable)));
    }

    #[test]
    fn a_search_only_returns_the_charge_tagged_with_this_purchase() {
        let ours = Uuid::new_v4();
        let other = Uuid::new_v4();
        let body = format!(
            r#"{{"data":[
                {{"object":"charge","id":"chr_other","amount":2000,"currency_code":"PEN",
                  "outcome":{{"type":"venta_exitosa"}},"metadata":{{"purchase_id":"{other}"}}}},
                {{"object":"charge","id":"chr_ours","amount":2000,"currency_code":"PEN",
                  "outcome":{{"type":"venta_exitosa"}},"metadata":{{"purchase_id":"{ours}"}}}}
            ]}}"#
        );
        let found = interpret_charge_search(200, &body, ours).unwrap().unwrap();
        assert_eq!(found.gateway_reference, "chr_ours");
        assert_eq!(interpret_charge_search(200, r#"{"data":[]}"#, ours).unwrap(), None);
    }
}
