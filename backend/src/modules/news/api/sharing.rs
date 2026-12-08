//! Compartilhamento de uma revisão publicada entre CAs da mesma instituição.

use axum::{
    Json,
    extract::{Path, State},
    http::{StatusCode, header::CACHE_CONTROL},
    response::IntoResponse,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    api::{
        error::{ApiError, ApiResult},
        state::AppState,
    },
    modules::{
        ca::domain::entities::Permission,
        identity::api::extractors::AuthenticatedInstitutionalIdentity, news::domain::NewsShare,
    },
};

#[derive(Deserialize)]
pub(super) struct ShareRequest {
    target_ca_id: Uuid,
    revision: i32,
}

#[derive(Serialize, sqlx::FromRow)]
struct PendingShare {
    id: Uuid,
    revision: i32,
    source: String,
    title: String,
    body: String,
}

#[derive(Deserialize)]
pub(super) struct ShareDecision {
    revision: i32,
    approved: bool,
}

async fn check_center(
    state: &AppState,
    identity: &AuthenticatedInstitutionalIdentity,
    center: Uuid,
) -> ApiResult<()> {
    if !state
        .news_authorization
        .can_create_news(identity.0.user_id, identity.0.institution_id, center, false)
        .await
        .map_err(|_| ApiError::internal_server_error())?
    {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "ca_not_found",
            "Centro Acadêmico indisponível.",
            None,
        ));
    }
    Ok(())
}

async fn require_share_permission(
    state: &AppState,
    identity: &AuthenticatedInstitutionalIdentity,
    center: Uuid,
) -> ApiResult<()> {
    check_center(state, identity, center).await?;
    if !state
        .authorization
        .has_permission(identity.0.user_id, center, &Permission::ShareNews)
        .await
        .map_err(|_| ApiError::internal_server_error())?
    {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "news_share_forbidden",
            "Sua conta não pode gerenciar compartilhamentos neste CA.",
            None,
        ));
    }
    Ok(())
}

fn stale_share() -> ApiError {
    ApiError::new(
        StatusCode::CONFLICT,
        "news_share_conflict",
        "A revisão mudou ou o compartilhamento já foi processado. Atualize a lista.",
        None,
    )
}

pub(super) async fn propose(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path(news_id): Path<Uuid>,
    Json(request): Json<ShareRequest>,
) -> ApiResult<impl IntoResponse> {
    let article = state
        .news_service()
        .get_published_news_detail(news_id)
        .await
        .map_err(|err| match err {
            crate::modules::news::application::NewsApplicationError::NotFound(_) => ApiError::new(
                StatusCode::NOT_FOUND,
                "news_not_found",
                "Notícia indisponível.",
                None,
            ),
            _ => ApiError::internal_server_error(),
        })?;
    require_share_permission(&state, &identity, article.ca_id).await?;
    check_center(&state, &identity, request.target_ca_id).await?;
    if article.revision != request.revision {
        return Err(stale_share());
    }
    let share = NewsShare::propose(
        &article,
        request.target_ca_id,
        identity.0.user_id,
        Utc::now(),
    )
    .map_err(|err| {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_news_share",
            err.to_string(),
            None,
        )
    })?;
    let written = sqlx::query(
        "INSERT INTO news_share (id, news_id, target_ca_id, shared_revision, requested_by, requested_at)
         SELECT $1, a.id, $3, a.revision, $5, $6 FROM news_article a
         WHERE a.id = $2 AND a.revision = $4 AND a.status = 'published'
         ON CONFLICT (news_id, target_ca_id) DO UPDATE SET
             shared_revision = EXCLUDED.shared_revision, status = 'pending',
             requested_by = EXCLUDED.requested_by, requested_at = EXCLUDED.requested_at,
             decided_by = NULL, decided_at = NULL
         WHERE news_share.shared_revision < EXCLUDED.shared_revision",
    )
    .bind(share.id())
    .bind(share.news_id())
    .bind(share.target_ca_id())
    .bind(share.shared_revision())
    .bind(share.requested_by())
    .bind(share.requested_at())
    .execute(&state.pg_database.pool)
    .await.map_err(|_| ApiError::internal_server_error())?;
    if written.rows_affected() == 0 {
        return Err(stale_share());
    }
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn pending(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path(center): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    require_share_permission(&state, &identity, center).await?;
    let pending = sqlx::query_as::<_, PendingShare>(
        "SELECT s.id, a.revision, source.name AS source, a.title, a.body
         FROM news_share s JOIN news_article a ON a.id = s.news_id
         JOIN academic_center source ON source.id = a.ca_id
         WHERE s.target_ca_id = $1 AND s.status = 'pending'
           AND a.status = 'published' AND a.revision = s.shared_revision
           AND source.status = 'active' AND source.institution_id = $2
         ORDER BY s.requested_at DESC, s.id",
    )
    .bind(center)
    .bind(identity.0.institution_id)
    .fetch_all(&state.pg_database.pool)
    .await
    .map_err(|_| ApiError::internal_server_error())?;
    Ok(([(CACHE_CONTROL, "private, no-store")], Json(pending)))
}

pub(super) async fn decide(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path((center, share)): Path<(Uuid, Uuid)>,
    Json(decision): Json<ShareDecision>,
) -> ApiResult<impl IntoResponse> {
    require_share_permission(&state, &identity, center).await?;
    let updated = sqlx::query(
        "UPDATE news_share s SET status = $4::news_share_status,
             decided_by = $5, decided_at = GREATEST(now(), s.requested_at)
         FROM news_article a JOIN academic_center source ON source.id = a.ca_id
         WHERE s.id = $1 AND s.target_ca_id = $2 AND s.shared_revision = $3
           AND s.status = 'pending' AND a.id = s.news_id
           AND a.revision = s.shared_revision AND a.status = 'published'
           AND source.institution_id = $6 AND source.status = 'active'",
    )
    .bind(share)
    .bind(center)
    .bind(decision.revision)
    .bind(if decision.approved {
        "accepted"
    } else {
        "rejected"
    })
    .bind(identity.0.user_id)
    .bind(identity.0.institution_id)
    .execute(&state.pg_database.pool)
    .await
    .map_err(|_| ApiError::internal_server_error())?;
    if updated.rows_affected() == 0 {
        return Err(stale_share());
    }
    Ok(StatusCode::NO_CONTENT)
}
