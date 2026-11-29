use std::collections::BTreeMap;
use std::sync::Arc;

use uuid::Uuid;

use crate::features::job::domain::{ExpiryReason, JobRepository, JobRequest};
use crate::features::notifications::domain::{
    DeviceTokenRepository, NotificationError, PushError, PushEvent, PushMessage, PushSender,
};
use crate::features::technician::domain::TechnicianRepository;
use crate::state::AppState;

/// Longest chat preview put in a notification. Lock screens cut long
/// text anyway, and the full message is one tap away.
const MAX_PREVIEW_CHARS: usize = 120;

/// Turns what a request did ([`PushEvent`]) into a notification for the
/// person on the other side, and sends it.
///
/// Handlers call [`Notifier::notify`] *after* their use case succeeded,
/// so nothing is announced that did not happen. Sending runs in the
/// background: a slow or failing FCM must never slow down or fail the
/// request that caused it.
#[derive(Clone)]
pub struct Notifier {
    jobs: Arc<dyn JobRepository>,
    technicians: Arc<dyn TechnicianRepository>,
    devices: Arc<dyn DeviceTokenRepository>,
    sender: Arc<dyn PushSender>,
}

impl Notifier {
    pub fn new(
        jobs: Arc<dyn JobRepository>,
        technicians: Arc<dyn TechnicianRepository>,
        devices: Arc<dyn DeviceTokenRepository>,
        sender: Arc<dyn PushSender>,
    ) -> Self {
        Self { jobs, technicians, devices, sender }
    }

    pub fn from_state(state: &AppState) -> Self {
        Self::new(
            state.job_repository.clone(),
            state.technician_repository.clone(),
            state.device_token_repository.clone(),
            state.push_sender.clone(),
        )
    }

    /// Fire and forget. Failures are logged, never returned.
    pub fn notify(&self, event: PushEvent) {
        if !self.sender.is_configured() {
            return;
        }
        let notifier = self.clone();
        tokio::spawn(async move {
            if let Err(error) = notifier.deliver(&event).await {
                tracing::warn!(%error, kind = event.kind(), "push notification not delivered");
            }
        });
    }

    /// Sends `event` now and returns how many devices accepted it. What
    /// [`Notifier::notify`] runs in the background; public so it can be
    /// awaited where the result matters (tests).
    pub async fn deliver(&self, event: &PushEvent) -> Result<usize, NotificationError> {
        let Some(job) = self
            .jobs
            .find_job_request_by_id(event.job_id())
            .await
            .map_err(|e| NotificationError::Repository(e.to_string()))?
        else {
            return Ok(0);
        };

        let Some(recipient) = self.recipient(&job, event).await? else {
            return Ok(0);
        };
        let message = compose(&job, event);

        let mut delivered = 0;
        for token in self.devices.tokens_for(recipient).await? {
            match self.sender.send(&token, &message).await {
                Ok(()) => delivered += 1,
                // Uninstalled app or cleared data: the token is dead for
                // good, and keeping it would cost a failed send per event.
                Err(PushError::InvalidToken) => self.devices.remove(&token).await?,
                Err(PushError::Unavailable(reason)) => {
                    tracing::warn!(%reason, kind = event.kind(), "push provider refused a message");
                }
            }
        }
        Ok(delivered)
    }

    /// Who hears about `event`: always the participant who did *not* cause
    /// it. `None` when there is nobody (a cancelled auction nobody won).
    async fn recipient(&self, job: &JobRequest, event: &PushEvent) -> Result<Option<Uuid>, NotificationError> {
        let to_client = Some(job.client_id);
        match event {
            PushEvent::DirectRequestAnswered { .. }
            | PushEvent::OfferReceived { .. }
            | PushEvent::TechnicianWithdrew { .. }
            | PushEvent::JobExpired { .. } => Ok(to_client),
            PushEvent::DirectRequestReceived { .. }
            | PushEvent::OfferChosen { .. }
            | PushEvent::JobCancelled { .. }
            | PushEvent::JobGoingStale { .. } => self.technician_user(job).await,
            PushEvent::NewMessage { sender_id, .. } => {
                if *sender_id == job.client_id {
                    self.technician_user(job).await
                } else {
                    Ok(to_client)
                }
            }
        }
    }

    async fn technician_user(&self, job: &JobRequest) -> Result<Option<Uuid>, NotificationError> {
        let Some(profile_id) = job.technician_profile_id else {
            return Ok(None);
        };
        Ok(self
            .technicians
            .find_profile_by_id(profile_id)
            .await
            .map_err(|e| NotificationError::Repository(e.to_string()))?
            .map(|profile| profile.user_id))
    }
}

/// The words on the lock screen. Written for the recipient, in the voice
/// of the rest of the app.
fn compose(job: &JobRequest, event: &PushEvent) -> PushMessage {
    let job_title = job.title.as_deref().map(str::trim).filter(|t| !t.is_empty()).unwrap_or("tu solicitud");
    let (title, body) = match event {
        PushEvent::DirectRequestReceived { .. } => (
            "Nueva solicitud directa".to_string(),
            format!("{job_title}. Acéptala o recházala desde Cerca."),
        ),
        PushEvent::DirectRequestAnswered { accepted: true, .. } => (
            "Aceptaron tu solicitud".to_string(),
            format!("{job_title}. Ya puedes coordinar por el chat."),
        ),
        PushEvent::DirectRequestAnswered { accepted: false, .. } => (
            "Rechazaron tu solicitud".to_string(),
            format!("{job_title}. Puedes contactar a otro técnico o publicar una licitación."),
        ),
        PushEvent::OfferReceived { .. } => (
            "Recibiste una oferta".to_string(),
            format!("Un técnico ofertó por «{job_title}»."),
        ),
        PushEvent::OfferChosen { .. } => (
            "¡Ganaste el trabajo!".to_string(),
            format!("El cliente eligió tu oferta para «{job_title}»."),
        ),
        PushEvent::NewMessage { preview, .. } => ("Nuevo mensaje".to_string(), truncate(preview, MAX_PREVIEW_CHARS)),
        PushEvent::JobCancelled { .. } => (
            "Trabajo cancelado".to_string(),
            format!("El cliente canceló «{job_title}»."),
        ),
        PushEvent::TechnicianWithdrew { reopened: true, .. } => (
            "El técnico se retiró".to_string(),
            format!("«{job_title}» vuelve a estar abierto: elige otra de las ofertas."),
        ),
        PushEvent::TechnicianWithdrew { reopened: false, .. } => (
            "El técnico se retiró".to_string(),
            format!("«{job_title}» se canceló. Puedes contactar a otro técnico."),
        ),
        PushEvent::JobExpired { reason: ExpiryReason::AuctionUnanswered, .. } => (
            "Tu licitación venció".to_string(),
            format!("«{job_title}»: no elegiste una oferta en 14 días. Puedes publicarla de nuevo."),
        ),
        PushEvent::JobExpired { reason: ExpiryReason::DirectUnanswered, .. } => (
            "Tu solicitud venció".to_string(),
            format!("«{job_title}»: el técnico no respondió en 48 horas. Prueba con otro o publica una licitación."),
        ),
        PushEvent::JobExpired { reason: ExpiryReason::Stale, .. } => (
            "Trabajo cerrado por inactividad".to_string(),
            format!("«{job_title}» no tuvo avances en 7 días."),
        ),
        PushEvent::JobGoingStale { .. } => (
            "¿Cómo va el trabajo?".to_string(),
            format!("«{job_title}» no tiene avances hace 5 días. Actualízalo o se cerrará a los 7."),
        ),
    };

    let mut data = BTreeMap::new();
    data.insert("type".to_string(), event.kind().to_string());
    data.insert("job_id".to_string(), job.id.to_string());
    PushMessage { title, body, data }
}

fn truncate(text: &str, max_chars: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let cut: String = text.chars().take(max_chars - 1).collect();
    format!("{}…", cut.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_counts_characters_not_bytes() {
        assert_eq!(truncate("  hola  ", 10), "hola");
        assert_eq!(truncate("ñandú está aquí", 6), "ñandú…");
        assert_eq!(truncate(&"a".repeat(200), 120).chars().count(), 120);
    }
}
