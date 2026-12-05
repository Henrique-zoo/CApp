//! Entrada HTTP para criação e edição no ciclo editorial de notícias.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    api::{error::ApiError, extractors::ApiJson, state::AppState},
    modules::{
        identity::api::extractors::{AuthenticatedAccount, AuthenticatedInstitutionalIdentity},
        news::{
            api::{dto::NewsArticleResponseDto, handlers},
            application::commands::{CreateNewsArticleCommand, NewNewsStatus},
        },
    },
};

/// Corpo de criação de uma notícia, com destino editorial opcional.
#[derive(Deserialize)]
pub(super) struct CreateNews {
    /// CA selecionado no formulário.
    ca_id: Uuid,
    /// Título visível da notícia.
    title: String,
    /// Conteúdo textual da notícia.
    body: String,
    /// Pede publicação imediata, sujeita à autorização.
    #[serde(default)]
    publish_directly: bool,
    /// Envia a proposta para homologação ao criar a notícia.
    #[serde(default)]
    submit_for_review: bool,
}

#[derive(Deserialize)]
pub(super) struct EditNews {
    title: String,
    body: String,
}

/// Registra uma notícia para a instituição da conta autenticada.
///
/// Responde com 201 e o estado gravado. Recusa um pedido que combine
/// homologação e publicação imediata ou uma criação não autorizada.
pub(super) async fn create(
    State(state): State<AppState>,
    account: AuthenticatedInstitutionalIdentity,
    ApiJson(body): ApiJson<CreateNews>,
) -> Response {
    let destination = match (body.publish_directly, body.submit_for_review) {
        (true, false) => NewNewsStatus::Published,
        (false, true) => NewNewsStatus::PendingReview,
        (false, false) => NewNewsStatus::Draft,
        (true, true) => {
            return ApiError::new(
                StatusCode::BAD_REQUEST,
                "invalid_news_destination",
                "Escolha entre publicar a notícia e enviá-la para homologação.",
                None,
            )
            .into_response();
        }
    };

    let account = account.into_inner();
    let command = CreateNewsArticleCommand {
        author_id: account.user_id,
        institution_id: account.institution_id,
        ca_id: body.ca_id,
        title: body.title,
        body: body.body,
        destination,
    };

    match state.news_service().create(command).await {
        Ok(article) => (
            StatusCode::CREATED,
            Json(NewsArticleResponseDto::from(article)),
        )
            .into_response(),
        Err(error) => handlers::map_app_error(error).into_response(),
    }
}

pub(super) async fn edit(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(news_id): Path<Uuid>,
    Json(body): Json<EditNews>,
) -> Response {
    match state
        .news_service()
        .edit(news_id, account.account_id(), body.title, body.body)
        .await
    {
        Ok(article) => Json(NewsArticleResponseDto::from(article)).into_response(),
        Err(error) => handlers::map_app_error(error).into_response(),
    }
}
