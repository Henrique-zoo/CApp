//! Rotas HTTP do quadro eleitoral e dos recursos privados da própria conta.

use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post, put},
};

use crate::{
    api::{
        state::AppState,
        timeout::{self, JSON_REQUEST_TIMEOUT},
    },
    modules::elections::domain::profile::MAX_SIGNED_MESSAGE_BYTES,
};

mod cycle;
pub mod dto;
mod error;
pub mod handlers;
mod serde;
mod setup;
mod slates;

/// Expõe as consultas públicas. A exportação do quadro é transmitida em partes.
pub fn public_board_routes() -> Router<AppState> {
    let json = Router::new()
        .route("/elections/{id}/tally", get(handlers::tally_result))
        .route(
            "/elections/{id}/board/checkpoint",
            get(handlers::checkpoint),
        );

    timeout::with_json_timeout(json, JSON_REQUEST_TIMEOUT)
        .route("/elections/{id}/board", get(handlers::snapshot))
}

/// Agrupa as rotas JSON autenticadas de cadastro, votação e administração.
/// O router raiz aplica App Check ao grupo.
pub fn protected_json_routes() -> Router<AppState> {
    let json = Router::new()
        .route("/elections/authority-tasks", get(cycle::authority_tasks))
        .route(
            "/academic-centers/{id}/elections",
            get(handlers::list_for_academic_center).post(setup::designate),
        )
        .route(
            "/academic-centers/{id}/elections/preparations",
            get(setup::list_pending),
        )
        .route("/elections/{id}/setup", put(setup::configure))
        .route("/elections/{id}/details", get(cycle::details))
        .route("/elections/{id}/identified-ballots", post(cycle::vote))
        .route(
            "/academic-centers/{id}/elections/mandate-duration",
            get(cycle::duration).put(cycle::set_duration),
        )
        .route(
            "/elections/{id}/slates",
            get(slates::options).post(slates::register),
        )
        .route(
            "/elections/{id}/receipts/me",
            get(handlers::read_own_receipt),
        )
        .route(
            "/elections/{id}/registration/me",
            get(handlers::read_own_registration).put(handlers::register_voter_key),
        )
        .route("/elections/{id}/ballots", post(handlers::submit_ballot))
        .route(
            "/elections/{id}/tally/shares/{authority}",
            put(handlers::submit_share),
        )
        .route(
            "/elections/{id}/authority/me",
            get(handlers::own_authority).put(handlers::register_authority),
        )
        .route("/elections/{id}/manifest", put(handlers::publish_manifest))
        .route("/elections/{id}/period", put(handlers::reschedule))
        .route("/elections/{id}/cancellation", put(handlers::cancel))
        .layer(DefaultBodyLimit::max(MAX_SIGNED_MESSAGE_BYTES));

    timeout::with_json_timeout(json, JSON_REQUEST_TIMEOUT)
}
