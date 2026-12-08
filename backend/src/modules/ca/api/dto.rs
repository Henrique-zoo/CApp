//! Contratos JSON (DTOs) do módulo de Centros Acadêmicos.
//!
//! Os DTOs de catálogo e criação ligam o seletor e o formulário de CA aos
//! serviços de aplicação. Os DTOs de mandatos e enquetes representam os dados
//! públicos depois do cadastro, durante a gestão do CA.

use std::collections::HashSet;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::ca::{
    application::{
        AcademicCenterSummary, InitialMemberOption,
        commands::{
            ConfigureInitialAcademicCenterCommand, InitialManagement, InitialMandate, InitialRole,
            InitialRoleDefinition,
        },
        ports::ManagementAssignment,
        services::academic_centers::CreationOptions,
    },
    domain::{
        entities::{
            Mandate, MandateMember, Permission, PollOptionResult, PollResults, PollStatus,
            PollVote, StudentPoll,
        },
        ids::{AcademicCenterId, AccountId, CourseId, RoleId, RoleTemplateId},
    },
};

/// Filtros opcionais extraídos da query de listagem dos CAs ativos.
#[derive(Debug, Deserialize)]
pub(super) struct ListAcademicCentersParams {
    /// Trecho do nome ou da sigla.
    pub(super) search: Option<String>,
    /// Máximo de resultados na página.
    pub(super) limit: Option<u32>,
    /// Número da página. A primeira página é 1.
    pub(super) page: Option<u32>,
}

/// CA exibido no seletor, com indicação de curso quando calculada.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AcademicCenterSummaryResponse {
    /// Identificador do CA usado como contexto.
    id: Uuid,
    /// Nome oficial exibido no seletor.
    name: String,
    /// Sigla, quando cadastrada.
    acronym: Option<String>,
    /// Se o CA representa o curso verificado, quando a consulta calcula essa relação.
    #[serde(skip_serializing_if = "Option::is_none")]
    represents_course: Option<bool>,
    /// Permissões efetivas da conta, incluídas na consulta do contexto pelo ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) permissions: Option<Vec<&'static str>>,
    /// Cursos representados pelo CA, incluídos na consulta pelo ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) courses: Option<Vec<String>>,
}

impl From<AcademicCenterSummary> for AcademicCenterSummaryResponse {
    /// Preserva o resumo retornado pelo catálogo sem expor a entidade completa.
    fn from(summary: AcademicCenterSummary) -> Self {
        Self {
            id: summary.id,
            name: summary.name,
            acronym: summary.acronym,
            represents_course: summary.represents_course,
            permissions: None,
            courses: None,
        }
    }
}

/// Dados do formulário de CA, sem instituição ou autoria declaradas pelo cliente.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CreateAcademicCenterRequest {
    /// Nome oficial informado no cadastro.
    name: String,
    /// Sigla opcional.
    acronym: Option<String>,
    /// Descrição institucional opcional. O valor omitido é vazio.
    #[serde(default)]
    description: String,
    /// Cursos escolhidos no catálogo da instituição.
    course_ids: Vec<CourseId>,
    /// Cargos solicitados e integrantes indicados para a gestão inicial.
    initial_management: InitialManagementRequest,
    /// Datas do mandato registrado junto com o Centro Acadêmico.
    initial_mandate: InitialMandatePeriodRequest,
}

/// Nome público e composição da gestão cadastrada no primeiro mandato.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct InitialManagementRequest {
    name: Option<String>,
    roles: Vec<InitialRoleRequest>,
}

/// Datas civis do primeiro mandato, independentes da criação do CA no app.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct InitialMandatePeriodRequest {
    start_date: NaiveDate,
    end_date: NaiveDate,
}

impl From<CreateAcademicCenterRequest> for ConfigureInitialAcademicCenterCommand {
    /// Transfere os dados JSON para o caso de uso. A validação do contexto fica no serviço.
    fn from(request: CreateAcademicCenterRequest) -> Self {
        Self {
            name: request.name,
            acronym: request.acronym,
            description: request.description,
            course_ids: request.course_ids,
            initial_management: InitialManagement {
                name: request.initial_management.name,
                roles: request
                    .initial_management
                    .roles
                    .into_iter()
                    .map(InitialRole::from)
                    .collect(),
            },
            initial_mandate: InitialMandate {
                start_date: request.initial_mandate.start_date,
                end_date: request.initial_mandate.end_date,
            },
        }
    }
}

/// Define um cargo e indica os UUIDs das contas que o ocuparão.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InitialRoleRequest {
    /// Modelo padrão ou definição de um cargo personalizado.
    definition: InitialRoleDefinitionRequest,
    /// UUIDs das contas que receberão o cargo.
    user_ids: Vec<AccountId>,
}

/// A propriedade JSON `kind` distingue um modelo padrão de um cargo personalizado.
#[derive(Debug, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum InitialRoleDefinitionRequest {
    /// Cria um cargo usando o nome e as permissões do modelo.
    Template {
        /// Modelo oferecido nas opções de cadastro.
        template_id: RoleTemplateId,
    },
    /// Cria um cargo específico da nova gestão.
    Custom {
        /// Nome escolhido para o cargo.
        name: String,
        /// Permissões de gestão escolhidas para o cargo.
        permissions: HashSet<Permission>,
        /// Limite de ocupantes ativos por gestão. O padrão é uma pessoa.
        #[serde(default = "default_max_members")]
        max_members: i32,
    },
}

fn default_max_members() -> i32 {
    1
}

impl From<InitialRoleRequest> for InitialRole {
    /// Converte a variante do JSON e preserva as contas a vincular.
    fn from(request: InitialRoleRequest) -> Self {
        let definition = match request.definition {
            InitialRoleDefinitionRequest::Template { template_id } => {
                InitialRoleDefinition::Template { template_id }
            }
            InitialRoleDefinitionRequest::Custom {
                name,
                permissions,
                max_members,
            } => InitialRoleDefinition::Custom {
                name,
                permissions,
                max_members,
            },
        };

        Self {
            definition,
            user_ids: request.user_ids,
        }
    }
}

/// Identificador definitivo do CA após a confirmação da transação.
#[derive(Debug, Serialize)]
pub(super) struct CreateAcademicCenterResponse {
    /// UUID retornado pelo PostgreSQL ao criar o CA.
    pub(super) id: AcademicCenterId,
}

/// Opções de catálogo e gestão para um cadastro de CA.
#[derive(Debug, Serialize)]
pub(super) struct CreationOptionsResponse {
    /// Cursos que o CA pode representar.
    courses: Vec<CourseOptionResponse>,
    /// Cargos padrão e exigências de preenchimento.
    templates: Vec<RoleTemplateResponse>,
    /// Permissões exibidas ao criar cargos personalizados.
    permissions: Vec<RolePermissionResponse>,
}

/// Curso ofertado que pode ser selecionado no formulário.
#[derive(Debug, Serialize)]
struct CourseOptionResponse {
    /// UUID enviado na seleção dos cursos.
    id: CourseId,
    /// Nome de exibição do curso no CApp.
    name: String,
}

/// Modelo de cargo e sinalização de vínculo obrigatório no cadastro.
#[derive(Debug, Serialize)]
struct RoleTemplateResponse {
    /// UUID do modelo usado na requisição de criação.
    id: RoleTemplateId,
    /// Nome do cargo na gestão inicial.
    name: &'static str,
    /// Se o cargo exige pelo menos um integrante.
    required: bool,
}

/// Permissão atribuível a um cargo personalizado e seu nome de exibição.
#[derive(Debug, Serialize)]
struct RolePermissionResponse {
    /// Código JSON aceito na requisição para o cargo personalizado.
    id: Permission,
    /// Descrição da capacidade concedida.
    name: &'static str,
}

impl From<CreationOptions> for CreationOptionsResponse {
    /// Serializa IDs e textos públicos, usando a mesma permissão aceita pelo POST.
    fn from(options: CreationOptions) -> Self {
        Self {
            courses: options
                .courses
                .into_iter()
                .map(|course| CourseOptionResponse {
                    id: course.id,
                    name: course.name,
                })
                .collect(),
            templates: options
                .templates
                .into_iter()
                .map(|template| RoleTemplateResponse {
                    id: template.id,
                    name: template.name,
                    required: template.required,
                })
                .collect(),
            permissions: options
                .permissions
                .into_iter()
                .map(|permission| RolePermissionResponse {
                    id: permission,
                    name: permission.description(),
                })
                .collect(),
        }
    }
}

/// Filtro por apelido para a busca de integrantes da gestão.
#[derive(Debug, Deserialize)]
pub(super) struct InitialMembersParams {
    /// Trecho do apelido. A ausência do termo equivale a uma busca vazia.
    #[serde(default)]
    pub(super) search: String,
}

/// Identifica uma conta pelo UUID interno e pelo apelido público.
#[derive(Debug, Serialize)]
pub(super) struct InitialMemberResponse {
    /// UUID da conta interna para uso na atribuição do cargo.
    id: AccountId,
    /// Apelido público exibido nos resultados da busca.
    nickname: String,
}

impl From<InitialMemberOption> for InitialMemberResponse {
    /// Publica o apelido e o identificador que o formulário usa no POST.
    fn from(member: InitialMemberOption) -> Self {
        Self {
            id: member.id,
            nickname: member.nickname,
        }
    }
}

/// Corpo da requisição de configuração inicial do mandato da gestão.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConfigureInitialMandateRequest {
    /// Data de início do mandato da gestão (AAAA-MM-DD).
    pub start_date: NaiveDate,
    /// Data de término do mandato da gestão (AAAA-MM-DD), estritamente posterior ao início.
    pub end_date: NaiveDate,
    /// Título opcional representativo da chapa ou gestão.
    #[serde(default)]
    pub title: Option<String>,
}
/// Corpo da requisição para transição de gestão com preservação do histórico.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TransitionMandateRequest {
    /// Data de início do novo mandato (AAAA-MM-DD).
    pub start_date: NaiveDate,
    /// Data de término do novo mandato (AAAA-MM-DD).
    pub end_date: NaiveDate,
    /// Título opcional representativo da nova chapa ou gestão.
    #[serde(default)]
    pub title: Option<String>,
    /// Contas e cargos existentes que comporão a gestão sucessora.
    #[serde(default)]
    pub assignments: Vec<ManagementAssignmentRequest>,
}

/// Vínculo inicial de uma conta a um cargo já existente no CA.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ManagementAssignmentRequest {
    user_id: AccountId,
    role_id: RoleId,
}

impl From<ManagementAssignmentRequest> for ManagementAssignment {
    fn from(request: ManagementAssignmentRequest) -> Self {
        Self {
            account_id: request.user_id,
            role_id: request.role_id,
        }
    }
}
/// Corpo da requisição para vincular um integrante à gestão.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AddMandateMemberRequest {
    /// Nome do integrante.
    pub name: String,
    /// Cargo exercido na gestão.
    pub role: String,
    /// Identificador opcional da conta de usuário correspondente no sistema.
    #[serde(default)]
    pub user_id: Option<Uuid>,
}
/// Resposta pública representando um integrante da gestão e sua participação histórica.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MandateMemberResponse {
    /// Identificador único do vínculo do integrante.
    pub id: Uuid,
    /// Identificador opcional da conta de usuário no aplicativo.
    pub user_id: Option<Uuid>,
    /// Nome do integrante.
    pub name: String,
    /// Cargo exercido na gestão.
    pub role: String,
    /// Indica se o vínculo do integrante permanece ativo na gestão.
    pub is_active: bool,
    /// Instante UTC de início da vinculação.
    pub joined_at: DateTime<Utc>,
    /// Instante UTC de encerramento do vínculo, se aplicável.
    pub left_at: Option<DateTime<Utc>>,
}
impl From<MandateMember> for MandateMemberResponse {
    fn from(member: MandateMember) -> Self {
        Self {
            id: member.id(),
            user_id: member.user_id(),
            name: member.name().to_string(),
            role: member.role().to_string(),
            is_active: member.is_active(),
            joined_at: member.joined_at(),
            left_at: member.left_at(),
        }
    }
}
/// Resposta pública contendo as informações, duração e integrantes do mandato de gestão.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MandateResponse {
    /// Identificador único do mandato.
    pub id: Uuid,
    /// Identificador do Centro Acadêmico correspondente.
    pub academic_center_id: Uuid,
    /// Identificador do usuário que registrou a configuração inicial do mandato.
    pub created_by_id: Uuid,
    /// Título ou nome da chapa/gestão, se informado.
    pub title: Option<String>,
    /// Data de início do período do mandato (AAAA-MM-DD).
    pub start_date: NaiveDate,
    /// Data de término do período do mandato (AAAA-MM-DD).
    pub end_date: NaiveDate,
    /// Alias para a data de início (AAAA-MM-DD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<NaiveDate>,
    /// Alias para a data de término (AAAA-MM-DD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<NaiveDate>,
    /// Situação operacional do mandato ('active', 'concluded', 'archived').
    pub status: String,
    /// Instante UTC de encerramento/conclusão da gestão, se houver.
    pub concluded_at: Option<DateTime<Utc>>,
    /// Duração do mandato em dias calculada a partir das datas persistidas.
    pub duration_in_days: i64,
    /// Composição de integrantes e cargos associados ao mandato.
    #[serde(default)]
    pub members: Vec<MandateMemberResponse>,
    /// Instante UTC de criação do registro.
    pub created_at: DateTime<Utc>,
    /// Instante UTC da última modificação do registro.
    pub updated_at: DateTime<Utc>,
}
impl From<Mandate> for MandateResponse {
    fn from(mandate: Mandate) -> Self {
        let start = mandate.start_date();
        let end = mandate.end_date();
        let members = mandate
            .members()
            .iter()
            .cloned()
            .map(MandateMemberResponse::from)
            .collect();

        Self {
            id: mandate.id(),
            academic_center_id: mandate.academic_center_id(),
            created_by_id: mandate.created_by_id(),
            title: mandate.management_name().map(String::from),
            start_date: start,
            end_date: end,
            starts_at: Some(start),
            ends_at: Some(end),
            status: mandate.status().as_str().to_string(),
            concluded_at: mandate.concluded_at(),
            duration_in_days: mandate.duration_in_days(),
            members,
            created_at: mandate.created_at(),
            updated_at: mandate.updated_at(),
        }
    }
}
/// Corpo da requisição para cadastrar uma nova consulta estudantil.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePollRequest {
    /// Título oficial da consulta/proposta.
    pub title: String,
    /// Descrição detalhada ou texto da proposta (opcional).
    #[serde(default)]
    pub description: Option<String>,
    /// Lista de opções de voto disponíveis (mínimo de 2 opções distintas).
    pub options: Vec<String>,
    /// Início do período de votação (opcional, padrão: instante da criação).
    #[serde(default)]
    pub starts_at: Option<DateTime<Utc>>,
    /// Término do período de votação (opcional).
    #[serde(default)]
    pub ends_at: Option<DateTime<Utc>>,
    /// Público-alvo / critério de elegibilidade (opcional, padrão: "all_students").
    #[serde(default)]
    pub target_audience: Option<String>,
    /// Modalidade de votação ('identified' ou 'secret', padrão: 'identified').
    #[serde(default)]
    pub vote_modality: Option<String>,
    /// Ativa a discussão para o público informado.
    pub discussion_audience: Option<String>,
    /// Público para abrir a proposta, padrão instituição.
    pub access_audience: Option<String>,
    /// Público para ler as contagens, padrão instituição.
    pub results_audience: Option<String>,
}
/// Corpo da requisição para registrar um voto na enquete.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VotePollRequest {
    /// Identificador único da opção de voto escolhida.
    pub option_id: Uuid,
}
/// Representação JSON de uma opção de voto com sua respectiva apuração.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollOptionResponse {
    /// Identificador único da opção.
    pub id: Uuid,
    /// Texto descritivo da opção de voto.
    pub title: String,
    /// Ordem de exibição da opção.
    pub order: i32,
    /// Quantidade de votos recebidos pela opção.
    pub vote_count: i64,
    /// Percentual apurado em relação ao total de votos (0.0 a 100.0).
    pub percentage: f64,
}
impl From<&PollOptionResult> for PollOptionResponse {
    fn from(r: &PollOptionResult) -> Self {
        Self {
            id: r.id,
            title: r.title.clone(),
            order: r.order,
            vote_count: r.vote_count,
            percentage: r.percentage,
        }
    }
}
/// Representação JSON de uma consulta estudantil com seus resultados apurados.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollResponse {
    /// Identificador único da consulta.
    pub id: Uuid,
    /// Identificador do Centro Acadêmico.
    pub academic_center_id: Uuid,
    /// Identificador do gestor criador da consulta.
    pub created_by_id: Uuid,
    /// Título oficial da consulta.
    pub title: String,
    /// Descrição ou proposta (se houver).
    pub description: Option<String>,
    /// Público-alvo configurado.
    pub target_audience: String,
    /// Modalidade de voto ('identified' ou 'secret').
    pub vote_modality: String,
    /// Público da discussão quando ela está habilitada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discussion_audience: Option<String>,
    /// Público para abrir a proposta.
    pub access_audience: String,
    /// Público para ler as contagens.
    pub results_audience: String,
    /// Indica se a resposta inclui contagens reais para a conta.
    pub results_visible: bool,
    /// Início do período de votação.
    pub starts_at: DateTime<Utc>,
    /// Término do período de votação (se definido).
    pub ends_at: Option<DateTime<Utc>>,
    /// Situação da consulta ('open' ou 'closed').
    pub status: String,
    /// Total de votos depositados na consulta.
    pub total_votes: i64,
    /// Indica se a própria conta já votou. Incluído ao consultar os detalhes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_voted: Option<bool>,
    /// Elegibilidade acadêmica da conta, incluída nos detalhes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eligible_to_vote: Option<bool>,
    /// Opções de voto e apuração de resultados.
    pub options: Vec<PollOptionResponse>,
    /// Instante de criação da consulta.
    pub created_at: DateTime<Utc>,
    /// Instante da última atualização.
    pub updated_at: DateTime<Utc>,
    /// Instante de encerramento da consulta (se encerrada).
    pub closed_at: Option<DateTime<Utc>>,
    /// Gestor que encerrou a consulta (se aplicável).
    pub closed_by_id: Option<Uuid>,
}
impl PollResponse {
    /// Constrói o DTO a partir da entidade e dos resultados apurados.
    pub fn from_entity_and_results(poll: &StudentPoll, results: &PollResults) -> Self {
        let hidden = poll.vote_modality() == "secret"
            && poll.status() == PollStatus::Open
            && poll.ends_at().is_none_or(|end| end > Utc::now());
        let empty;
        let results = if hidden {
            empty = poll.tally_results(&std::collections::HashMap::new());
            &empty
        } else {
            results
        };
        let options = results
            .options
            .iter()
            .map(PollOptionResponse::from)
            .collect();

        Self {
            id: poll.id(),
            academic_center_id: poll.academic_center_id(),
            created_by_id: poll.created_by_id(),
            title: poll.title().to_string(),
            description: poll.description().map(str::to_string),
            target_audience: poll.target_audience().to_string(),
            vote_modality: poll.vote_modality().to_string(),
            discussion_audience: poll.discussion_audience().map(str::to_owned),
            access_audience: poll.access_audience().to_owned(),
            results_audience: poll.results_audience().to_owned(),
            results_visible: !hidden,
            starts_at: poll.starts_at(),
            ends_at: poll.ends_at(),
            status: poll.status().to_string(),
            total_votes: results.total_votes,
            has_voted: None,
            eligible_to_vote: None,
            options,
            created_at: poll.created_at(),
            updated_at: poll.updated_at(),
            closed_at: poll.closed_at(),
            closed_by_id: poll.closed_by_id(),
        }
    }

    /// Oculta as contagens sem retirar a descrição ou as opções de voto.
    pub fn hide_results(&mut self) {
        self.results_visible = false;
        self.total_votes = 0;
        for option in &mut self.options {
            option.vote_count = 0;
            option.percentage = 0.0;
        }
    }
}
/// Representação JSON do comprovante de depósito de voto.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoteResponse {
    /// Identificador do registro de voto.
    pub id: Uuid,
    /// Identificador da consulta votada.
    pub poll_id: Uuid,
    /// Identificador da opção escolhida.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_id: Option<Uuid>,
    /// Identificador do estudante votante.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<Uuid>,
    /// Instante do voto.
    pub voted_at: DateTime<Utc>,
}
impl From<&PollVote> for VoteResponse {
    fn from(v: &PollVote) -> Self {
        Self {
            id: v.id(),
            poll_id: v.poll_id(),
            option_id: Some(v.option_id()),
            user_id: Some(v.user_id()),
            voted_at: v.voted_at(),
        }
    }
}
