//! `POST /webhooks/culqi`: Culqi's notification of a charge (MVP-16).
//!
//! Culqi does not sign its webhooks, so the body is treated as a hint and
//! nothing more: it names a charge and the purchase it was tagged with, and
//! `ReconcilePurchasesUseCase` reads that charge back from Culqi with the
//! secret key before crediting anything.
//!
//! The URL configured in the Culqi panel carries `?token=<CULQI_WEBHOOK_SECRET>`.
//! It is not what makes the webhook safe (the read-back is); it keeps
//! strangers from making this server call Culqi on their behalf.
//!
//! Answers: 200 for anything handled or deliberately ignored, so Culqi does
//! not retry it; 503 when Culqi could not be asked, so it does.

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::features::credits::application::{ReconcileOutcome, ReconcilePurchasesUseCase};
use crate::features::credits::domain::{CreditError, ReconciledBy};
use crate::state::AppState;

#[derive(Deserialize)]
pub struct WebhookQuery {
    #[serde(default)]
    token: Option<String>,
}

/// What a webhook body points at: a charge, and the purchase it says it
/// pays for. Both are only where to look.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ChargeHint {
    pub charge_id: String,
    pub purchase_id: Uuid,
}

/// Reads an event. `data` arrives as a JSON *string* in Culqi's webhooks
/// and as an object in its events API; both are accepted. Anything that is
/// not a charge tagged with a purchase is `None`.
pub(crate) fn charge_hint(event: &Value) -> Option<ChargeHint> {
    let data = match event.get("data")? {
        Value::String(raw) => serde_json::from_str::<Value>(raw).ok()?,
        other => other.clone(),
    };
    if data.get("object")?.as_str()? != "charge" {
        return None;
    }
    let charge_id = data.get("id")?.as_str()?.to_string();
    let purchase_id = Uuid::parse_str(data.get("metadata")?.get("purchase_id")?.as_str()?).ok()?;
    Some(ChargeHint { charge_id, purchase_id })
}

/// Equal-time comparison, so the token cannot be guessed byte by byte from
/// response times.
fn same_secret(given: &str, expected: &str) -> bool {
    let (a, b) = (given.as_bytes(), expected.as_bytes());
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub async fn culqi_webhook(
    State(state): State<AppState>,
    Query(query): Query<WebhookQuery>,
    body: String,
) -> (StatusCode, Json<Value>) {
    if let Some(expected) = &state.culqi_webhook_secret
        && !query.token.as_deref().is_some_and(|given| same_secret(given, expected))
    {
        return (StatusCode::UNAUTHORIZED, Json(json!({ "error": "invalid webhook token" })));
    }

    let event: Value = match serde_json::from_str(&body) {
        Ok(event) => event,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({ "error": "the body is not JSON" }))),
    };
    let event_type = event.get("type").and_then(Value::as_str).unwrap_or("").to_string();
    let Some(hint) = charge_hint(&event) else {
        tracing::debug!(%event_type, "Culqi event ignored: not a charge tagged with a purchase");
        return (StatusCode::OK, Json(json!({ "result": "ignored" })));
    };

    let outcome = ReconcilePurchasesUseCase::new(state.credit_repository.clone(), state.payment_gateway.clone())
        .reconcile(hint.purchase_id, Some(hint.charge_id), ReconciledBy::Webhook)
        .await;

    let result = match outcome {
        Ok(ReconcileOutcome::Credited) => "credited",
        Ok(ReconcileOutcome::AlreadySettled) => "already_settled",
        Ok(ReconcileOutcome::NotCharged) => "not_charged",
        Ok(ReconcileOutcome::Mismatch) => "mismatch",
        Ok(ReconcileOutcome::UnknownPurchase) => "unknown_purchase",
        Err(CreditError::PaymentUnavailable) => {
            return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({ "error": "could not confirm the charge with Culqi" })));
        }
        Err(error) => {
            tracing::error!(%error, purchase_id = %hint.purchase_id, "Culqi webhook failed");
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "internal server error" })));
        }
    };
    tracing::info!(%event_type, purchase_id = %hint.purchase_id, result, "Culqi webhook");
    (StatusCode::OK, Json(json!({ "result": result })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_charge_event_points_at_its_charge_and_purchase_whether_data_is_a_string_or_an_object() {
        let purchase = Uuid::new_v4();
        let charge = json!({ "object": "charge", "id": "chr_test_1", "metadata": { "purchase_id": purchase.to_string() } });
        let expected = Some(ChargeHint { charge_id: "chr_test_1".to_string(), purchase_id: purchase });

        let as_string = json!({ "object": "event", "type": "charge.creation.succeeded", "data": charge.to_string() });
        assert_eq!(charge_hint(&as_string), expected);
        let as_object = json!({ "object": "event", "type": "charge.creation.succeeded", "data": charge });
        assert_eq!(charge_hint(&as_object), expected);
    }

    #[test]
    fn other_events_point_at_nothing() {
        let order = json!({ "type": "order.status.changed", "data": "{\"object\":\"order\",\"id\":\"ord_1\"}" });
        assert_eq!(charge_hint(&order), None);
        let untagged = json!({ "data": { "object": "charge", "id": "chr_1", "metadata": {} } });
        assert_eq!(charge_hint(&untagged), None);
        assert_eq!(charge_hint(&json!({})), None);
    }

    #[test]
    fn the_token_must_match_exactly() {
        assert!(same_secret("abc123", "abc123"));
        assert!(!same_secret("abc12", "abc123"));
        assert!(!same_secret("abc124", "abc123"));
    }
}
