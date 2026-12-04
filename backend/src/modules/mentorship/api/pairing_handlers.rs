//! Handlers HTTP do pareamento manual de padrinho e afilhado (§ 9.2).
//!
//! Como em [`super::participant_handlers`], cada handler autentica a conta,
//! extrai rota, consulta e corpo e delega ao [`ManualPairingService`]. A
//! permissão de gestão e as regras do vínculo são decididas no serviço. A conta
//! é autenticada antes de o corpo ser lido, o instante da operação vem do
//! relógio aqui e as respostas não são armazenáveis em cache.

use axum::{
    Json,
    extract::{Path, Query, State, rejection::JsonRejection, rejection::QueryRejection},
    http::{
        StatusCode,
        header::{CACHE_CONTROL, LOCATION},
    },
    response::IntoResponse,
};
use chrono::{DateTime, SubsecRound, Utc};
use uuid::Uuid;

use crate::{
    api::{error::ApiResult, state::AppState},
    infrastructure::database::PgDatabase,
    modules::{
        identity::api::extractors::AuthenticatedAccount,
        mentorship::{
            api::{
                dto::{
                    AssignPairingRequest, PairingListQuery, PairingListResponse, PairingResponse,
                },
                error::{pairing_body_error, pairing_query_error},
            },
            application::{
                commands::AssignPairing, queries::ListPairings, services::ManualPairingService,
            },
            infrastructure::ProvisionalMentorshipAuthorization,
        },
    },
};

type Service = ManualPairingService<PgDatabase, ProvisionalMentorshipAuthorization>;

/// Monta o serviço sobre o PostgreSQL compartilhado.
///
/// Quando o RBAC existir, só esta função troca a implementação da autorização.
fn service(state: &AppState) -> Service {
    ManualPairingService::new(
        state.pg_database.clone(),
        ProvisionalMentorshipAuthorization::new(state.pg_database.clone()),
    )
}

/// `POST /mentorship/programs/{id}/pairings`: a gestão confirma o par formado
/// por um padrinho e um afilhado inscritos no programa.
///
/// Responde 201 com o vínculo e o cabeçalho `Location` da listagem de
/// pareamentos do programa. A seleção incompleta é 400
/// `pairing_selection_incomplete`; mesmo participante e papéis trocados são 422
/// `invalid_pairing`; programa fora de operação, par repetido, capacidade
/// esgotada e participante inativo são 409 `pairing_conflict`, todos com
/// `details.reason`.
pub(super) async fn assign_pairing(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(program_id): Path<Uuid>,
    body: Result<Json<AssignPairingRequest>, JsonRejection>,
) -> ApiResult<impl IntoResponse> {
    let Json(request) = body.map_err(pairing_body_error)?;
    let pairing = service(&state)
        .assign(AssignPairing {
            actor: account.account_id(),
            program_id,
            mentor_id: request.mentor_id,
            mentee_id: request.mentee_id,
            now: now(),
        })
        .await?;

    let location = format!("/mentorship/programs/{program_id}/pairings");
    Ok((
        StatusCode::CREATED,
        [(CACHE_CONTROL, "no-store".to_owned()), (LOCATION, location)],
        Json(PairingResponse::from(&pairing)),
    ))
}

/// `GET /mentorship/programs/{id}/pairings?status=active|ended`: lista os
/// vínculos do programa. Restrita a quem pode gerir o apadrinhamento.
pub(super) async fn list_pairings(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(program_id): Path<Uuid>,
    filter: Result<Query<PairingListQuery>, QueryRejection>,
) -> ApiResult<impl IntoResponse> {
    let Query(filter) = filter.map_err(pairing_query_error)?;
    let pairings = service(&state)
        .list_pairings(ListPairings {
            actor: account.account_id(),
            program_id,
            status: filter.status.map(Into::into),
        })
        .await?;
    Ok(no_store(Json(PairingListResponse::from(pairings))))
}

/// Instante da operação, na precisão do PostgreSQL (microssegundos).
///
/// O instante vira `starts_at` (`timestamptz`); truncá-lo aqui faz a resposta
/// do pareamento coincidir com o que a listagem devolve depois.
fn now() -> DateTime<Utc> {
    Utc::now().trunc_subsecs(6)
}

fn no_store(body: impl IntoResponse) -> impl IntoResponse {
    ([(CACHE_CONTROL, "no-store")], body)
}
