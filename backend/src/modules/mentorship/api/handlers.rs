//! Handlers HTTP da configuração do programa de apadrinhamento (§ 9.4).
//!
//! Cada handler autentica a conta, extrai rota e corpo e delega ao
//! [`ProgramConfigurationService`]. A permissão e as regras do programa são
//! decididas no serviço; aqui só há tradução de e para HTTP. A conta é
//! autenticada antes de o corpo ser lido, e as respostas não são armazenáveis
//! em cache, pois refletem estado mutável do programa.

use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::{
        StatusCode,
        header::{CACHE_CONTROL, LOCATION},
    },
    response::IntoResponse,
};
use uuid::Uuid;

use crate::{
    api::{error::ApiResult, state::AppState},
    infrastructure::database::PgDatabase,
    modules::{
        identity::api::extractors::AuthenticatedAccount,
        mentorship::{
            api::{
                dto::{ConfiguredProgramResponse, ProgramConfigurationRequest, ProgramResponse},
                error,
            },
            application::{
                commands::{CloseProgram, ConfigureProgram, CreateProgram, OpenProgram},
                queries::GetProgramConfiguration,
                services::ProgramConfigurationService,
            },
            infrastructure::AcademicCenterMentorshipAuthorization,
        },
    },
};

type Service = ProgramConfigurationService<PgDatabase, AcademicCenterMentorshipAuthorization>;

/// Monta o serviço sobre PostgreSQL e os cargos vigentes do CA.
fn service(state: &AppState) -> Service {
    ProgramConfigurationService::new(
        state.pg_database.clone(),
        AcademicCenterMentorshipAuthorization::new(state.pg_database.clone()),
    )
}

/// Lista os programas cadastrados no CA para a conta que tem permissão de gestão.
pub(super) async fn list_programs(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(ca_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let programs = service(&state)
        .list_programs(account.account_id(), ca_id)
        .await?;
    let programs = programs
        .iter()
        .map(ProgramResponse::from)
        .collect::<Vec<_>>();
    Ok(no_store(Json(serde_json::json!({ "programs": programs }))))
}

/// `POST /ca/{ca_id}/mentorship/programs`: cria o programa em rascunho.
///
/// Responde 201 com o programa e o cabeçalho `Location` da sua configuração.
pub(super) async fn create_program(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(ca_id): Path<Uuid>,
    body: Result<Json<ProgramConfigurationRequest>, JsonRejection>,
) -> ApiResult<impl IntoResponse> {
    let Json(request) = body.map_err(error::configuration_body_error)?;
    let program = service(&state)
        .create(CreateProgram {
            actor: account.account_id(),
            ca_id,
            config: request.into(),
        })
        .await?;

    let location = format!("/mentorship/programs/{}/configuration", program.id());
    Ok((
        StatusCode::CREATED,
        [(CACHE_CONTROL, "no-store".to_owned()), (LOCATION, location)],
        Json(ProgramResponse::from(&program)),
    ))
}

/// `GET /mentorship/programs/{id}/configuration`: lê configuração e estado.
pub(super) async fn read_configuration(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(program_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let program = service(&state)
        .get_configuration(GetProgramConfiguration {
            actor: account.account_id(),
            program_id,
        })
        .await?;
    Ok(no_store(Json(ProgramResponse::from(&program))))
}

/// `PUT /mentorship/programs/{id}/configuration`: substitui a configuração.
///
/// A resposta traz o programa gravado e o efeito da mudança sobre o que já
/// existe; nada retroage sobre participantes ou vínculos.
pub(super) async fn configure_program(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(program_id): Path<Uuid>,
    body: Result<Json<ProgramConfigurationRequest>, JsonRejection>,
) -> ApiResult<impl IntoResponse> {
    let Json(request) = body.map_err(error::configuration_body_error)?;
    let configured = service(&state)
        .configure(ConfigureProgram {
            actor: account.account_id(),
            program_id,
            config: request.into(),
        })
        .await?;
    Ok(no_store(Json(ConfiguredProgramResponse::from(configured))))
}

/// `POST /mentorship/programs/{id}/open`: abre um programa em rascunho.
pub(super) async fn open_program(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(program_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let program = service(&state)
        .open(OpenProgram {
            actor: account.account_id(),
            program_id,
        })
        .await?;
    Ok(no_store(Json(ProgramResponse::from(&program))))
}

/// `POST /mentorship/programs/{id}/close`: encerra um programa aberto.
///
/// Vínculos vigentes não são encerrados por esta operação.
pub(super) async fn close_program(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    Path(program_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let program = service(&state)
        .close(CloseProgram {
            actor: account.account_id(),
            program_id,
        })
        .await?;
    Ok(no_store(Json(ProgramResponse::from(&program))))
}

fn no_store(body: impl IntoResponse) -> impl IntoResponse {
    ([(CACHE_CONTROL, "no-store")], body)
}
