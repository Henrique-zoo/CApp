//! Rotas de prestação de contas do CA ativo.

use crate::{api::state::AppState, modules::materials::application::services::MAX_PDF_BYTES};
use axum::{Router, extract::DefaultBodyLimit, routing::get};

pub mod dto;
pub mod handlers;

/// Rotas que recebem identidade e App Check da instalação.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/academic-centers/{id}/financial-entries",
            get(handlers::list).post(handlers::publish),
        )
        .route(
            "/academic-centers/{id}/financial-entries/{entry}/document",
            get(handlers::document),
        )
        .layer(DefaultBodyLimit::max(MAX_PDF_BYTES + 16 * 1024))
}
