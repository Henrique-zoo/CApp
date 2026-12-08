//! Handlers HTTP da inscrição e do gerenciamento de participantes (§ 9.1).
//!
//! Como em [`super::handlers`], cada handler autentica a conta, extrai rota,
//! consulta e corpo e delega ao [`ParticipantEnrollmentService`]. Elegibilidade,
//! permissão e regras do programa são decididas no serviço. A conta é
//! autenticada antes de o corpo ser lido, o instante da operação vem do relógio
//! aqui (o serviço não o consulta) e as respostas não são armazenáveis em cache.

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
        identity::api::extractors::{AuthenticatedAccount, AuthenticatedInstitutionalIdentity},
        mentorship::{
            api::{
                dto::{
                    EnrollmentRequest, OpenProgramListResponse, ParticipantListQuery,
                    ParticipantListResponse, ParticipantResponse,
                },
                error,
            },
            application::{
                commands::{EnrollParticipant, LeaveProgram, RemoveParticipant},
                queries::{GetOwnParticipation, ListOpenPrograms, ListParticipants},
                services::ParticipantEnrollmentService,
            },
            infrastructure::{AcademicCenterMentorshipAuthorization, VerifiedCourseLookup},
        },
    },
};

type Service = ParticipantEnrollmentService<
    PgDatabase,
    PgDatabase,
    VerifiedCourseLookup,
    AcademicCenterMentorshipAuthorization,
>;

/// Monta o serviço sobre o PostgreSQL compartilhado.
///
/// Injeta a autorização da gestão do CA e a origem do curso confirmado.
fn service(state: &AppState) -> Service {
    ParticipantEnrollmentService::new(
        state.pg_database.clone(),
        state.pg_database.clone(),
        VerifiedCourseLookup::new(state.pg_database.clone()),
        AcademicCenterMentorshipAuthorization::new(state.pg_database.clone()),
    )
}

/// `GET /ca/{ca_id}/mentorship/programs/open`: programas do CA que aceitam
/// inscrição agora.
///
/// Exige curso verificado na instituição do CA; sem ele, 403
/// `mentorship_not_eligible` com `details.reason = not_verified_student`.
pub(super) async fn list_open_programs(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(ca_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let programs = service(&state)
        .list_open_programs(ListOpenPrograms {
            actor: account.account_id(),
            ca_id,
            now: now(),
        })
        .await?;
    Ok(no_store(Json(OpenProgramListResponse::from(
        programs.as_slice(),
    ))))
}

/// Entrega resumos de programas anteriores a contas da instituição do CA.
pub(super) async fn list_program_history(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path(ca_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let programs = service(&state)
        .list_program_history(ca_id, identity.into_inner().institution_id, now())
        .await?;
    Ok(no_store(Json(OpenProgramListResponse::from(
        programs.as_slice(),
    ))))
}

/// `POST /mentorship/programs/{id}/participants`: inscreve a conta no programa
/// com o papel declarado.
///
/// Responde 201 com a inscrição e o cabeçalho `Location` de `participants/me`.
/// O papel não pode ser corrigido depois da inscrição.
pub(super) async fn enroll(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(program_id): Path<Uuid>,
    body: Result<Json<EnrollmentRequest>, JsonRejection>,
) -> ApiResult<impl IntoResponse> {
    let Json(request) = body.map_err(error::enrollment_body_error)?;
    let participant = service(&state)
        .enroll(EnrollParticipant {
            actor: account.account_id(),
            program_id,
            role: request.role.into(),
            now: now(),
        })
        .await?;

    let location = format!("/mentorship/programs/{program_id}/participants/me");
    Ok((
        StatusCode::CREATED,
        [(CACHE_CONTROL, "no-store".to_owned()), (LOCATION, location)],
        Json(ParticipantResponse::from(&participant)),
    ))
}

/// `GET /mentorship/programs/{id}/participants/me`: a inscrição da própria
/// conta, de qualquer situação. 404 `participant_not_found` se não inscrita.
pub(super) async fn read_own_participation(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(program_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let participant = service(&state)
        .get_own_participation(GetOwnParticipation {
            actor: account.account_id(),
            program_id,
        })
        .await?;
    Ok(no_store(Json(ParticipantResponse::from(&participant))))
}

/// `DELETE /mentorship/programs/{id}/participants/me`: a conta sai do programa.
///
/// Responde 200 com a inscrição já inativa, que permanece como histórico.
/// Vínculos vigentes não são encerrados por esta operação.
pub(super) async fn leave_program(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(program_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let participant = service(&state)
        .leave(LeaveProgram {
            actor: account.account_id(),
            program_id,
            now: now(),
        })
        .await?;
    Ok(no_store(Json(ParticipantResponse::from(&participant))))
}

/// `GET /mentorship/programs/{id}/participants?role=&status=`: lista os
/// participantes do programa. Restrita a quem pode gerir o apadrinhamento.
pub(super) async fn list_participants(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(program_id): Path<Uuid>,
    filter: Result<Query<ParticipantListQuery>, QueryRejection>,
) -> ApiResult<impl IntoResponse> {
    let Query(filter) = filter.map_err(error::participant_query_error)?;
    let participants = service(&state)
        .list_participants(ListParticipants {
            actor: account.account_id(),
            program_id,
            role: filter.role.map(Into::into),
            status: filter.status.map(Into::into),
        })
        .await?;
    Ok(no_store(Json(ParticipantListResponse::from(participants))))
}

/// `DELETE /mentorship/programs/{id}/participants/{participant_id}`: o gestor
/// retira um participante. Responde 200 com a inscrição já inativa.
pub(super) async fn remove_participant(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path((program_id, participant_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<impl IntoResponse> {
    let participant = service(&state)
        .remove(RemoveParticipant {
            actor: account.account_id(),
            program_id,
            participant_id,
            now: now(),
        })
        .await?;
    Ok(no_store(Json(ParticipantResponse::from(&participant))))
}

/// Instante da operação, na precisão do PostgreSQL (microssegundos).
///
/// O instante é gravado como `timestamptz`; truncá-lo aqui faz a resposta da
/// inscrição ou da saída coincidir com o que uma leitura posterior devolve.
fn now() -> DateTime<Utc> {
    Utc::now().trunc_subsecs(6)
}

fn no_store(body: impl IntoResponse) -> impl IntoResponse {
    ([(CACHE_CONTROL, "no-store")], body)
}
