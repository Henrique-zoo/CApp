//! Recebe a designação da gestão e a configuração da conta indicada.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    api::{
        error::{ApiError, ApiResult},
        extractors::ApiJson,
        state::AppState,
    },
    modules::{
        ca::domain::entities::Permission,
        elections::{
            api::{dto::AuthorityRegistrationRequestDto, error},
            application::{
                board::BoardError,
                ports::PreparationSigner,
                services::setup::{
                    self, AutomatedConfiguration, Configuration, SetupActor, SetupError,
                },
            },
            domain::entities::authority::AuthorityRole,
        },
        identity::{
            api::extractors::AuthenticatedInstitutionalIdentity,
            application::services::authentication::AuthenticatedIdentity,
        },
    },
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CommissionRequest {
    id: Uuid,
    commission_account_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ConfigurationRequest {
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
    slate_registration_ends_at: Option<DateTime<Utc>>,
    modality: Option<String>,
    takeover_date: Option<NaiveDate>,
    credential: Option<AuthorityRegistrationRequestDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PendingSetupResponse {
    id: Uuid,
    representative: String,
    can_configure: bool,
}

fn setup_error(error: SetupError) -> ApiError {
    let (status, code) = match error {
        SetupError::NotFound => (StatusCode::NOT_FOUND, "election_preparation_not_found"),
        SetupError::Forbidden => (StatusCode::FORBIDDEN, "election_setup_forbidden"),
        SetupError::Invalid(_) => (StatusCode::UNPROCESSABLE_ENTITY, "invalid_election_setup"),
        SetupError::Conflict => (StatusCode::CONFLICT, "election_already_exists"),
        SetupError::Storage(_) => {
            tracing::error!(?error, "Falha na preparação eleitoral");
            return ApiError::internal_server_error();
        }
    };

    ApiError::new(status, code, error.to_string(), None)
}

pub(super) fn setup_actor(identity: &AuthenticatedIdentity) -> SetupActor {
    SetupActor {
        account: identity.user_id,
        institution: identity.institution_id,
    }
}

async fn manages_commission(state: &AppState, actor: SetupActor, center: Uuid) -> ApiResult<bool> {
    state
        .authorization
        .has_permission(
            actor.account,
            center,
            &Permission::ManageElectoralCommission,
        )
        .await
        .map_err(|_| ApiError::internal_server_error())
}

/// Guarda a indicação da gestão sem definir calendário ou chapas.
pub(super) async fn designate(
    State(state): State<AppState>,
    Path(center): Path<Uuid>,
    identity: AuthenticatedInstitutionalIdentity,
    ApiJson(request): ApiJson<CommissionRequest>,
) -> ApiResult<StatusCode> {
    let actor = setup_actor(&identity.into_inner());
    if !manages_commission(&state, actor, center).await? {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "election_setup_forbidden",
            "Sua conta precisa gerenciar a comissão eleitoral do CA.",
            None,
        ));
    }

    setup::designate(
        &state.pg_database,
        actor,
        center,
        request.id,
        request.commission_account_id,
    )
    .await
    .map_err(setup_error)?;
    Ok(StatusCode::CREATED)
}

/// Lista preparações visíveis à conta no Centro Acadêmico selecionado.
pub(super) async fn list_pending(
    State(state): State<AppState>,
    Path(center): Path<Uuid>,
    identity: AuthenticatedInstitutionalIdentity,
) -> ApiResult<Json<Vec<PendingSetupResponse>>> {
    let actor = setup_actor(&identity.into_inner());
    let can_manage = manages_commission(&state, actor, center).await?;
    let pending = setup::list_pending(&state.pg_database, actor, center, can_manage)
        .await
        .map_err(setup_error)?;
    Ok(Json(
        pending
            .into_iter()
            .map(|item| PendingSetupResponse {
                id: item.id,
                representative: item.representative,
                can_configure: item.can_configure,
            })
            .collect(),
    ))
}

/// Cria a eleição com o calendário definido pela conta da comissão.
pub(super) async fn configure(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    identity: AuthenticatedInstitutionalIdentity,
    ApiJson(request): ApiJson<ConfigurationRequest>,
) -> ApiResult<StatusCode> {
    let actor = setup_actor(&identity.into_inner());
    let automated = match (request.modality.as_deref(), request.takeover_date) {
        (Some(modality @ ("confidential" | "identified")), Some(takeover_date))
            if request.slate_registration_ends_at.is_none() =>
        {
            let credential = request
                .credential
                .map(|credential| {
                    verify_credential(&state, credential, id, id, AuthorityRole::Commission)
                })
                .transpose()?;
            Some(AutomatedConfiguration {
                confidential: modality == "confidential",
                takeover_date,
                credential,
            })
        }
        (None, None)
            if request.slate_registration_ends_at.is_some() && request.credential.is_none() =>
        {
            None
        }
        _ => return Err(ApiError::bad_request()),
    };
    let settings = Configuration {
        starts_at: request.starts_at,
        ends_at: request.ends_at,
        slate_registration_ends_at: request
            .slate_registration_ends_at
            .unwrap_or(request.starts_at),
    };

    let result = if let Some(automated) = automated {
        setup::configure_automated(
            &state.pg_database,
            actor,
            id,
            settings,
            automated,
            Utc::now(),
        )
        .await
    } else {
        setup::configure(&state.pg_database, actor, id, settings, Utc::now()).await
    };
    result.map_err(setup_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Vincula a prova pública aos identificadores esperados antes da gravação.
pub(super) fn verify_credential(
    state: &AppState,
    request: AuthorityRegistrationRequestDto,
    election: Uuid,
    authority: Uuid,
    role: AuthorityRole,
) -> ApiResult<serde_json::Value> {
    let proof = request
        .into_proof()
        .map_err(|error| error::tally_error(BoardError::InvalidEvidence(Box::new(error))))?;
    if proof.election.into_uuid() != election
        || proof.authority.id().into_uuid() != authority
        || proof.authority.role() != role
    {
        return Err(ApiError::bad_request());
    }
    state
        .election_signer
        .as_deref()
        .ok_or_else(ApiError::service_unavailable)?
        .verify_credential(&proof)
        .map_err(error::tally_error)
}
