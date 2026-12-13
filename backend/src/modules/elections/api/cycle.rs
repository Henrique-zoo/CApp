//! Interface do ciclo automatizado, do calendário ao resultado e seu quadro.

use crate::{
    api::{
        error::{ApiError, ApiResult},
        extractors::ApiJson,
        state::AppState,
    },
    modules::{
        ca::domain::entities::Permission,
        elections::{
            api::{error, setup::setup_actor},
            application::services::cycle::{self, AuthorityTask, CycleDetails},
        },
        identity::api::extractors::AuthenticatedInstitutionalIdentity,
    },
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub(super) struct Page {
    #[serde(default)]
    after: i64,
}

pub(super) async fn details(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(page): Query<Page>,
    identity: AuthenticatedInstitutionalIdentity,
) -> ApiResult<Json<CycleDetails>> {
    if page.after < 0 {
        return Err(ApiError::bad_request());
    }
    let actor = setup_actor(&identity.into_inner());
    let details = cycle::details(&state.pg_database, id, actor, page.after)
        .await
        .map_err(error::public_read_error)?;
    Ok(Json(details))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct IdentifiedBallot {
    slate_id: Option<Uuid>,
}

pub(super) async fn vote(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    identity: AuthenticatedInstitutionalIdentity,
    ApiJson(ballot): ApiJson<IdentifiedBallot>,
) -> ApiResult<StatusCode> {
    let actor = setup_actor(&identity.into_inner());
    cycle::vote(&state.pg_database, id, actor, ballot.slate_id)
        .await
        .map_err(error::ballot_error)?;
    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DurationRequest {
    months: i32,
}

#[derive(Serialize)]
pub(super) struct MandateDuration {
    months: Option<i32>,
}

pub(super) async fn duration(
    State(state): State<AppState>,
    Path(center): Path<Uuid>,
    identity: AuthenticatedInstitutionalIdentity,
) -> ApiResult<Json<MandateDuration>> {
    let institution = identity.into_inner().institution_id;
    let months = cycle::duration(&state.pg_database, center, institution)
        .await
        .map_err(error::public_read_error)?;
    Ok(Json(MandateDuration { months }))
}

pub(super) async fn set_duration(
    State(state): State<AppState>,
    Path(center): Path<Uuid>,
    identity: AuthenticatedInstitutionalIdentity,
    ApiJson(request): ApiJson<DurationRequest>,
) -> ApiResult<StatusCode> {
    if !(1..=120).contains(&request.months) {
        return Err(ApiError::bad_request());
    }
    let identity = identity.into_inner();
    if !state
        .authorization
        .has_permission(identity.user_id, center, &Permission::ManageMembers)
        .await
        .map_err(|_| ApiError::internal_server_error())?
    {
        return Err(ApiError::forbidden());
    }
    cycle::set_duration(
        &state.pg_database,
        center,
        identity.institution_id,
        request.months,
    )
    .await
    .map_err(error::public_read_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Retorna tarefas da própria conta para a tentativa silenciosa no aparelho custodiante.
pub(super) async fn authority_tasks(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
) -> ApiResult<Json<Vec<AuthorityTask>>> {
    let actor = setup_actor(&identity.into_inner());
    let tasks = cycle::authority_tasks(&state.pg_database, actor)
        .await
        .map_err(error::public_read_error)?;
    Ok(Json(tasks))
}
