//! Consultas e cadastro de CAs na instituição da conta autenticada.
//!
//! As rotas fornecem a listagem paginada para seleção de contexto ou favorito
//! e recuperam um CA ativo já conhecido pelo seu identificador. A criação
//! disponibiliza as opções do formulário, traduz o JSON em comando e
//! aponta para o CA recém-criado no cabeçalho `Location`.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    http::header,
    response::IntoResponse,
};
use uuid::Uuid;

use crate::{
    api::{
        error::{ApiError, ApiResult},
        extractors::ApiJson,
        state::AppState,
    },
    modules::{
        ca::{
            api::dto::{
                AcademicCenterSummaryResponse, CreateAcademicCenterRequest,
                CreateAcademicCenterResponse, CreationOptionsResponse, InitialMemberResponse,
                InitialMembersParams, ListAcademicCentersParams,
            },
            application::services::academic_centers,
            domain::entities::Permission,
        },
        identity::api::extractors::AuthenticatedInstitutionalIdentity,
    },
};

/// Retorna a página do catálogo de CAs ativos da instituição autenticada.
/// Trata `params` como filtros opcionais de nome/sigla, limite e página.
pub(in crate::modules::ca::api) async fn list_academic_centers(
    State(state): State<AppState>,
    Query(params): Query<ListAcademicCentersParams>,
    account: AuthenticatedInstitutionalIdentity,
) -> ApiResult<impl IntoResponse> {
    let account = account.into_inner();
    let centers = academic_centers::list_academic_centers(
        &state.pg_database,
        account.institution_id,
        params.search,
        params.limit,
        params.page,
        account.course_name.as_deref(),
    )
    .await?
    .into_iter()
    .map(AcademicCenterSummaryResponse::from)
    .collect::<Vec<_>>();

    Ok(Json(centers))
}

/// Recupera o CA ativo identificado por `id` e acessível à instituição.
/// Responde com 404 quando o contexto não está disponível.
pub(in crate::modules::ca::api) async fn get_active_academic_center(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    account: AuthenticatedInstitutionalIdentity,
) -> ApiResult<impl IntoResponse> {
    let center =
        academic_centers::get_active_academic_center(&state.pg_database, &account.into_inner(), id)
            .await?
            .map(|details| {
                let mut response = AcademicCenterSummaryResponse::from(details.summary);
                response.permissions =
                    Some(details.permissions.iter().map(Permission::as_str).collect());
                response.courses = Some(details.courses);
                response
            })
            .ok_or_else(|| {
                ApiError::new(
                    StatusCode::NOT_FOUND,
                    "ca_not_found",
                    "Centro Acadêmico indisponível.",
                    None,
                )
            })?;

    Ok(Json(center))
}

/// Recebe os cursos e a gestão inicial e registra o CA em uma transação.
/// Responde com 201, o UUID atribuído pelo banco e o caminho em `Location`.
pub(in crate::modules::ca::api) async fn create_academic_center(
    State(state): State<AppState>,
    account: AuthenticatedInstitutionalIdentity,
    ApiJson(request): ApiJson<CreateAcademicCenterRequest>,
) -> ApiResult<impl IntoResponse> {
    let id = academic_centers::create_academic_center(
        &state.pg_database,
        account.into_inner(),
        request.into(),
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        [(
            header::LOCATION,
            format!("/academic-centers/{}", Uuid::from(id)),
        )],
        Json(CreateAcademicCenterResponse { id }),
    ))
}

/// Entrega os cursos, modelos e permissões disponíveis para cadastrar um CA.
/// Entrega ao formulário os cursos ofertados, cargos padrão e permissões.
/// A instituição vem da sessão. A ausência de vínculo estudantil retorna 403.
pub(in crate::modules::ca::api) async fn creation_options(
    State(state): State<AppState>,
    account: AuthenticatedInstitutionalIdentity,
) -> ApiResult<Json<CreationOptionsResponse>> {
    let options =
        academic_centers::creation_options(&state.pg_database, &account.into_inner()).await?;
    Ok(Json(options.into()))
}

/// Procura contas da instituição pelo apelido, para selecionar integrantes.
/// Retorna até vinte possíveis integrantes do CApp pelo apelido.
/// Termos curtos retornam uma lista vazia. A resposta usa somente UUID e apelido.
pub(in crate::modules::ca::api) async fn find_initial_members(
    State(state): State<AppState>,
    Query(params): Query<InitialMembersParams>,
    account: AuthenticatedInstitutionalIdentity,
) -> ApiResult<Json<Vec<InitialMemberResponse>>> {
    let members = academic_centers::find_initial_members(
        &state.pg_database,
        &account.into_inner(),
        &params.search,
    )
    .await?;
    Ok(Json(
        members
            .into_iter()
            .map(InitialMemberResponse::from)
            .collect(),
    ))
}
