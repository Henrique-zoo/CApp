//! Disponibiliza o catálogo de CAs e coordena o cadastro da gestão inicial.
//!
//! A consulta resolve o contexto de navegação na instituição da conta.
//! O cadastro disponibiliza cursos, cargos e contas, valida o comando
//! recebido e entrega a composição pronta ao repositório transacional.

use std::collections::{BTreeSet, HashSet};

use uuid::Uuid;

use crate::modules::{
    ca::{
        application::{
            AcademicCenterApplicationError, AcademicCenterCatalog,
            AcademicCenterCreationRepository, AcademicCenterRepository, AcademicCenterSummary,
            InitialMemberOption, InstitutionCourseRepository, NewAcademicCenter, OfferedCourse,
            commands::{
                ConfigureInitialAcademicCenterCommand, InitialManagement, InitialMandate,
                InitialRole, InitialRoleDefinition,
            },
        },
        domain::{
            entities::{AcademicCenterStatus, Permission, role::STANDARD_ROLE_TEMPLATES},
            ids::{AcademicCenterId, InstitutionId, RoleTemplateId},
            rules,
        },
    },
    identity::application::services::authentication::AuthenticatedIdentity,
};

/// Quantidade padrão de resultados quando o cliente omite o limite.
const DEFAULT_PAGE_LIMIT: u32 = 20;
/// Tamanho máximo solicitado para uma página do catálogo.
const MAX_PAGE_LIMIT: u32 = 100;

/// Dados que permitem montar o formulário de criação com opções atuais.
pub struct CreationOptions {
    /// Cursos ofertados pela instituição autenticada.
    pub courses: Vec<OfferedCourse>,
    /// Cargos padrão que serão criados em toda nova gestão.
    pub templates: Vec<RoleTemplateOption>,
    /// Permissões de gestão que podem ser escolhidas ao definir um cargo.
    pub permissions: Vec<Permission>,
}

/// Referência a um cargo padrão na etapa de composição da gestão.
pub struct RoleTemplateOption {
    /// ID estável do modelo que o cliente pode enviar na criação.
    pub id: RoleTemplateId,
    /// Nome de exibição.
    pub name: &'static str,
    /// Se o cadastro deve indicar um integrante para o cargo.
    pub required: bool,
}

/// Oferece os cursos e a composição inicial ao estudante autenticado.
///
/// A instituição vem da confirmação em `actor`. Uma lista de cursos vazia
/// indica que o catálogo institucional ainda não possui ofertas cadastradas.
///
/// # Erros
///
/// Retorna erro para ausência de vínculo estudantil ou falha do catálogo.
pub async fn creation_options(
    repository: &impl InstitutionCourseRepository,
    actor: &AuthenticatedIdentity,
) -> Result<CreationOptions, AcademicCenterApplicationError> {
    if !actor.is_student() {
        return Err(AcademicCenterApplicationError::StudentAffiliationRequired);
    }

    let courses = repository
        .list_offered_courses(actor.institution_id.into())
        .await?;
    let templates = STANDARD_ROLE_TEMPLATES
        .iter()
        .map(|template| RoleTemplateOption {
            id: template.id,
            name: template.name,
            required: template.is_mandatory,
        })
        .collect();
    let permissions = STANDARD_ROLE_TEMPLATES
        .iter()
        .flat_map(|template| template.permissions.iter().copied())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    Ok(CreationOptions {
        courses,
        templates,
        permissions,
    })
}

/// Localiza contas do CApp pelo apelido público para compor a gestão inicial.
///
/// Requer vínculo estudantil vigente de `actor`. Termos com menos de dois
/// caracteres não consultam o banco. A resposta tem até vinte contas por busca.
///
/// # Erros
///
/// Retorna erro para ausência de vínculo estudantil ou falha da consulta.
pub async fn find_initial_members(
    repository: &impl AcademicCenterCreationRepository,
    actor: &AuthenticatedIdentity,
    search: &str,
) -> Result<Vec<InitialMemberOption>, AcademicCenterApplicationError> {
    if !actor.is_student() {
        return Err(AcademicCenterApplicationError::StudentAffiliationRequired);
    }

    let search = search.trim();
    if search.chars().take(2).count() < 2 {
        return Ok(Vec::new());
    }

    Ok(repository
        .find_initial_members(actor.institution_id.into(), search)
        .await?)
}

/// Lista uma página de CAs ativos da instituição autenticada.
///
/// `search` filtra por nome ou sigla e `verified_course` orienta a prioridade
/// entre resultados da mesma relevância. A primeira página é 1 e o limite
/// padrão é 20, com máximo de 100. A página após o último resultado vem vazia.
///
/// # Erros
///
/// Recusa página zero e limites fora do intervalo aceito. Propaga falhas do
/// catálogo ao consultar a página.
pub async fn list_academic_centers(
    repository: &impl AcademicCenterCatalog,
    institution_id: Uuid,
    search: Option<String>,
    limit: Option<u32>,
    page: Option<u32>,
    verified_course: Option<&str>,
) -> Result<Vec<AcademicCenterSummary>, AcademicCenterApplicationError> {
    let search = search.unwrap_or_default();
    let limit = limit.unwrap_or(DEFAULT_PAGE_LIMIT);
    let page = page.unwrap_or(1);

    if !(1..=MAX_PAGE_LIMIT).contains(&limit) {
        return Err(AcademicCenterApplicationError::InvalidLimit);
    }

    if page == 0 {
        return Err(AcademicCenterApplicationError::InvalidPage);
    }

    let offset = i64::from(page - 1) * i64::from(limit);

    Ok(repository
        .list_active(
            institution_id,
            search.trim(),
            limit,
            offset,
            verified_course,
        )
        .await?)
}

/// Dados do CA apresentados na área autenticada.
pub struct AcademicCenterDetails {
    /// Nome, sigla e identificador do CA.
    pub summary: AcademicCenterSummary,
    /// Ações que a gestão vigente permite à conta.
    pub permissions: Vec<Permission>,
    /// Nomes de exibição dos cursos representados.
    pub courses: Vec<String>,
}

/// Recupera um CA salvo mesmo quando ele está fora da primeira página da busca.
///
/// `id` corresponde ao identificador lembrado pelo cliente e `institution_id`
/// vem da identidade. Retorna `None` para CA inexistente, arquivado ou de
/// outra instituição. Falhas de leitura são propagadas.
pub async fn get_active_academic_center(
    repository: &impl AcademicCenterRepository,
    actor: &AuthenticatedIdentity,
    id: Uuid,
) -> Result<Option<AcademicCenterDetails>, AcademicCenterApplicationError> {
    let center = repository.find_by_id(id).await?.filter(|center| {
        center.institution_id() == actor.institution_id
            && center.status() == AcademicCenterStatus::Active
    });
    let Some(center) = center else {
        return Ok(None);
    };

    let summary = AcademicCenterSummary {
        id: center.id(),
        name: center.name().to_owned(),
        acronym: center.acronym().map(str::to_owned),
        represents_course: None,
    };
    let permissions = repository.management_permissions(id, actor.user_id).await?;
    let courses = repository.represented_course_names(id).await?;
    Ok(Some(AcademicCenterDetails {
        summary,
        permissions,
        courses,
    }))
}

/// Cadastra um CA e devolve seu identificador após confirmar a transação.
///
/// A identidade em `actor` determina a instituição e precisa ter vínculo
/// estudantil vigente. O UUID da conta autenticada registra a autoria do
/// cadastro. A presidência e os demais cargos são atribuídos às contas
/// indicadas no comando. Só a presidência precisa receber um integrante.
/// O serviço valida os dados e a composição inicial. A persistência cria os
/// cargos depois de obter o UUID do CA.
///
/// # Erros
///
/// Recusa falta de vínculo estudantil, cursos fora da instituição e gestão
/// inicial inválida. Propaga falhas de persistência, como integrante inexistente.
pub async fn create_academic_center(
    repository: &(impl AcademicCenterCreationRepository + InstitutionCourseRepository),
    actor: AuthenticatedIdentity,
    command: ConfigureInitialAcademicCenterCommand,
) -> Result<AcademicCenterId, AcademicCenterApplicationError> {
    use AcademicCenterApplicationError as Error;

    if !actor.is_student() {
        return Err(Error::StudentAffiliationRequired);
    }

    let mut course_ids = command.course_ids;
    if course_ids.is_empty() {
        return Err(Error::CoursesRequired);
    }
    course_ids.sort_unstable();
    course_ids.dedup();

    let institution_id = InstitutionId::from(actor.institution_id);
    if !repository
        .offers_all_courses(institution_id, &course_ids)
        .await?
    {
        return Err(Error::CoursesNotOfferedByInstitution);
    }

    rules::validate_name(&command.name)?;
    rules::validate_optional_acronym(command.acronym.as_deref())?;
    rules::validate_description(&command.description)?;
    let InitialManagement { name, roles } = command.initial_management;
    let name =
        rules::validate_management_name(name.as_deref()).map_err(Error::InvalidManagementName)?;
    let roles = prepare_initial_management(roles)?;
    let InitialMandate {
        start_date,
        end_date,
    } = command.initial_mandate;
    rules::validate_mandate_dates(start_date, end_date)?;

    let new_center = NewAcademicCenter {
        institution_id,
        author_id: actor.user_id.into(),
        name: command.name.trim().to_owned(),
        acronym: command.acronym.as_deref().map(str::trim).map(str::to_owned),
        description: command.description.trim().to_owned(),
        course_ids,
        initial_management: InitialManagement { name, roles },
        initial_mandate: command.initial_mandate,
    };

    Ok(repository.create(new_center).await?)
}

/// Completa os cargos padrão e combina atribuições do mesmo modelo em uma lista.
///
/// Preserva cargos personalizados com nome e permissões válidos. Recusa um
/// modelo desconhecido, nome repetido, atribuição duplicada ou falta de
/// Presidente. Uma conta pode ocupar cargos diferentes na mesma gestão.
fn prepare_initial_management(
    initial_management: Vec<InitialRole>,
) -> Result<Vec<InitialRole>, AcademicCenterApplicationError> {
    use AcademicCenterApplicationError as Error;

    let mut names: HashSet<_> = STANDARD_ROLE_TEMPLATES
        .iter()
        .map(|template| template.name.to_lowercase())
        .collect();
    let mut roles: Vec<_> = STANDARD_ROLE_TEMPLATES
        .iter()
        .map(|template| InitialRole {
            definition: InitialRoleDefinition::Template {
                template_id: template.id,
            },
            user_ids: Vec::new(),
        })
        .collect();

    for InitialRole {
        definition,
        user_ids,
    } in initial_management
    {
        match definition {
            InitialRoleDefinition::Template { template_id } => {
                let index = STANDARD_ROLE_TEMPLATES
                    .iter()
                    .position(|template| template.id == template_id)
                    .ok_or(Error::UnknownRoleTemplate)?;
                roles[index].user_ids.extend(user_ids);
            }
            InitialRoleDefinition::Custom {
                name,
                permissions,
                max_members,
            } => {
                if max_members < 1 {
                    return Err(Error::InvalidRoleCapacity);
                }
                if permissions
                    .iter()
                    .any(|permission| !permission.scope().is_ca_management())
                {
                    return Err(Error::InvalidRolePermissions);
                }

                let name = name.trim();
                if name.is_empty()
                    || name.chars().count() > rules::MAX_MEMBER_ROLE_LENGTH
                    || !names.insert(name.to_lowercase())
                {
                    return Err(Error::InvalidRoleName);
                }

                roles.push(InitialRole {
                    definition: InitialRoleDefinition::Custom {
                        name: name.to_owned(),
                        permissions,
                        max_members,
                    },
                    user_ids,
                });
            }
        }
    }

    for role in &roles {
        let (name, max_members) = match &role.definition {
            InitialRoleDefinition::Template { template_id } => {
                let template = STANDARD_ROLE_TEMPLATES
                    .iter()
                    .find(|template| template.id == *template_id)
                    .ok_or(Error::UnknownRoleTemplate)?;
                (template.name, 1)
            }
            InitialRoleDefinition::Custom {
                name, max_members, ..
            } => (name.as_str(), *max_members),
        };
        if role.user_ids.len() > max_members as usize {
            return Err(Error::RoleCapacityExceeded {
                role: name.to_owned(),
                max_members,
            });
        }

        let mut assigned = HashSet::with_capacity(role.user_ids.len());
        for &user_id in &role.user_ids {
            if !assigned.insert(user_id) {
                return Err(Error::DuplicateRoleAssignment);
            }

            if Uuid::from(user_id).is_nil() {
                return Err(Error::InitialMemberNotFound);
            }
        }
    }

    if !roles.iter().any(|role| {
        matches!(role.definition, InitialRoleDefinition::Template { template_id } if template_id == RoleTemplateId::PRESIDENT)
            && !role.user_ids.is_empty()
    }) {
        return Err(Error::InitialPresidentRequired);
    }

    Ok(roles)
}
