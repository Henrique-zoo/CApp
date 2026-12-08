//! Discussão de propostas independente da janela de votação.

use axum::{
    Json,
    extract::{Path, State},
    http::{StatusCode, header::CACHE_CONTROL},
    response::IntoResponse,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    api::{
        error::{ApiError, ApiResult},
        state::AppState,
    },
    modules::{
        ca::application::ports::PollRepository,
        identity::api::extractors::AuthenticatedInstitutionalIdentity,
    },
};

use super::polls::{PollViewer, ensure_poll_center};

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
struct DiscussionMessage {
    id: Uuid,
    author: String,
    body: String,
    created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub(crate) struct DiscussionDraft {
    body: String,
}

async fn authorize(
    state: &AppState,
    identity: &AuthenticatedInstitutionalIdentity,
    center: Uuid,
    poll: Uuid,
) -> ApiResult<()> {
    ensure_poll_center(state, center, identity.0.institution_id).await?;
    let poll = PollRepository::find_by_id(&state.pg_database, poll)
        .await
        .map_err(|_| ApiError::internal_server_error())?
        .filter(|poll| poll.academic_center_id() == center && poll.discussion_audience().is_some())
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "discussion_not_found",
                "Discussão indisponível nesta consulta.",
                None,
            )
        })?;
    let can_open = PollViewer::new(state, &identity.0, center)
        .await?
        .can_access(&poll);
    let allowed = can_open
        && identity.0.is_student()
        && match poll.discussion_audience() {
            Some("all_students") => true,
            Some("represented_courses") => state
                .pg_database
                .student_in_represented_courses(center, identity.0.user_id)
                .await
                .map_err(|_| ApiError::internal_server_error())?,
            _ => false,
        };
    if !allowed {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "discussion_forbidden",
            "Seu vínculo acadêmico está fora do público da discussão.",
            None,
        ));
    }
    Ok(())
}

pub(crate) async fn list_discussion(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path((center, poll)): Path<(Uuid, Uuid)>,
) -> ApiResult<impl IntoResponse> {
    authorize(&state, &identity, center, poll).await?;
    let messages = sqlx::query_as::<_, DiscussionMessage>(
        "SELECT m.id, COALESCE(u.nickname, 'Estudante') AS author, m.body, m.created_at
         FROM student_poll_message m JOIN app_user u ON u.id = m.author_id
         WHERE m.poll_id = $1 ORDER BY m.created_at DESC, m.id LIMIT 100",
    )
    .bind(poll)
    .fetch_all(&state.pg_database.pool)
    .await
    .map_err(|_| ApiError::internal_server_error())?;
    Ok(([(CACHE_CONTROL, "private, no-store")], Json(messages)))
}

pub(crate) async fn post_discussion_message(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path((center, poll)): Path<(Uuid, Uuid)>,
    Json(draft): Json<DiscussionDraft>,
) -> ApiResult<StatusCode> {
    authorize(&state, &identity, center, poll).await?;
    let body = draft.body.trim();
    if !(1..=1000).contains(&body.chars().count()) {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_discussion_message",
            "Informe uma mensagem de até mil caracteres.",
            None,
        ));
    }
    sqlx::query("INSERT INTO student_poll_message (poll_id, author_id, body) VALUES ($1, $2, $3)")
        .bind(poll)
        .bind(identity.0.user_id)
        .bind(body)
        .execute(&state.pg_database.pool)
        .await
        .map_err(|_| ApiError::internal_server_error())?;
    Ok(StatusCode::CREATED)
}
