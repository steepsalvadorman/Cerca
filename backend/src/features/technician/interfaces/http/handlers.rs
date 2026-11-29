use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;

use crate::features::auth::interfaces::http::middleware::TechnicianUser;
use crate::features::technician::application::{
    ConfirmDocumentUploadInput, ConfirmDocumentUploadUseCase, CreateDocumentUploadUrlInput,
    CreateDocumentUploadUrlUseCase, GetProvidersUseCase, SaveTechnicianProfileInput,
    SaveTechnicianProfileUseCase,
};
use crate::features::technician::domain::TechnicianError;
use crate::shared::catalog::{DISTRICTS, TRADE_CATEGORIES};
use crate::shared::{validation, AppError};
use crate::state::AppState;

use super::dto::{
    DocResponse, DocumentUploadUrlRequest, DocumentUploadUrlResponse, ListProvidersResponse,
    OwnTechnicianProfileResponse, SaveProfileRequest,
};

#[derive(Deserialize)]
pub struct ProvidersQuery {
    category: Option<String>,
    district: Option<String>,
}

pub async fn get_providers(
    State(state): State<AppState>,
    Query(query): Query<ProvidersQuery>,
) -> Result<Json<ListProvidersResponse>, AppError> {
    let use_case = GetProvidersUseCase::new(state.technician_repository.clone());
    // An unknown slug is a 422, not an empty list: a typo in the app
    // would otherwise look exactly like "nobody works there".
    if let Some(category) = query.category.as_deref() {
        validation::one_of("category", category, &TRADE_CATEGORIES)?;
    }
    if let Some(district) = query.district.as_deref() {
        validation::one_of("district", district, &DISTRICTS)?;
    }
    let output = use_case.execute(query.category, query.district).await?;

    Ok(Json(ListProvidersResponse {
        technicians: output.technicians.into_iter().map(Into::into).collect(),
        teams: output.teams.into_iter().map(Into::into).collect(),
    }))
}

pub async fn get_my_profile(
    State(state): State<AppState>,
    current_user: TechnicianUser,
) -> Result<Json<OwnTechnicianProfileResponse>, AppError> {
    let profile = state
        .technician_repository
        .find_profile_by_user_id(current_user.user_id)
        .await?
        .ok_or(AppError::Technician(TechnicianError::TechnicianNotFound))?;

    Ok(Json(OwnTechnicianProfileResponse::from(profile)))
}

pub async fn save_profile(
    State(state): State<AppState>,
    current_user: TechnicianUser,
    Json(body): Json<SaveProfileRequest>,
) -> Result<StatusCode, AppError> {
    body.validate()?;
    let phone = body.validated_phone()?;

    let use_case = SaveTechnicianProfileUseCase::new(
        state.technician_repository.clone(),
        state.user_repository.clone(),
    );

    use_case
        .execute(SaveTechnicianProfileInput {
            user_id: current_user.user_id,
            oficio: body.oficio,
            price_label: body.price_label,
            coverage_km: body.coverage_km,
            available_days: body.available_days,
            categories: body.categories,
            districts: body.districts,
            phone,
        })
        .await?;

    Ok(StatusCode::OK)
}

pub async fn create_document_upload_url(
    State(state): State<AppState>,
    Path(document_key): Path<String>,
    current_user: TechnicianUser,
    Json(body): Json<DocumentUploadUrlRequest>,
) -> Result<Json<DocumentUploadUrlResponse>, AppError> {
    body.validate()?;

    let use_case = CreateDocumentUploadUrlUseCase::new(
        state.technician_repository.clone(),
        state.object_storage.clone(),
    );

    let output = use_case
        .execute(CreateDocumentUploadUrlInput {
            user_id: current_user.user_id,
            document_key,
            content_type: body.content_type,
            original_filename: body.original_filename,
        })
        .await?;

    Ok(Json(DocumentUploadUrlResponse {
        upload_url: output.upload_url,
        storage_key: output.storage_key,
    }))
}

pub async fn confirm_document_upload(
    State(state): State<AppState>,
    Path(document_key): Path<String>,
    current_user: TechnicianUser,
) -> Result<StatusCode, AppError> {
    // Confirmation asks the bucket what actually landed, so it needs the
    // storage port too — not just the repository.
    let use_case = ConfirmDocumentUploadUseCase::new(
        state.technician_repository.clone(),
        state.object_storage.clone(),
    );

    use_case
        .execute(ConfirmDocumentUploadInput {
            user_id: current_user.user_id,
            document_key,
        })
        .await?;

    Ok(StatusCode::OK)
}

pub async fn get_documents(
    State(state): State<AppState>,
    current_user: TechnicianUser,
) -> Result<Json<Vec<DocResponse>>, AppError> {
    let profile = state
        .technician_repository
        .find_profile_by_user_id(current_user.user_id)
        .await?
        .ok_or(AppError::Technician(TechnicianError::TechnicianNotFound))?;

    let docs = state.technician_repository.find_documents(profile.id).await?;

    Ok(Json(docs.into_iter().map(Into::into).collect()))
}
