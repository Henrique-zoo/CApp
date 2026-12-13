//! Entradas HTTP de consulta e inscrição de chapas de uma eleição.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    api::{
        error::{ApiError, ApiResult},
        extractors::ApiJson,
        state::AppState,
    },
    modules::{
        elections::{
            api::{dto::AuthorityRegistrationRequestDto, setup},
            application::services::slates::{self, SlateError, SlateMember, SlateRegistration},
            domain::{
                entities::authority::AuthorityRole,
                identifiers::{ElectionId, SlateId},
            },
        },
        identity::api::extractors::AuthenticatedInstitutionalIdentity,
    },
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SlateOptionsResponse {
    registration_ends_at: Option<DateTime<Utc>>,
    can_register: bool,
    roles: Vec<SlateRoleResponse>,
    slates: Vec<SlateResponse>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SlateRoleResponse {
    id: Uuid,
    name: String,
    required: bool,
    max_members: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SlateResponse {
    id: Uuid,
    name: String,
    representative: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RegistrationRequest {
    name: String,
    members: Vec<MemberRequest>,
    credential: Option<AuthorityRegistrationRequestDto>,
    slate_id: Option<Uuid>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MemberRequest {
    role_id: Uuid,
    account_id: Uuid,
}

#[derive(Serialize)]
pub(super) struct RegistrationResponse {
    id: Uuid,
}

fn slate_error(error: SlateError) -> ApiError {
    let (status, code) = match error {
        SlateError::NotFound => (StatusCode::NOT_FOUND, "election_not_found"),
        SlateError::RegistrationClosed => (StatusCode::CONFLICT, "slate_registration_closed"),
        SlateError::Ineligible => (StatusCode::FORBIDDEN, "slate_member_not_eligible"),
        SlateError::Conflict => (StatusCode::CONFLICT, "slate_already_registered"),
        SlateError::LimitReached => (StatusCode::CONFLICT, "slate_limit_reached"),
        SlateError::Invalid(_) => (StatusCode::UNPROCESSABLE_ENTITY, "invalid_slate"),
        SlateError::Storage(_) => {
            tracing::error!(?error, "Falha na inscrição de chapa");
            return ApiError::internal_server_error();
        }
    };

    ApiError::new(status, code, error.to_string(), None)
}

/// Lista candidaturas, prazo e cargos para o formulário quando aplicável.
pub(super) async fn options(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    identity: AuthenticatedInstitutionalIdentity,
) -> ApiResult<Json<SlateOptionsResponse>> {
    let election = ElectionId::try_from_uuid(id).map_err(|_| ApiError::bad_request())?;
    let actor = setup::setup_actor(&identity.into_inner());
    let options = slates::options(&state.pg_database, actor, election)
        .await
        .map_err(slate_error)?;

    Ok(Json(SlateOptionsResponse {
        registration_ends_at: options.registration_ends_at,
        can_register: options.can_register,
        roles: options
            .roles
            .into_iter()
            .map(|role| SlateRoleResponse {
                id: role.id,
                name: role.name,
                required: role.required,
                max_members: role.max_members,
            })
            .collect(),
        slates: options
            .slates
            .into_iter()
            .map(|slate| SlateResponse {
                id: slate.id,
                name: slate.name,
                representative: slate.representative,
            })
            .collect(),
    }))
}

/// Inscreve a chapa e atribui sua representação à conta autenticada.
pub(super) async fn register(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    identity: AuthenticatedInstitutionalIdentity,
    ApiJson(request): ApiJson<RegistrationRequest>,
) -> ApiResult<(StatusCode, Json<RegistrationResponse>)> {
    let election = ElectionId::try_from_uuid(id).map_err(|_| ApiError::bad_request())?;
    let actor = setup::setup_actor(&identity.into_inner());
    let draft = SlateRegistration {
        name: request.name,
        members: request
            .members
            .into_iter()
            .map(|member| SlateMember {
                role_id: member.role_id,
                account_id: member.account_id,
            })
            .collect(),
    };
    let credential = match (request.slate_id, request.credential) {
        (None, None) => None,
        (Some(id), Some(proof)) => {
            let slate = SlateId::try_from_uuid(id).map_err(|_| ApiError::bad_request())?;
            Some((
                id,
                setup::verify_credential(
                    &state,
                    proof,
                    election.into_uuid(),
                    id,
                    AuthorityRole::Slate(slate),
                )?,
            ))
        }
        _ => return Err(ApiError::bad_request()),
    };
    let id =
        slates::register_with_credential(&state.pg_database, actor, election, draft, credential)
            .await
            .map_err(slate_error)?;
    Ok((StatusCode::CREATED, Json(RegistrationResponse { id })))
}
