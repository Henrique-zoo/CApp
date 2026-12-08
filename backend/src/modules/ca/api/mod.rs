//! Camada HTTP do módulo de Centros Acadêmicos.
//!
//! [`dto`] contém os contratos de entrada e saída JSON;
//! [`handlers`] adapta as requisições aos casos de uso de catálogo, mandatos
//! e consultas estudantis.

use axum::{
    Router,
    routing::{delete, get, post},
};

use crate::api::state::AppState;

pub mod dto;
mod error;
pub mod handlers;

/// Monta o grupo de rotas para catálogo, cadastro, mandatos e enquetes.
///
/// Os endpoints `creation-options` e `creation-members` alimentam o formulário.
/// `POST /academic-centers` registra o CA e a composição inicial juntos. Os
/// cargos personalizados enviados nesse endpoint pertencem ao CA criado.
///
/// As rotas individuais recebem o identificador do CA no caminho. O router
/// global fornece [`AppState`] e aplica o App Check. Cada handler adota o
/// extrator de conta ou identidade institucional adequado à operação.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/academic-centers/creation-options",
            get(handlers::creation_options),
        )
        .route(
            "/academic-centers/creation-members",
            get(handlers::find_initial_members),
        )
        .route(
            "/academic-centers",
            get(handlers::list_academic_centers).post(handlers::create_academic_center),
        )
        .route(
            "/academic-centers/{id}",
            get(handlers::get_active_academic_center),
        )
        .route(
            "/academic-centers/{id}/mandates",
            post(handlers::configure_initial_mandate).get(handlers::list_mandates),
        )
        .route(
            "/academic-centers/{id}/mandates/current",
            get(handlers::get_current_mandate),
        )
        .route(
            "/academic-centers/{id}/mandates/management-options",
            get(handlers::management_options),
        )
        .route("/academic-centers/{id}/roles", post(handlers::create_role))
        .route(
            "/academic-centers/{id}/roles/{role_id}",
            delete(handlers::archive_role).patch(handlers::update_role_capacity),
        )
        .route(
            "/academic-centers/{id}/mandates/history",
            get(handlers::get_mandates_history),
        )
        .route(
            "/academic-centers/{id}/mandates/conclude",
            post(handlers::conclude_active_mandate),
        )
        .route(
            "/academic-centers/{id}/mandates/transition",
            post(handlers::transition_mandate),
        )
        .route(
            "/academic-centers/{id}/mandates/{mandate_id}",
            get(handlers::get_mandate_by_id),
        )
        .route(
            "/academic-centers/{id}/mandates/{mandate_id}/members",
            post(handlers::add_mandate_member),
        )
        .route(
            "/academic-centers/{id}/mandates/{mandate_id}/members/{member_id}/disaffiliate",
            post(handlers::disaffiliate_mandate_member),
        )
        .route(
            "/academic-centers/{id}/mandate",
            post(handlers::configure_initial_mandate).get(handlers::get_current_mandate),
        )
        .route(
            "/api/v1/academic-centers/{id}/mandates",
            post(handlers::configure_initial_mandate).get(handlers::list_mandates),
        )
        .route(
            "/api/v1/academic-centers/{id}/mandates/current",
            get(handlers::get_current_mandate),
        )
        .route(
            "/api/v1/academic-centers/{id}/mandates/history",
            get(handlers::get_mandates_history),
        )
        .route(
            "/api/v1/academic-centers/{id}/mandates/conclude",
            post(handlers::conclude_active_mandate),
        )
        .route(
            "/api/v1/academic-centers/{id}/mandates/transition",
            post(handlers::transition_mandate),
        )
        .route(
            "/api/v1/academic-centers/{id}/mandates/{mandate_id}",
            get(handlers::get_mandate_by_id),
        )
        .route(
            "/api/v1/academic-centers/{id}/mandates/{mandate_id}/members",
            post(handlers::add_mandate_member),
        )
        .route(
            "/api/v1/academic-centers/{id}/mandates/{mandate_id}/members/{member_id}/disaffiliate",
            post(handlers::disaffiliate_mandate_member),
        )
        .route(
            "/api/v1/academic-centers/{id}/mandate",
            post(handlers::configure_initial_mandate).get(handlers::get_current_mandate),
        )
        .route(
            "/api/v1/academic-centers/{academic_center_id}/polls",
            post(handlers::create_poll).get(handlers::list_polls),
        )
        .route(
            "/api/v1/academic-centers/{academic_center_id}/polls/{poll_id}",
            get(handlers::get_poll),
        )
        .route(
            "/api/v1/academic-centers/{academic_center_id}/polls/{poll_id}/votes",
            post(handlers::vote_poll),
        )
        .route(
            "/api/v1/academic-centers/{academic_center_id}/polls/{poll_id}/close",
            post(handlers::close_poll),
        )
        .route(
            "/api/v1/academic-centers/{academic_center_id}/polls/{poll_id}/discussion",
            get(handlers::list_discussion).post(handlers::post_discussion_message),
        )
        .route(
            "/academic-centers/{academic_center_id}/polls",
            post(handlers::create_poll).get(handlers::list_polls),
        )
        .route(
            "/academic-centers/{academic_center_id}/polls/{poll_id}",
            get(handlers::get_poll),
        )
        .route(
            "/academic-centers/{academic_center_id}/polls/{poll_id}/votes",
            post(handlers::vote_poll),
        )
        .route(
            "/academic-centers/{academic_center_id}/polls/{poll_id}/close",
            post(handlers::close_poll),
        )
        .route(
            "/academic-centers/{academic_center_id}/polls/{poll_id}/discussion",
            get(handlers::list_discussion).post(handlers::post_discussion_message),
        )
}
