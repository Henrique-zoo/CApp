//! Operações HTTP de mandatos de gestão e integrantes de um CA.
//!
//! Os handlers resolvem a conta interna e encaminham cada operação aos casos
//! de uso de mandato. Os erros desses casos de uso determinam a resposta pública.

use std::{collections::HashSet, time::Duration};

use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use tokio::time::timeout;
use uuid::Uuid;

use crate::{
    api::{
        error::{ApiError, ApiResult},
        state::AppState,
    },
    modules::{
        ca::{
            api::dto::{
                AddMandateMemberRequest, ConfigureInitialMandateRequest, MandateMemberResponse,
                MandateResponse, TransitionMandateRequest,
            },
            application::{
                commands::{
                    self, AddMandateMemberCommand, ConcludeActiveMandateCommand,
                    ConfigureInitialMandateCommand, DisaffiliateMandateMemberCommand,
                    TransitionMandateCommand,
                },
                error::MandateApplicationError,
                ports::{
                    AcademicCenterAuthorizationPort, AcademicCenterRepository, RoleRepositoryError,
                    RoleRepositoryPort,
                },
                queries,
            },
            domain::entities::{AcademicCenter, AcademicCenterStatus, Permission, Role},
        },
        identity::{
            api::extractors::{self, AuthenticatedInstitutionalIdentity},
            application::ports::{IdentityTokenVerifier, UserRepository},
            domain::entities::user::User,
        },
    },
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MandateRoleOption {
    id: Uuid,
    name: String,
    required: bool,
    max_members: i32,
    custom: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MandateManagementOptions {
    can_manage: bool,
    can_transition: bool,
    roles: Vec<MandateRoleOption>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    role_permissions: Vec<RolePermissionOption>,
}

#[derive(Serialize)]
struct RolePermissionOption {
    id: &'static str,
    label: &'static str,
}

async fn active_center(state: &AppState, id: Uuid, institution: Uuid) -> ApiResult<AcademicCenter> {
    AcademicCenterRepository::find_by_id(&state.pg_database, id)
        .await
        .map_err(|_| ApiError::internal_server_error())?
        .filter(|center| {
            center.institution_id() == institution
                && center.status() == AcademicCenterStatus::Active
        })
        .ok_or_else(|| {
            map_mandate_application_error(MandateApplicationError::AcademicCenterNotFound(id))
        })
}

/// Informa quais operações de gestão a conta pode abrir e os cargos disponíveis.
pub(crate) async fn management_options(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let identity = identity.into_inner();
    let database = &state.pg_database;
    let ca = active_center(&state, id, identity.institution_id).await?;
    let can_manage = database
        .is_user_permitted(identity.user_id, &ca)
        .await
        .map_err(map_mandate_application_error)?;
    let can_transition = can_manage
        || database
            .can_transition(identity.user_id, &ca)
            .await
            .map_err(map_mandate_application_error)?;

    let mut roles = Vec::new();
    if can_manage || can_transition {
        roles = database
            .find_roles_by_ca_id(id)
            .await
            .map_err(|_| ApiError::internal_server_error())?
            .into_iter()
            .map(|role| MandateRoleOption {
                id: role.id.into(),
                name: role.name,
                required: role.is_mandatory,
                max_members: role.max_members,
                custom: !role.is_standard,
            })
            .collect();
        roles.sort_by(|a, b| {
            b.required
                .cmp(&a.required)
                .then_with(|| a.name.cmp(&b.name))
        });
    }

    let mut role_permissions = Vec::new();
    if can_manage {
        role_permissions = state
            .authorization
            .get_effective_permissions(identity.user_id, id)
            .await
            .map_err(|_| ApiError::internal_server_error())?
            .into_iter()
            .map(|permission| RolePermissionOption {
                id: permission.as_str(),
                label: permission.description(),
            })
            .collect();
        role_permissions.sort_by_key(|permission| permission.label);
    }
    Ok((
        [(axum::http::header::CACHE_CONTROL, "private, no-store")],
        Json(MandateManagementOptions {
            can_manage,
            can_transition,
            roles,
            role_permissions,
        }),
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateRoleRequest {
    name: String,
    max_members: i32,
    permissions: Vec<String>,
}

async fn require_role_manager(
    state: &AppState,
    id: Uuid,
    institution: Uuid,
    user: Uuid,
) -> ApiResult<()> {
    let ca = active_center(state, id, institution).await?;
    if state
        .pg_database
        .is_user_permitted(user, &ca)
        .await
        .map_err(map_mandate_application_error)?
    {
        return Ok(());
    }
    Err(ApiError::new(
        StatusCode::FORBIDDEN,
        "user_not_permitted_in_ca",
        "A conta precisa administrar a gestão do CA.",
        None,
    ))
}

pub(crate) async fn create_role(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path(id): Path<Uuid>,
    Json(request): Json<CreateRoleRequest>,
) -> ApiResult<impl IntoResponse> {
    let identity = identity.into_inner();
    require_role_manager(&state, id, identity.institution_id, identity.user_id).await?;
    let granted = state
        .authorization
        .get_effective_permissions(identity.user_id, id)
        .await
        .map_err(|_| ApiError::internal_server_error())?;
    let permissions = request
        .permissions
        .iter()
        .map(|permission| permission.parse::<Permission>())
        .collect::<Result<HashSet<_>, _>>()
        .map_err(|_| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_role",
                "Selecione permissões válidas.",
                None,
            )
        })?;
    if !permissions.is_subset(&granted) {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "role_permission_not_held",
            "Selecione as permissões que sua conta possui no CA.",
            None,
        ));
    }
    let invalid = || {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_role",
            "Informe um nome de até 120 caracteres e um limite positivo de integrantes.",
            None,
        )
    };
    if request.max_members < 1 || request.name.trim().chars().count() > 120 {
        return Err(invalid());
    }
    let mut role =
        Role::new(Uuid::new_v4(), id, request.name, permissions).map_err(|_| invalid())?;
    role.max_members = request.max_members;
    state
        .pg_database
        .save_role(&role)
        .await
        .map_err(|error| match error {
            RoleRepositoryError::DuplicateName => ApiError::new(
                StatusCode::CONFLICT,
                "role_name_taken",
                "Este cargo já existe no CA.",
                None,
            ),
            _ => ApiError::internal_server_error(),
        })?;
    Ok(StatusCode::CREATED)
}

pub(crate) async fn archive_role(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path((id, role_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<impl IntoResponse> {
    let identity = identity.into_inner();
    require_role_manager(&state, id, identity.institution_id, identity.user_id).await?;
    let role = state
        .pg_database
        .find_role_by_id(role_id.into())
        .await
        .map_err(|_| ApiError::internal_server_error())?
        .filter(|role| role.academic_center_id == id)
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "role_not_found",
                "Cargo indisponível.",
                None,
            )
        })?;
    if role.is_standard
        || !state
            .pg_database
            .delete_role(role.id)
            .await
            .map_err(|_| ApiError::internal_server_error())?
    {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "role_in_use",
            "O cargo está vinculado à gestão ou pertence à composição padrão.",
            None,
        ));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RoleCapacityRequest {
    max_members: i32,
}

pub(crate) async fn update_role_capacity(
    State(state): State<AppState>,
    identity: AuthenticatedInstitutionalIdentity,
    Path((id, role_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<RoleCapacityRequest>,
) -> ApiResult<StatusCode> {
    let identity = identity.into_inner();
    require_role_manager(&state, id, identity.institution_id, identity.user_id).await?;
    if request.max_members < 1 {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_role",
            "Informe um limite positivo de integrantes.",
            None,
        ));
    }
    let updated = state
        .pg_database
        .update_custom_role_capacity(id, role_id.into(), request.max_members)
        .await
        .map_err(|error| match error {
            RoleRepositoryError::CapacityBelowAssignments => ApiError::new(
                StatusCode::CONFLICT,
                "role_capacity_exceeded",
                "Há mais integrantes no cargo do que o novo limite permite.",
                None,
            ),
            _ => ApiError::internal_server_error(),
        })?;
    if !updated {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "role_not_found",
            "Cargo personalizado indisponível.",
            None,
        ));
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Converte um erro de aplicação de mandato para a resposta [`ApiError`] apropriada.
fn map_mandate_application_error(error: MandateApplicationError) -> ApiError {
    match error {
        MandateApplicationError::AcademicCenterNotFound(_) => ApiError::new(
            StatusCode::NOT_FOUND,
            "ca_not_found",
            "Centro Acadêmico não encontrado",
            None,
        ),
        MandateApplicationError::AcademicCenterInactive(_) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "ca_inactive",
            "Centro Acadêmico encontra-se inativo ou arquivado",
            None,
        ),
        MandateApplicationError::UserNotPermittedInCa { .. } => ApiError::new(
            StatusCode::FORBIDDEN,
            "user_not_permitted_in_ca",
            "Usuário não possui permissão para gerenciar este Centro Acadêmico",
            None,
        ),
        MandateApplicationError::InvalidMandateDates(msg) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_mandate_dates",
            msg,
            None,
        ),
        MandateApplicationError::ActiveMandateAlreadyExists(_) => ApiError::new(
            StatusCode::CONFLICT,
            "active_mandate_already_exists",
            "O Centro Acadêmico já possui um mandato de gestão ativo",
            None,
        ),
        MandateApplicationError::ActiveMandateNotFound(_) => ApiError::new(
            StatusCode::NOT_FOUND,
            "no_active_mandate",
            "Não existe gestão vigente registrada para este Centro Acadêmico",
            None,
        ),
        MandateApplicationError::MandateNotFound(_) => ApiError::new(
            StatusCode::NOT_FOUND,
            "mandate_not_found",
            "Mandato de gestão não encontrado",
            None,
        ),
        MandateApplicationError::MemberNotFound(_) => ApiError::new(
            StatusCode::NOT_FOUND,
            "member_not_found",
            "Integrante não encontrado na gestão",
            None,
        ),
        MandateApplicationError::InvalidSuccessorManagement => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_successor_management",
            error.to_string(),
            None,
        ),
        MandateApplicationError::MandateInactive => ApiError::new(
            StatusCode::CONFLICT,
            "mandate_inactive",
            error.to_string(),
            None,
        ),
        MandateApplicationError::LastManager => ApiError::new(
            StatusCode::CONFLICT,
            "last_management_administrator",
            error.to_string(),
            None,
        ),
        MandateApplicationError::RoleCapacityExceeded => ApiError::new(
            StatusCode::CONFLICT,
            "role_capacity_exceeded",
            error.to_string(),
            None,
        ),
        MandateApplicationError::Domain(err) => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_mandate_dates",
            err.to_string(),
            None,
        ),
        MandateApplicationError::Repository(msg) => {
            tracing::error!(%msg, "Erro interno de repositório de mandato");
            ApiError::internal_server_error()
        }
    }
}

/// Autentica o token Firebase da requisição e recupera o usuário interno provisionado correspondente.
async fn authenticate_user(state: &AppState, headers: &HeaderMap) -> ApiResult<User> {
    let token = extractors::firebase_bearer_token(headers)?;

    let claims = timeout(
        Duration::from_secs(10),
        state.clients.firebase.verify(token),
    )
    .await
    .map_err(|_| {
        tracing::warn!("Timeout na verificação do token Firebase");
        ApiError::service_unavailable()
    })?
    .map_err(|_| ApiError::unauthorized())?;

    let user = state
        .pg_database
        .get_by_firebase_uid(&claims.firebase_uid)
        .await
        .map_err(|_| ApiError::internal_server_error())?
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::FORBIDDEN,
                "user_not_permitted_in_ca",
                "Usuário não possui conta provisionada no sistema",
                None,
            )
        })?;

    Ok(user)
}

/// Endpoint `POST /academic-centers/{id}/mandates`: configura o mandato inicial da gestão.
///
/// # Erros e Códigos HTTP
///
/// - `400 bad_request`: JSON malformado ou UUID do CA inválido.
/// - `401 unauthorized`: token de autenticação ausente ou inválido.
/// - `403 user_not_permitted_in_ca`: usuário não possui permissão de gestão no CA.
/// - `404 ca_not_found`: Centro Acadêmico não encontrado.
/// - `409 active_mandate_already_exists`: CA já possui mandato ativo configurado.
/// - `422 invalid_mandate_dates`: inconsistência temporal (`end_date <= start_date`).
/// - `422 ca_inactive`: Centro Acadêmico está arquivado ou inativo.
pub async fn configure_initial_mandate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ca_id_str): Path<String>,
    body: Result<Json<ConfigureInitialMandateRequest>, JsonRejection>,
) -> ApiResult<impl IntoResponse> {
    let ca_id = Uuid::parse_str(&ca_id_str).map_err(|_| ApiError::bad_request())?;

    let user = authenticate_user(&state, &headers).await?;

    let Json(body) = body.map_err(|_| ApiError::bad_request())?;

    let command = ConfigureInitialMandateCommand {
        academic_center_id: ca_id,
        actor_user_id: user.id(),
        title: body.title,
        start_date: body.start_date,
        end_date: body.end_date,
    };

    let mandate = timeout(
        Duration::from_secs(15),
        commands::configure_initial_mandate(
            &state.pg_database,
            &state.pg_database,
            &state.pg_database,
            command,
        ),
    )
    .await
    .map_err(|_| ApiError::service_unavailable())?
    .map_err(map_mandate_application_error)?;

    Ok((StatusCode::CREATED, Json(MandateResponse::from(mandate))))
}

/// Endpoint `GET /academic-centers/{id}/mandates/current`: consulta o mandato vigente da gestão.
///
/// # Erros e Códigos HTTP
///
/// - `400 bad_request`: UUID do CA inválido.
/// - `401 unauthorized`: token ausente ou inválido.
/// - `404 ca_not_found`: Centro Acadêmico não encontrado.
/// - `404 no_active_mandate`: nenhuma gestão ativa registrada para o CA.
pub async fn get_current_mandate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ca_id_str): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let ca_id = Uuid::parse_str(&ca_id_str).map_err(|_| ApiError::bad_request())?;

    // Autenticação exigida pela especificação de segurança
    let _ = authenticate_user(&state, &headers).await?;

    let mandate = timeout(
        Duration::from_secs(15),
        queries::get_current_mandate(&state.pg_database, &state.pg_database, ca_id),
    )
    .await
    .map_err(|_| ApiError::service_unavailable())?
    .map_err(map_mandate_application_error)?
    .ok_or_else(|| {
        ApiError::new(
            StatusCode::NOT_FOUND,
            "no_active_mandate",
            "Não existe gestão vigente registrada para este Centro Acadêmico",
            None,
        )
    })?;

    Ok((StatusCode::OK, Json(MandateResponse::from(mandate))))
}

/// Endpoint `GET /academic-centers/{id}/mandates`: lista todos os mandatos do Centro Acadêmico.
pub async fn list_mandates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ca_id_str): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let ca_id = Uuid::parse_str(&ca_id_str).map_err(|_| ApiError::bad_request())?;

    let _ = authenticate_user(&state, &headers).await?;

    let mandates = timeout(
        Duration::from_secs(15),
        queries::list_mandates(&state.pg_database, &state.pg_database, ca_id),
    )
    .await
    .map_err(|_| ApiError::service_unavailable())?
    .map_err(map_mandate_application_error)?;

    let response: Vec<MandateResponse> = mandates.into_iter().map(MandateResponse::from).collect();

    Ok((StatusCode::OK, Json(response)))
}

/// Endpoint `GET /academic-centers/{id}/mandates/history`: consulta o histórico completo de gestões.
///
/// # Erros e Códigos HTTP
///
/// - `400 bad_request`: UUID do CA inválido.
/// - `401 unauthorized`: token ausente ou inválido.
/// - `404 ca_not_found`: Centro Acadêmico não encontrado.
pub async fn get_mandates_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ca_id_str): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let ca_id = Uuid::parse_str(&ca_id_str).map_err(|_| ApiError::bad_request())?;

    let _ = authenticate_user(&state, &headers).await?;

    let mandates = timeout(
        Duration::from_secs(15),
        queries::get_mandates_history(&state.pg_database, &state.pg_database, ca_id),
    )
    .await
    .map_err(|_| ApiError::service_unavailable())?
    .map_err(map_mandate_application_error)?;

    let response: Vec<MandateResponse> = mandates.into_iter().map(MandateResponse::from).collect();

    Ok((StatusCode::OK, Json(response)))
}

/// Endpoint `GET /academic-centers/{id}/mandates/{mandate_id}`: consulta detalhes de uma gestão específica.
///
/// # Erros e Códigos HTTP
///
/// - `400 bad_request`: UUID do CA ou do mandato inválido.
/// - `401 unauthorized`: token ausente ou inválido.
/// - `404 ca_not_found`: Centro Acadêmico não encontrado.
/// - `404 mandate_not_found`: mandato não encontrado para o respectivo CA.
pub async fn get_mandate_by_id(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ca_id_str, mandate_id_str)): Path<(String, String)>,
) -> ApiResult<impl IntoResponse> {
    let ca_id = Uuid::parse_str(&ca_id_str).map_err(|_| ApiError::bad_request())?;
    let mandate_id = Uuid::parse_str(&mandate_id_str).map_err(|_| ApiError::bad_request())?;

    let _ = authenticate_user(&state, &headers).await?;

    let mandate = timeout(
        Duration::from_secs(15),
        queries::get_mandate_by_id(&state.pg_database, &state.pg_database, ca_id, mandate_id),
    )
    .await
    .map_err(|_| ApiError::service_unavailable())?
    .map_err(map_mandate_application_error)?;

    Ok((StatusCode::OK, Json(MandateResponse::from(mandate))))
}

/// Endpoint `POST /academic-centers/{id}/mandates/conclude`: encerra e conclui o mandato ativo.
pub async fn conclude_active_mandate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ca_id_str): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let ca_id = Uuid::parse_str(&ca_id_str).map_err(|_| ApiError::bad_request())?;
    let user = authenticate_user(&state, &headers).await?;

    let command = ConcludeActiveMandateCommand {
        academic_center_id: ca_id,
        actor_user_id: user.id(),
    };

    let mandate = timeout(
        Duration::from_secs(15),
        commands::conclude_active_mandate(
            &state.pg_database,
            &state.pg_database,
            &state.pg_database,
            command,
        ),
    )
    .await
    .map_err(|_| ApiError::service_unavailable())?
    .map_err(map_mandate_application_error)?;

    Ok((StatusCode::OK, Json(MandateResponse::from(mandate))))
}

/// Endpoint `POST /academic-centers/{id}/mandates/transition`: transiciona para uma nova gestão preservando a anterior.
pub async fn transition_mandate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ca_id_str): Path<String>,
    body: Result<Json<TransitionMandateRequest>, JsonRejection>,
) -> ApiResult<impl IntoResponse> {
    let ca_id = Uuid::parse_str(&ca_id_str).map_err(|_| ApiError::bad_request())?;
    let user = authenticate_user(&state, &headers).await?;

    let Json(body) = body.map_err(|_| ApiError::bad_request())?;

    let command = TransitionMandateCommand {
        academic_center_id: ca_id,
        actor_user_id: user.id(),
        title: body.title,
        start_date: body.start_date,
        end_date: body.end_date,
        assignments: body.assignments.into_iter().map(Into::into).collect(),
    };

    let mandate = timeout(
        Duration::from_secs(15),
        commands::transition_mandate(
            &state.pg_database,
            &state.pg_database,
            &state.pg_database,
            command,
        ),
    )
    .await
    .map_err(|_| ApiError::service_unavailable())?
    .map_err(map_mandate_application_error)?;

    Ok((StatusCode::CREATED, Json(MandateResponse::from(mandate))))
}

/// Endpoint `POST /academic-centers/{id}/mandates/{mandate_id}/members`: vincula um integrante à gestão.
pub async fn add_mandate_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ca_id_str, mandate_id_str)): Path<(String, String)>,
    body: Result<Json<AddMandateMemberRequest>, JsonRejection>,
) -> ApiResult<impl IntoResponse> {
    let ca_id = Uuid::parse_str(&ca_id_str).map_err(|_| ApiError::bad_request())?;
    let mandate_id = Uuid::parse_str(&mandate_id_str).map_err(|_| ApiError::bad_request())?;
    let user = authenticate_user(&state, &headers).await?;

    let Json(body) = body.map_err(|_| ApiError::bad_request())?;

    let command = AddMandateMemberCommand {
        academic_center_id: ca_id,
        mandate_id,
        actor_user_id: user.id(),
        member_user_id: body.user_id,
        name: body.name,
        role: body.role,
    };

    let member = timeout(
        Duration::from_secs(15),
        commands::add_mandate_member(
            &state.pg_database,
            &state.pg_database,
            &state.pg_database,
            command,
        ),
    )
    .await
    .map_err(|_| ApiError::service_unavailable())?
    .map_err(map_mandate_application_error)?;

    Ok((
        StatusCode::CREATED,
        Json(MandateMemberResponse::from(member)),
    ))
}

/// Endpoint `POST /academic-centers/{id}/mandates/{mandate_id}/members/{member_id}/disaffiliate`: encerra vínculo de integrante mantendo participação histórica.
pub async fn disaffiliate_mandate_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ca_id_str, mandate_id_str, member_id_str)): Path<(String, String, String)>,
) -> ApiResult<impl IntoResponse> {
    let ca_id = Uuid::parse_str(&ca_id_str).map_err(|_| ApiError::bad_request())?;
    let mandate_id = Uuid::parse_str(&mandate_id_str).map_err(|_| ApiError::bad_request())?;
    let member_id = Uuid::parse_str(&member_id_str).map_err(|_| ApiError::bad_request())?;
    let user = authenticate_user(&state, &headers).await?;

    let command = DisaffiliateMandateMemberCommand {
        academic_center_id: ca_id,
        mandate_id,
        member_id,
        actor_user_id: user.id(),
    };

    let member = timeout(
        Duration::from_secs(15),
        commands::disaffiliate_mandate_member(
            &state.pg_database,
            &state.pg_database,
            &state.pg_database,
            command,
        ),
    )
    .await
    .map_err(|_| ApiError::service_unavailable())?
    .map_err(map_mandate_application_error)?;

    Ok((StatusCode::OK, Json(MandateMemberResponse::from(member))))
}
