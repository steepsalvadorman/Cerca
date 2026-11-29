use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use crate::features::auth::interfaces::http::middleware::{ClientUser, CurrentUser, TechnicianUser};
use crate::features::job::application::{
    JobAccess, RespondDirectJobUseCase, WithdrawJobInput, WithdrawJobUseCase,
    AdvanceProgressUseCase, CancelJobInput, CancelJobUseCase, ChooseOfferInput, ChooseOfferUseCase,
    CreateJobInput, CreateJobUseCase, GetClientHistoryUseCase, GetJobOffersUseCase,
    GetJobRequestUseCase, GetTechnicianJobsUseCase, PayFeeInput, PayFeeUseCase, RateJobInput,
    RateJobUseCase, SubmitOfferInput, SubmitOfferUseCase,
};
use crate::features::job::domain::{JobError, JobStatus, WithdrawalOutcome};
use crate::features::notifications::application::Notifier;
use crate::features::notifications::domain::PushEvent;
use crate::shared::AppError;
use crate::state::AppState;

use super::dto::{
    AcceptDirectJobRequest, CancelJobRequest, ChooseOfferRequest, WithdrawJobRequest, WithdrawJobResponse, CreateJobRequest, JobOfferResponse, JobRequestResponse,
    JobView, PayFeeRequest, PayFeeResponse, RateJobRequest, SubmitOfferRequest, TechnicianJobsResponse,
};

pub async fn create_job(
    State(state): State<AppState>,
    current_user: ClientUser,
    Json(body): Json<CreateJobRequest>,
) -> Result<(StatusCode, Json<JobView>), AppError> {
    body.validate()?;

    let use_case = CreateJobUseCase::new(state.job_repository.clone(), state.technician_repository.clone());
    let job = use_case
        .execute(CreateJobInput {
            client_id: current_user.user_id,
            technician_profile_id: body.technician_profile_id,
            tech_team_id: body.tech_team_id,
            job_kind: body.job_kind,
            title: body.title,
            address: body.address,
            // Stored exactly as validated: matching is equality, so
            // " miraflores" would otherwise be a district of its own.
            category: body.category.map(|c| c.trim().to_string()),
            district: body.district.map(|d| d.trim().to_string()),
            mobility_included: body.mobility_included,
        })
        .await?;

    // A bidding job reaches technicians through their feed; a direct one
    // names a single technician, who would otherwise never hear of it.
    if job.job_kind == "direct" {
        Notifier::from_state(&state).notify(PushEvent::DirectRequestReceived { job_id: job.id });
    }

    // The creator is the owning client by construction.
    Ok((StatusCode::CREATED, Json(JobView::Full(Box::new(job.into())))))
}

pub async fn get_job(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: CurrentUser,
) -> Result<Json<JobView>, AppError> {
    let use_case = GetJobRequestUseCase::new(state.job_repository.clone(), state.technician_repository.clone());
    let found = use_case
        .execute(id, current_user.user_id)
        .await?
        .ok_or(AppError::Job(JobError::JobNotFound))?;

    let technician_phone = match (found.access, &found.job) {
        (JobAccess::OwningClient, job) if job.status == JobStatus::Active => match job.technician_profile_id {
            Some(profile_id) => state
                .technician_repository
                .find_profile_by_id(profile_id)
                .await?
                .and_then(|profile| profile.phone),
            None => None,
        },
        _ => None,
    };

    // The payload depends on *how* the caller is related to the job: a
    // technician who may bid on it gets the restricted view, never the
    // client's identity or address.
    let mut view = JobView::for_access(found.job, found.access);
    if let JobView::Full(response) = &mut view {
        response.technician_phone = technician_phone;
    }
    Ok(Json(view))
}

pub async fn pay_fee(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: ClientUser,
    Json(body): Json<PayFeeRequest>,
) -> Result<Json<PayFeeResponse>, AppError> {
    let payment_method = body.validate()?;

    let use_case = PayFeeUseCase::new(state.job_repository.clone(), state.payment_gateway.clone());
    let result = use_case
        .execute(PayFeeInput {
            job_request_id: id,
            client_id: current_user.user_id,
            payment_method,
        })
        .await?;

    Ok(Json(PayFeeResponse {
        gateway_reference: result.gateway_reference,
        simulated: result.simulated,
    }))
}

/// Moves the job along its timeline. Technician-only: a client closing
/// their own job would be marking work complete that they cannot verify,
/// and rating it straight afterwards (GAP-15). The role gate lives in the
/// extractor so the rejection is a clean 403 before the use case runs.
pub async fn advance_progress(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: TechnicianUser,
) -> Result<StatusCode, AppError> {
    let use_case = AdvanceProgressUseCase::new(state.job_repository.clone(), state.technician_repository.clone());
    use_case.execute(id, current_user.user_id).await?;

    Ok(StatusCode::OK)
}

pub async fn accept_direct_job(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: TechnicianUser,
    Json(body): Json<AcceptDirectJobRequest>,
) -> Result<StatusCode, AppError> {
    RespondDirectJobUseCase::new(state.job_repository.clone(), state.technician_repository.clone())
        .accept(id, current_user.user_id, body.price, &body.eta)
        .await?;
    Notifier::from_state(&state).notify(PushEvent::DirectRequestAnswered { job_id: id, accepted: true });
    Ok(StatusCode::OK)
}

pub async fn decline_direct_job(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: TechnicianUser,
) -> Result<StatusCode, AppError> {
    RespondDirectJobUseCase::new(state.job_repository.clone(), state.technician_repository.clone())
        .decline(id, current_user.user_id)
        .await?;
    Notifier::from_state(&state).notify(PushEvent::DirectRequestAnswered { job_id: id, accepted: false });
    Ok(StatusCode::OK)
}

/// The assigned technician leaves the job (MVP-09). Technician-only by
/// the extractor; the use case checks they are the one on it.
pub async fn withdraw_job(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: TechnicianUser,
    Json(body): Json<WithdrawJobRequest>,
) -> Result<Json<WithdrawJobResponse>, AppError> {
    let reason = body.validated_reason()?;
    let outcome = WithdrawJobUseCase::new(state.job_repository.clone(), state.technician_repository.clone())
        .execute(WithdrawJobInput { job_request_id: id, technician_user_id: current_user.user_id, reason })
        .await?;

    let reopened = outcome == WithdrawalOutcome::Reopened;
    Notifier::from_state(&state).notify(PushEvent::TechnicianWithdrew { job_id: id, reopened });
    Ok(Json(WithdrawJobResponse { outcome: if reopened { "reopened" } else { "cancelled" } }))
}

pub async fn rate_job(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: ClientUser,
    Json(body): Json<RateJobRequest>,
) -> Result<StatusCode, AppError> {
    body.validate()?;

    let use_case = RateJobUseCase::new(
        state.job_repository.clone(),
        state.technician_repository.clone(),
    );
    use_case
        .execute(RateJobInput {
            job_request_id: id,
            client_id: current_user.user_id,
            rating: body.rating,
            comment: body.comment,
        })
        .await?;

    Ok(StatusCode::OK)
}

pub async fn get_offers(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: ClientUser,
) -> Result<Json<Vec<JobOfferResponse>>, AppError> {
    let use_case = GetJobOffersUseCase::new(state.job_repository.clone(), state.technician_repository.clone());
    let offers = use_case.execute(id, current_user.user_id).await?;

    Ok(Json(offers.into_iter().map(Into::into).collect()))
}

pub async fn submit_offer(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: TechnicianUser,
    Json(body): Json<SubmitOfferRequest>,
) -> Result<StatusCode, AppError> {
    let use_case = SubmitOfferUseCase::new(state.job_repository.clone(), state.technician_repository.clone());
    use_case
        .execute(SubmitOfferInput {
            job_request_id: id,
            technician_user_id: current_user.user_id,
            price: body.price,
            eta: body.eta,
        })
        .await?;

    Notifier::from_state(&state).notify(PushEvent::OfferReceived { job_id: id });
    Ok(StatusCode::CREATED)
}

pub async fn choose_offer(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: ClientUser,
    Json(body): Json<ChooseOfferRequest>,
) -> Result<StatusCode, AppError> {
    let use_case = ChooseOfferUseCase::new(state.job_repository.clone());
    use_case
        .execute(ChooseOfferInput {
            job_request_id: id,
            client_id: current_user.user_id,
            offer_id: body.offer_id,
        })
        .await?;

    // The winner has already been charged a credit; until now they only
    // found out by opening the app.
    Notifier::from_state(&state).notify(PushEvent::OfferChosen { job_id: id });
    Ok(StatusCode::OK)
}

/// Ends an open or in-progress job. Client-only: the client is the one who
/// posted the work, and a technician walking away is an abandonment rather
/// than a cancellation (GAP-19).
pub async fn cancel_job(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: ClientUser,
    Json(body): Json<CancelJobRequest>,
) -> Result<StatusCode, AppError> {
    let use_case = CancelJobUseCase::new(state.job_repository.clone());
    use_case
        .execute(CancelJobInput {
            job_request_id: id,
            client_id: current_user.user_id,
            reason: body.reason,
        })
        .await?;

    Notifier::from_state(&state).notify(PushEvent::JobCancelled { job_id: id });
    Ok(StatusCode::OK)
}

pub async fn get_client_history(
    State(state): State<AppState>,
    current_user: ClientUser,
) -> Result<Json<Vec<JobRequestResponse>>, AppError> {
    let use_case = GetClientHistoryUseCase::new(state.job_repository.clone());
    let history = use_case.execute(current_user.user_id).await?;

    Ok(Json(history.into_iter().map(Into::into).collect()))
}

pub async fn get_technician_jobs(
    State(state): State<AppState>,
    current_user: TechnicianUser,
) -> Result<Json<TechnicianJobsResponse>, AppError> {
    let use_case = GetTechnicianJobsUseCase::new(state.job_repository.clone(), state.technician_repository.clone());
    let jobs = use_case.execute(current_user.user_id).await?;

    Ok(Json(TechnicianJobsResponse::from(jobs)))
}
