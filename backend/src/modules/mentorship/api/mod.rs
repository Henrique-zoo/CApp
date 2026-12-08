//! Rotas HTTP do apadrinhamento: configuração do programa (§ 9.4), inscrição e
//! gerenciamento de participantes (§ 9.1) e pareamento manual (§ 9.2).
//!
//! [`dto`] define os contratos JSON, [`handlers`] adapta as requisições ao
//! [`ProgramConfigurationService`](super::application::services::ProgramConfigurationService),
//! `participant_handlers` ao
//! [`ParticipantEnrollmentService`](super::application::services::ParticipantEnrollmentService)
//! e `pairing_handlers` ao
//! [`ManualPairingService`](super::application::services::ManualPairingService).
//! `error` traduz as recusas para o envelope `ApiError`.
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
//! | `GET /ca/{ca_id}/mentorship/programs/open` | Programas do CA que aceitam inscrição agora (estudante verificado). |
//! | `POST /mentorship/programs/{id}/participants` | Inscreve a conta com o papel declarado (201 e `Location`). |
//! | `GET /mentorship/programs/{id}/participants/me` | Inscrição da própria conta (404 se não inscrita). |
//! | `DELETE /mentorship/programs/{id}/participants/me` | A conta sai do programa (200 com a inscrição inativa). |
//! | `GET /mentorship/programs/{id}/participants?role=&status=` | Lista os participantes (gestor). |
//! | `DELETE /mentorship/programs/{id}/participants/{participant_id}` | Gestor retira um participante (200 com a inscrição inativa). |
//! | `POST /mentorship/programs/{id}/pairings` | Gestor confirma o par de padrinho e afilhado (201 e `Location`). |
//! | `GET /mentorship/programs/{id}/pairings?status=` | Lista os pareamentos do programa (gestor). |
//!
//! Todas exigem conta autenticada. Configuração, abertura, encerramento,
//! listagem e remoção de participantes e pareamento exigem a permissão "Gerenciar o
//! apadrinhamento" na gestão vigente do CA. As demais dependem da elegibilidade
//! estudantil da conta. Recusas: 401 sem credencial, 403 sem permissão
//! (`mentorship_forbidden`) ou sem elegibilidade (`mentorship_not_eligible`, com
//! `details.reason` `not_verified_student` ou `course_not_allowed`), 404 para
//! programa, CA ou participante inexistente, 400 para corpo, papel ou filtro
//! inválido, 409 para transição incompatível com o estado (`invalid_program_state`,
//! `enrollment_closed`, `already_enrolled`, `invalid_participant_state`) e 422
//! para estratégia ainda não habilitada.
//!
//! O pareamento recusa com: 400 `pairing_selection_incomplete` (falta padrinho
//! ou afilhado) e `invalid_pairing_request` (corpo malformado) ou
//! `invalid_pairing_filter`; 404 `participant_not_found` para inscrição fora do
//! programa; 409 `pairing_conflict` (programa fora de operação, par repetido,
//! capacidade esgotada ou participante inativo) e 422 `invalid_pairing` (mesmo
//! participante ou papéis incompatíveis), ambos com `details.reason`.

use std::time::Duration;

use axum::{
    BoxError, Router,
    error_handling::HandleErrorLayer,
    extract::DefaultBodyLimit,
    routing::{delete, get, post},
};
use tower::{ServiceBuilder, timeout::TimeoutLayer};

use crate::api::{error::ApiError, state::AppState};

pub mod dto;
mod error;
pub mod handlers;
mod pairing_handlers;
mod participant_handlers;

/// Limite do corpo de configuração e de inscrição; os contratos têm poucos campos curtos.
const MAX_CONFIGURATION_BYTES: usize = 16 * 1024;

const JSON_REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// Agrupa as rotas autenticadas de configuração, abertura, encerramento e
/// participantes do programa.
///
/// O router raiz aplica App Check ao grupo; cada handler confere a identidade
/// Firebase e, no serviço, a permissão de gestão. Construir não acessa o banco.
pub fn protected_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/ca/{ca_id}/mentorship/programs",
            get(handlers::list_programs).post(handlers::create_program),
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
        .route(
            "/ca/{ca_id}/mentorship/programs/open",
            get(participant_handlers::list_open_programs),
        )
        .route(
            "/ca/{ca_id}/mentorship/programs/history",
            get(participant_handlers::list_program_history),
        )
        .route(
            "/mentorship/programs/{id}/participants",
            get(participant_handlers::list_participants).post(participant_handlers::enroll),
        )
        // `me` é segmento estático e prevalece sobre `{participant_id}`.
        .route(
            "/mentorship/programs/{id}/participants/me",
            get(participant_handlers::read_own_participation)
                .delete(participant_handlers::leave_program),
        )
        .route(
            "/mentorship/programs/{id}/participants/{participant_id}",
            delete(participant_handlers::remove_participant),
        )
        .route(
            "/mentorship/programs/{id}/pairings",
            get(pairing_handlers::list_pairings).post(pairing_handlers::assign_pairing),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// O roteador recusa caminhos conflitantes ao ser montado; construir as rotas
    /// confirma que `participants/me` convive com `participants/{participant_id}`.
    #[test]
    fn routes_build_without_path_conflicts() {
        let _ = protected_routes();
    }
}
