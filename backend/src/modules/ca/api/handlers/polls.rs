//! Operações HTTP das consultas estudantis de um Centro Acadêmico.
//!
//! Os handlers recebem a identidade institucional e adaptam criação, consulta,
//! votação e encerramento aos casos de uso e às respostas da API.

use std::collections::HashMap;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    api::{
        error::{ApiError, ApiResult},
        state::AppState,
    },
    modules::{
        ca::{
            api::dto::{CreatePollRequest, PollResponse, VotePollRequest, VoteResponse},
            application::{
                commands::{self, ClosePollCommand, CreatePollCommand, VotePollCommand},
                error::PollApplicationError,
                ports::{AcademicCenterRepository, PollAuthorizationPort, PollRepository},
                queries::{self, GetPollQuery, ListPollsQuery},
            },
            domain::entities::{Permission, PollError, PollResults, StudentPoll},
        },
        identity::{
            api::extractors::AuthenticatedInstitutionalIdentity,
            application::services::authentication::AuthenticatedIdentity,
        },
    },
};

pub(super) struct PollViewer {
    represented: bool,
    manager: bool,
}

impl PollViewer {
    pub(super) async fn new(
        state: &AppState,
        identity: &AuthenticatedIdentity,
        center: Uuid,
    ) -> ApiResult<Self> {
        let represented = identity.is_student()
            && state
                .pg_database
                .student_in_represented_courses(center, identity.user_id)
                .await
                .map_err(|_| ApiError::internal_server_error())?;
        let manager = state
            .authorization
            .has_permission(identity.user_id, center, &Permission::CreateStudentPolls)
            .await
            .map_err(|_| ApiError::internal_server_error())?;
        Ok(Self {
            represented,
            manager,
        })
    }

    pub(super) fn can_access(&self, poll: &StudentPoll) -> bool {
        poll.access_audience() == "institution" || self.represented || self.manager
    }

    fn response(&self, poll: &StudentPoll, results: &PollResults) -> PollResponse {
        let mut response = PollResponse::from_entity_and_results(poll, results);
        if poll.results_audience() == "represented_courses" && !self.represented {
            response.hide_results();
        }
        response
    }
}

pub(super) async fn ensure_poll_center(
    state: &AppState,
    ca_id: Uuid,
    institution_id: Uuid,
) -> ApiResult<()> {
    AcademicCenterRepository::find_by_id(&state.pg_database, ca_id)
        .await
        .map_err(|_| ApiError::internal_server_error())?
        .filter(|center| center.institution_id() == institution_id)
        .map(|_| ())
        .ok_or_else(|| map_poll_app_error(PollApplicationError::AcademicCenterNotFound(ca_id)))
}

/// Converte erros da aplicação de consultas em [`ApiError`] com status e código adequados.
fn map_poll_app_error(err: PollApplicationError) -> ApiError {
    match err {
        PollApplicationError::AcademicCenterNotFound(id) => ApiError::new(
            StatusCode::NOT_FOUND,
            "ca_not_found",
            format!("Centro Acadêmico '{id}' não encontrado"),
            None,
        ),
        PollApplicationError::AcademicCenterInactive(id) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "ca_inactive",
            format!("Centro Acadêmico '{id}' encontra-se inativo ou arquivado"),
            None,
        ),
        PollApplicationError::PollNotFound(id) => ApiError::new(
            StatusCode::NOT_FOUND,
            "poll_not_found",
            format!("Consulta estudantil '{id}' não encontrada"),
            None,
        ),
        PollApplicationError::UserNotPermittedInCa { .. } => ApiError::new(
            StatusCode::FORBIDDEN,
            "user_not_permitted_in_ca",
            "Usuário não possui permissão de gestão no Centro Acadêmico",
            None,
        ),
        PollApplicationError::StudentNotEligible { .. } => ApiError::new(
            StatusCode::FORBIDDEN,
            "student_not_eligible",
            "Estudante não é elegível para participar desta consulta",
            None,
        ),
        PollApplicationError::DuplicateVote { .. } => ApiError::new(
            StatusCode::CONFLICT,
            "duplicate_vote",
            "O estudante já registrou seu voto nesta consulta",
            None,
        ),
        PollApplicationError::VotingNotStarted { starts_at } => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "poll_voting_not_started",
            format!(
                "O período de votação desta consulta ainda não começou (início em: {starts_at})"
            ),
            None,
        ),
        PollApplicationError::VotingEnded { ends_at } => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "poll_voting_ended",
            format!("O período de votação desta consulta já terminou (término em: {ends_at})"),
            None,
        ),
        PollApplicationError::PollClosed => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "poll_closed",
            "Esta consulta estudantil encontra-se encerrada",
            None,
        ),
        PollApplicationError::OptionNotFound(id) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "option_not_found",
            format!("Opção de voto '{id}' não pertence a esta consulta"),
            None,
        ),
        PollApplicationError::InvalidPollOptions(msg) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_poll_options",
            format!("Opções de enquete inválidas: {msg}"),
            None,
        ),
        PollApplicationError::InvalidPollDates(msg) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_poll_dates",
            format!("Período de votação inválido: {msg}"),
            None,
        ),
        PollApplicationError::Domain(PollError::EmptyTitle)
        | PollApplicationError::Domain(PollError::TitleTooLong { .. }) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_poll_title",
            "Título da consulta inválido",
            None,
        ),
        PollApplicationError::Domain(PollError::DescriptionTooLong { .. }) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_poll_description",
            "Descrição da consulta excede o limite máximo permitido",
            None,
        ),
        PollApplicationError::Domain(PollError::TooFewOptions { .. })
        | PollApplicationError::Domain(PollError::EmptyOptionTitle)
        | PollApplicationError::Domain(PollError::OptionTitleTooLong { .. })
        | PollApplicationError::Domain(PollError::DuplicateOptionTitles(_)) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_poll_options",
            "Opções de enquete inválidas",
            None,
        ),
        PollApplicationError::Domain(PollError::InvalidPeriod { .. }) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_poll_dates",
            "Período da consulta inválido",
            None,
        ),
        PollApplicationError::Domain(err) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "business_rule_violation",
            err.to_string(),
            None,
        ),
        PollApplicationError::Repository(msg) => {
            tracing::error!(%msg, "Falha de persistência no módulo de consultas");
            ApiError::internal_server_error()
        }
    }
}

/// Cria uma nova consulta estudantil para o Centro Acadêmico especificado.
///
/// `POST /api/v1/academic-centers/{academic_center_id}/polls`
pub(crate) async fn create_poll(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path(academic_center_id): Path<Uuid>,
    Json(payload): Json<CreatePollRequest>,
) -> ApiResult<(StatusCode, Json<PollResponse>)> {
    let identity = identity.into_inner();
    ensure_poll_center(&state, academic_center_id, identity.institution_id).await?;
    let audience = payload.target_audience.as_deref().map(str::trim);
    if !matches!(
        audience,
        None | Some("" | "all_students" | "represented_courses")
    ) {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unsupported_poll_audience",
            "Escolha estudantes da instituição ou dos cursos representados.",
            None,
        ));
    }
    let discussion = payload.discussion_audience.as_deref().map(str::trim);
    if !matches!(
        discussion,
        None | Some("all_students" | "represented_courses")
    ) {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unsupported_discussion_audience",
            "Escolha o público da discussão.",
            None,
        ));
    }
    if [&payload.access_audience, &payload.results_audience]
        .into_iter()
        .any(|audience| {
            audience
                .as_deref()
                .is_some_and(|audience| !matches!(audience, "institution" | "represented_courses"))
        })
    {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unsupported_poll_audience",
            "Escolha a instituição ou os cursos representados para acesso e resultados.",
            None,
        ));
    }
    if payload.vote_modality.as_deref().is_some_and(|value| {
        !matches!(
            value.trim().to_lowercase().as_str(),
            "" | "identified" | "secret"
        )
    }) {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unsupported_poll_modality",
            "Escolha voto identificado ou secreto.",
            None,
        ));
    }

    let starts_at = payload.starts_at.unwrap_or_else(Utc::now);

    let cmd = CreatePollCommand {
        academic_center_id,
        created_by_id: identity.user_id,
        title: payload.title,
        description: payload.description,
        options: payload.options,
        starts_at,
        ends_at: payload.ends_at,
        target_audience: payload.target_audience,
        vote_modality: payload.vote_modality,
        discussion_audience: discussion.map(str::to_owned),
        access_audience: payload.access_audience,
        results_audience: payload.results_audience,
    };

    let poll = commands::execute_create_poll(
        &state.pg_database,
        &state.pg_database,
        &state.pg_database,
        cmd,
    )
    .await
    .map_err(map_poll_app_error)?;

    let vote_counts = HashMap::new();
    let results = poll.tally_results(&vote_counts);
    let response = PollResponse::from_entity_and_results(&poll, &results);

    Ok((StatusCode::CREATED, Json(response)))
}

/// Lista todas as consultas estudantis de um Centro Acadêmico.
///
/// `GET /api/v1/academic-centers/{academic_center_id}/polls`
pub(crate) async fn list_polls(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path(academic_center_id): Path<Uuid>,
) -> ApiResult<impl axum::response::IntoResponse> {
    ensure_poll_center(&state, academic_center_id, identity.0.institution_id).await?;
    let query = ListPollsQuery { academic_center_id };
    let viewer = PollViewer::new(&state, &identity.0, academic_center_id).await?;

    let pairs = queries::execute_list_polls(&state.pg_database, &state.pg_database, query)
        .await
        .map_err(map_poll_app_error)?;

    let responses: Vec<_> = pairs
        .iter()
        .filter(|(poll, _)| viewer.can_access(poll))
        .map(|(poll, results)| viewer.response(poll, results))
        .collect();

    Ok((
        [(axum::http::header::CACHE_CONTROL, "private, no-store")],
        Json(responses),
    ))
}

/// Recupera os detalhes e resultados apurados de uma consulta estudantil.
///
/// `GET /api/v1/academic-centers/{academic_center_id}/polls/{poll_id}`
pub(crate) async fn get_poll(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path((academic_center_id, poll_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<impl axum::response::IntoResponse> {
    let identity = identity.into_inner();
    ensure_poll_center(&state, academic_center_id, identity.institution_id).await?;
    let query = GetPollQuery {
        academic_center_id,
        poll_id,
    };

    let (poll, results) = queries::execute_get_poll(&state.pg_database, &state.pg_database, query)
        .await
        .map_err(map_poll_app_error)?;

    let viewer = PollViewer::new(&state, &identity, academic_center_id).await?;
    if !viewer.can_access(&poll) {
        return Err(map_poll_app_error(PollApplicationError::PollNotFound(
            poll_id,
        )));
    }
    let mut response = viewer.response(&poll, &results);
    response.eligible_to_vote = Some(
        identity.is_student()
            && state
                .pg_database
                .is_student_eligible_to_vote(identity.user_id, &poll)
                .await
                .map_err(map_poll_app_error)?,
    );
    response.has_voted = Some(
        state
            .pg_database
            .has_user_voted(poll_id, identity.user_id)
            .await
            .map_err(|_| ApiError::internal_server_error())?,
    );
    Ok((
        [(axum::http::header::CACHE_CONTROL, "private, no-store")],
        Json(response),
    ))
}

/// Registra o voto de um estudante em uma consulta estudantil.
///
/// `POST /api/v1/academic-centers/{academic_center_id}/polls/{poll_id}/votes`
pub(crate) async fn vote_poll(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path((academic_center_id, poll_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<VotePollRequest>,
) -> ApiResult<(StatusCode, Json<VoteResponse>)> {
    let identity = identity.into_inner();
    ensure_poll_center(&state, academic_center_id, identity.institution_id).await?;

    if !identity.is_student() {
        return Err(map_poll_app_error(
            PollApplicationError::StudentNotEligible {
                user_id: identity.user_id,
                poll_id,
            },
        ));
    }
    let cmd = VotePollCommand {
        academic_center_id,
        poll_id,
        option_id: payload.option_id,
        user_id: identity.user_id,
        voted_at: Utc::now(),
    };
    let poll = PollRepository::find_by_id(&state.pg_database, poll_id)
        .await
        .map_err(PollApplicationError::from)
        .map_err(map_poll_app_error)?
        .filter(|poll| poll.academic_center_id() == academic_center_id)
        .ok_or_else(|| map_poll_app_error(PollApplicationError::PollNotFound(poll_id)))?;
    if !PollViewer::new(&state, &identity, academic_center_id)
        .await?
        .can_access(&poll)
    {
        return Err(map_poll_app_error(PollApplicationError::PollNotFound(
            poll_id,
        )));
    }

    let vote = commands::execute_vote_poll(
        &state.pg_database,
        &state.pg_database,
        &state.pg_database,
        cmd,
    )
    .await
    .map_err(map_poll_app_error)?;

    let mut response = VoteResponse::from(&vote);
    if poll.vote_modality() == "secret" {
        response.option_id = None;
        response.user_id = None;
    }
    Ok((StatusCode::CREATED, Json(response)))
}

/// Encerra antecipadamente uma consulta estudantil.
///
/// `POST /api/v1/academic-centers/{academic_center_id}/polls/{poll_id}/close`
pub(crate) async fn close_poll(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path((academic_center_id, poll_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<PollResponse>> {
    let identity = identity.into_inner();
    ensure_poll_center(&state, academic_center_id, identity.institution_id).await?;

    let cmd = ClosePollCommand {
        academic_center_id,
        poll_id,
        closed_by_id: identity.user_id,
        closed_at: Utc::now(),
    };
    let viewer = PollViewer::new(&state, &identity, academic_center_id).await?;

    let closed_poll = commands::execute_close_poll(
        &state.pg_database,
        &state.pg_database,
        &state.pg_database,
        cmd,
    )
    .await
    .map_err(map_poll_app_error)?;

    let vote_counts = state
        .pg_database
        .count_votes_by_option(poll_id)
        .await
        .map_err(|e| {
            tracing::error!(%e, "Falha ao apurar votos após encerramento");
            ApiError::internal_server_error()
        })?;

    let results = closed_poll.tally_results(&vote_counts);
    let response = viewer.response(&closed_poll, &results);

    Ok(Json(response))
}
