//! Rotas HTTP da configuração do programa de apadrinhamento (§ 9.4).
//!
//! [`dto`] define os contratos JSON, [`handlers`] adapta as requisições ao
//! [`ProgramConfigurationService`](super::application::services::ProgramConfigurationService)
//! e `error` traduz as recusas para o envelope `ApiError`.
//!
//! # Rotas
//!
//! | Método e caminho | Comportamento |
//! | --- | --- |
//! | `POST /ca/{ca_id}/mentorship/programs` | Cria o programa em rascunho (201). |
//! | `GET /mentorship/programs/{id}/configuration` | Lê configuração e estado. |
//! | `PUT /mentorship/programs/{id}/configuration` | Substitui a configuração e informa o efeito. |
//! | `POST /mentorship/programs/{id}/open` | Abre um programa em rascunho. |
//! | `POST /mentorship/programs/{id}/close` | Encerra um programa aberto. |
//!
//! Todas exigem conta autenticada e a permissão "Gerenciar o apadrinhamento",
//! hoje decidida pela regra provisória (criador do programa ou do CA), que não
//! é RBAC. Recusas: 401 sem credencial, 403 sem permissão, 404 para programa
//! ou CA inexistente, 400 para configuração inválida, 409 para transição
//! incompatível com o estado e 422 para estratégia ainda não habilitada.

use std::time::Duration;

use axum::{
    BoxError, Router,
    error_handling::HandleErrorLayer,
    extract::DefaultBodyLimit,
    routing::{get, post},
};
use tower::{ServiceBuilder, timeout::TimeoutLayer};

use crate::api::{error::ApiError, state::AppState};

pub mod dto;
mod error;
pub mod handlers;

/// Limite do corpo de configuração; o contrato tem poucos campos curtos.
const MAX_CONFIGURATION_BYTES: usize = 16 * 1024;

const JSON_REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// Agrupa as rotas autenticadas de configuração, abertura e encerramento.
///
/// O router raiz aplica App Check ao grupo; cada handler confere a identidade
/// Firebase e, no serviço, a permissão de gestão. Construir não acessa o banco.
pub fn protected_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/ca/{ca_id}/mentorship/programs",
            post(handlers::create_program),
        )
        .route(
            "/mentorship/programs/{id}/configuration",
            get(handlers::read_configuration).put(handlers::configure_program),
        )
        .route(
            "/mentorship/programs/{id}/open",
            post(handlers::open_program),
        )
        .route(
            "/mentorship/programs/{id}/close",
            post(handlers::close_program),
        )
        .layer(DefaultBodyLimit::max(MAX_CONFIGURATION_BYTES))
        .route_layer(
            ServiceBuilder::new()
                .layer(HandleErrorLayer::new(|_: BoxError| async {
                    ApiError::service_unavailable()
                }))
                .layer(TimeoutLayer::new(JSON_REQUEST_TIMEOUT)),
        )
}
