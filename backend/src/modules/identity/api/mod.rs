//! Fronteira HTTP da conta interna e da verificação institucional.
//!
//! `POST /auth/institutional/verify` recebe o ID token Firebase e o access token
//! Microsoft. É a entrada para provisionar a conta e renovar a confirmação.
//! O handler entrega as credenciais à aplicação e devolve a conta, a evidência
//! e, durante o cadastro, uma sugestão de e-mail obtida do Graph.
//!
//! `GET /auth/session` recupera conta e verificação persistidas para restaurar
//! a sessão. `PUT /users/me/profile` registra os complementos do cadastro.
//! A credencial por e-mail e senha, quando vinculada, pertence ao Firebase.
//!
//! Os extratores diferenciam credencial Bearer, conta provisionada e identidade
//! com evidência institucional vigente. Exigir evidência antes de uma
//! verificação bloquearia tanto o primeiro acesso quanto a renovação. O
//! roteador global aplica o App Check antes de qualquer um desses fluxos.

use axum::{
    Router,
    routing::{get, post, put},
};
pub use extractor::{AuthExtractionError, AuthenticatedUser};

use crate::api::{
    state::AppState,
    timeout::{JSON_REQUEST_TIMEOUT, with_json_timeout},
};
mod dto;
pub mod error;
pub mod extractors;
mod handlers;
/// Constrói as rotas de identidade, ainda dependentes do estado.
///
/// # Rotas
///
/// - `POST /auth/institutional/verify`: provisiona a conta e registra ou
///   reaproveita a confirmação institucional.
/// - `GET /auth/session`: restaura a conta e a confirmação persistida.
/// - `PUT /users/me/profile`: conclui ou complementa o perfil da conta.
///
/// # Retorno
///
/// Router que deve receber [`AppState`] antes de atender requisições. Sua construção
/// não consulta o banco ou os provedores. O grupo tem 15 segundos para extrair
/// os argumentos e produzir a resposta. Ao exceder o prazo, retorna
/// `503 service_unavailable`. Operações de escrita já concluídas são preservadas.
pub fn router() -> Router<AppState> {
    let routes = Router::new()
        .route("/auth/session", get(handlers::restore_session))
        .route("/users/me/profile", put(handlers::complete_profile))
        .route(
            "/auth/institutional/verify",
            post(handlers::verify_institutional),
        );

    with_json_timeout(routes, JSON_REQUEST_TIMEOUT)
}
pub mod extractor;
#[cfg(test)]
mod tests;
