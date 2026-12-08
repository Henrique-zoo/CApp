//! Camada HTTP do módulo de notícias.
//!
//! [`dto`] define os contratos de entrada e saída; [`handlers`] adapta
//! as requisições aos casos de uso da camada de aplicação.

pub mod dto;
mod editing;
pub mod handlers;
mod sharing;

use axum::{
    Router,
    routing::{get, patch, post},
};

use crate::api::state::AppState;

/// Cria e configura o router Axum com todos os endpoints do módulo de notícias.
///
/// Rotas registradas:
/// - `POST /news`: cria um rascunho, envia uma proposta ou publica diretamente.
/// - `GET /news`: lista notícias publicadas do Centro Acadêmico ativo (`?ca_id={ca_id}`).
/// - `PATCH /news/{id}/publish`: homologa e publica o artigo.
/// - `PATCH /news/{id}/archive`: arquiva o artigo.
/// - `PATCH /news/{id}/submit-for-review`: submete o artigo para revisão da gestão.
/// - `GET /news/{id}`: consulta os detalhes de uma notícia publicada.
pub fn news_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/news",
            get(handlers::list_published_news_handler).post(editing::create),
        )
        .route("/news/{id}/publish", patch(handlers::publish_news_handler))
        .route("/news/{id}/review", post(handlers::review))
        .route("/news/{id}/shares", post(sharing::propose))
        .route("/academic-centers/{id}/news-shares", get(sharing::pending))
        .route(
            "/academic-centers/{id}/news-shares/{share_id}",
            post(sharing::decide),
        )
        .route("/news/{id}/archive", patch(handlers::archive_news_handler))
        .route(
            "/news/{id}/submit-for-review",
            patch(handlers::submit_for_review_handler),
        )
        .route(
            "/news/{id}",
            get(handlers::get_news_by_id_handler).put(editing::edit),
        )
}
