//! Contratos de persistência e integração do módulo de Centros Acadêmicos.
//!
//! Os casos de uso dependem exclusivamente destas traits, sem acoplamento a SQLx,
//! drivers de banco de dados ou detalhes de infraestrutura HTTP.

use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fmt,
};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

use crate::modules::ca::{
    application::{
        commands::{InitialManagement, InitialMandate},
        error::{InstitutionCourseRepositoryError, MandateApplicationError, PollApplicationError},
    },
    domain::{
        entities::{
            AcademicCenter, Mandate, PollVote, StudentPoll, permission::Permission, role::Role,
            role_assignment::RoleAssignment,
        },
        ids::{AcademicCenterId, AccountId, CourseId, InstitutionId, RoleId},
    },
};

/// Erros originados nas operações de persistência de Centro Acadêmico.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcademicCenterRepositoryError {
    /// Falha técnica interna no adaptador de persistência.
    Internal(String),
    /// Uma oferta solicitada deixou de existir antes da gravação do CA.
    CourseOfferUnavailable,
    /// Uma das contas da gestão inicial não pertence à instituição ou está indisponível.
    InitialMemberNotFound,
    /// A conta autora do cadastro deixou de existir.
    AuthorNotFound,
    /// A conta autora do cadastro foi desativada antes da gravação.
    AuthorInactive,
}
impl fmt::Display for AcademicCenterRepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Internal(msg) => write!(f, "falha no repositório de Centro Acadêmico: {msg}"),
            Self::CourseOfferUnavailable => f.write_str("curso indisponível na instituição"),
            Self::InitialMemberNotFound => {
                f.write_str("integrante da gestão inicial não encontrado")
            }
            Self::AuthorNotFound => f.write_str("conta autora não encontrada"),
            Self::AuthorInactive => f.write_str("conta autora inativa"),
        }
    }
}
impl Error for AcademicCenterRepositoryError {}
/// Erros originados nas operações de persistência de mandato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MandateRepositoryError {
    /// Falha técnica interna no adaptador de persistência.
    Internal(String),
    /// Conflito de integridade relacional ou unicidade de mandato ativo.
    Conflict(String),
    /// A gestão sucessora contém vínculos inválidos ou ficou sem presidência.
    InvalidManagement,
    /// A remoção deixaria a gestão sem integrantes autorizados a administrá-la.
    LastManager,
    /// O cargo já atingiu seu limite de integrantes nesta gestão.
    RoleCapacityExceeded,
}
impl fmt::Display for MandateRepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Internal(msg) => write!(f, "falha no repositório de mandatos: {msg}"),
            Self::Conflict(msg) => write!(f, "conflito no repositório de mandatos: {msg}"),
            Self::InvalidManagement => f.write_str("gestão sucessora inválida"),
            Self::LastManager => f.write_str("a gestão precisa manter um administrador"),
            Self::RoleCapacityExceeded => f.write_str("o cargo atingiu o limite de integrantes"),
        }
    }
}

impl Error for MandateRepositoryError {}

/// Dados preparados para cadastrar um CA em uma única transação.
pub struct NewAcademicCenter {
    /// Instituição confirmada na autenticação.
    pub institution_id: InstitutionId,
    /// Conta interna identificada pela confirmação institucional.
    pub author_id: AccountId,
    /// Nome oficial validado.
    pub name: String,
    /// Sigla validada, quando informada.
    pub acronym: Option<String>,
    /// Descrição institucional validada.
    pub description: String,
    /// Cursos distintos vinculados ao novo CA.
    pub course_ids: Vec<CourseId>,
    /// Definições de cargos validadas e contas que devem ocupá-los.
    pub initial_management: InitialManagement,
    /// Datas e título validados do mandato da gestão inicial.
    pub initial_mandate: InitialMandate,
}

/// Recuperação de Centros Acadêmicos.
#[async_trait]
pub trait AcademicCenterRepository: Send + Sync {
    /// Busca um Centro Acadêmico pelo seu identificador único.
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<AcademicCenter>, AcademicCenterRepositoryError>;

    /// Permissões vigentes da conta neste CA para compor o contexto da interface.
    async fn management_permissions(
        &self,
        _center_id: Uuid,
        _user_id: Uuid,
    ) -> Result<Vec<Permission>, AcademicCenterRepositoryError> {
        Ok(Vec::new())
    }

    /// Nomes de exibição dos cursos representados pelo Centro Acadêmico.
    async fn represented_course_names(
        &self,
        _center_id: Uuid,
    ) -> Result<Vec<String>, AcademicCenterRepositoryError> {
        Ok(Vec::new())
    }
}

/// Persistência atômica do CA, dos cursos e da gestão com seu primeiro mandato.
#[async_trait]
pub trait AcademicCenterCreationRepository: Send + Sync {
    /// Grava o CA, os cursos, os cargos, a gestão e o primeiro mandato atomicamente.
    ///
    /// O banco gera o identificador e o retorna após o commit. Uma oferta
    /// removida durante o cadastro ou um vínculo inválido impede a gravação.
    async fn create(
        &self,
        academic_center: NewAcademicCenter,
    ) -> Result<AcademicCenterId, AcademicCenterRepositoryError>;

    /// Busca até vinte contas ativas da instituição que podem ser indicadas na gestão.
    ///
    /// `search` procura um trecho literal do apelido sem distinção de caixa.
    /// A resposta vem ordenada por apelido, com o UUID como desempate.
    /// Uma falha de leitura retorna erro de repositório.
    async fn find_initial_members(
        &self,
        institution_id: InstitutionId,
        search: &str,
    ) -> Result<Vec<InitialMemberOption>, AcademicCenterRepositoryError>;
}

/// Conta do CApp que pode ser indicada para a gestão inicial.
#[derive(Debug)]
pub struct InitialMemberOption {
    /// Identificador interno usado para vincular o integrante.
    pub id: AccountId,
    /// Apelido público usado para identificar o integrante na busca.
    pub nickname: String,
}

/// Curso da instituição disponível para seleção durante o cadastro de um CA.
#[derive(Debug)]
pub struct OfferedCourse {
    /// Identificador do curso no catálogo.
    pub id: CourseId,
    /// Nome de exibição adotado no CApp.
    pub name: String,
}

/// Dados de um CA exibidos no seletor de navegação.
#[derive(Debug, sqlx::FromRow)]
pub struct AcademicCenterSummary {
    /// Identificador do contexto usado nas requisições.
    pub id: Uuid,
    /// Nome do CA.
    pub name: String,
    /// Sigla, quando cadastrada.
    pub acronym: Option<String>,
    /// Indicação do vínculo com o curso quando devolvido em uma busca.
    pub represents_course: Option<bool>,
}

/// Consulta da lista de CAs disponíveis para navegação.
#[async_trait]
pub trait AcademicCenterCatalog: Send + Sync {
    /// Lista até `limit` CAs ativos que correspondem à busca por nome ou sigla,
    /// pulando `offset` resultados da mesma ordenação.
    async fn list_active(
        &self,
        institution_id: Uuid,
        search: &str,
        limit: u32,
        offset: i64,
        verified_course: Option<&str>,
    ) -> Result<Vec<AcademicCenterSummary>, AcademicCenterRepositoryError>;
}

/// Contrato de persistência para armazenamento e consulta de mandatos de gestão.
#[async_trait]
pub trait MandateRepository: Send + Sync {
    /// Persiste um novo mandato de gestão ou atualiza suas informações.
    async fn save(&self, mandate: &Mandate) -> Result<(), MandateRepositoryError>;

    /// Conclui o mandato anterior e cadastra o sucessor com seus integrantes
    /// na mesma transação. Uma falha preserva a gestão anterior ativa.
    async fn save_transition(
        &self,
        previous: Option<&Mandate>,
        successor: &Mandate,
        assignments: &[ManagementAssignment],
    ) -> Result<Mandate, MandateRepositoryError>;

    /// Recupera um mandato pelo seu identificador único.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Mandate>, MandateRepositoryError>;

    /// Recupera o mandato atualmente ativo de um Centro Acadêmico, se houver.
    async fn find_active_by_academic_center_id(
        &self,
        academic_center_id: Uuid,
    ) -> Result<Option<Mandate>, MandateRepositoryError>;

    /// Lista todos os mandatos (histórico) associados a um Centro Acadêmico.
    async fn find_all_by_academic_center_id(
        &self,
        academic_center_id: Uuid,
    ) -> Result<Vec<Mandate>, MandateRepositoryError>;
}

/// Conta indicada para ocupar um dos cargos existentes do CA na próxima gestão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ManagementAssignment {
    /// Conta do integrante que assumirá o cargo.
    pub account_id: AccountId,
    /// Cargo do catálogo do próprio CA.
    pub role_id: RoleId,
}
/// Contrato de verificação de autorização de gestão no Centro Acadêmico.
#[async_trait]
pub trait AcademicCenterAuthorizationPort: Send + Sync {
    /// Determina se o usuário possui permissão administrativa no Centro Acadêmico indicado.
    async fn is_user_permitted(
        &self,
        user_id: Uuid,
        ca: &AcademicCenter,
    ) -> Result<bool, MandateApplicationError>;

    /// Verifica a permissão específica para registrar a gestão sucessora.
    async fn can_transition(
        &self,
        user_id: Uuid,
        ca: &AcademicCenter,
    ) -> Result<bool, MandateApplicationError> {
        self.is_user_permitted(user_id, ca).await
    }
}
/// Política padrão de autorização: o criador / responsável inicial do CA possui autorização.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultAcademicCenterAuthorization;
#[async_trait]
impl AcademicCenterAuthorizationPort for DefaultAcademicCenterAuthorization {
    async fn is_user_permitted(
        &self,
        user_id: Uuid,
        ca: &AcademicCenter,
    ) -> Result<bool, MandateApplicationError> {
        Ok(ca.created_by_id() == Some(user_id))
    }
}
/// Erros originados nas operações de persistência de consultas e enquetes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PollRepositoryError {
    /// Falha técnica interna no adaptador de persistência.
    Internal(String),
    /// Conflito de integridade relacional ou voto duplicado.
    Conflict(String),
    /// Recurso não encontrado no repositório.
    NotFound(String),
    /// A consulta foi encerrada antes da gravação.
    Closed,
    /// Um voto concorrente da mesma conta já foi confirmado.
    DuplicateVote {
        /// Consulta em que a conta já votou.
        poll_id: Uuid,
        /// Conta que já registrou voto.
        user_id: Uuid,
    },
}
impl fmt::Display for PollRepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Internal(msg) => write!(f, "falha no repositório de enquetes: {msg}"),
            Self::Conflict(msg) => write!(f, "conflito no repositório de enquetes: {msg}"),
            Self::NotFound(msg) => write!(f, "não encontrado no repositório de enquetes: {msg}"),
            Self::Closed => f.write_str("consulta encerrada"),
            Self::DuplicateVote { .. } => f.write_str("voto duplicado"),
        }
    }
}
impl Error for PollRepositoryError {}
/// Contrato de persistência para consultas, enquetes e votos estudantis.
#[async_trait]
pub trait PollRepository: Send + Sync {
    /// Persiste uma nova consulta estudantil com suas opções de voto.
    async fn save(&self, poll: &StudentPoll) -> Result<(), PollRepositoryError>;

    /// Recupera uma consulta estudantil pelo seu identificador único.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StudentPoll>, PollRepositoryError>;

    /// Lista todas as consultas associadas a um Centro Acadêmico.
    async fn find_all_by_ca_id(&self, ca_id: Uuid)
    -> Result<Vec<StudentPoll>, PollRepositoryError>;

    /// Persiste um novo registro de voto na enquete.
    async fn save_vote(&self, vote: &PollVote) -> Result<(), PollRepositoryError>;

    /// Verifica se um estudante já votou na consulta informada.
    async fn has_user_voted(
        &self,
        poll_id: Uuid,
        user_id: Uuid,
    ) -> Result<bool, PollRepositoryError>;

    /// Apura a contagem de votos agrupada por opção para a consulta indicada.
    async fn count_votes_by_option(
        &self,
        poll_id: Uuid,
    ) -> Result<HashMap<Uuid, i64>, PollRepositoryError>;

    /// Recupera todos os votos registrados para a consulta indicada.
    async fn find_votes_by_poll_id(
        &self,
        poll_id: Uuid,
    ) -> Result<Vec<PollVote>, PollRepositoryError>;

    /// Encerra a consulta e atualiza o seu registro de encerramento.
    async fn close_poll(
        &self,
        poll_id: Uuid,
        closed_by_id: Uuid,
        closed_at: DateTime<Utc>,
    ) -> Result<StudentPoll, PollRepositoryError>;
}
/// Contrato de verificação de permissões e elegibilidade nas consultas do Centro Acadêmico.
#[async_trait]
pub trait PollAuthorizationPort: Send + Sync {
    /// Determina se o usuário possui permissão administrativa no Centro Acadêmico para gerenciar consultas.
    async fn is_user_permitted_to_manage(
        &self,
        user_id: Uuid,
        ca: &AcademicCenter,
    ) -> Result<bool, PollApplicationError>;

    /// Determina se o estudante é elegível para participar/votar na consulta.
    async fn is_student_eligible_to_vote(
        &self,
        user_id: Uuid,
        poll: &StudentPoll,
    ) -> Result<bool, PollApplicationError>;
}
/// Política padrão de autorização: o criador / responsável inicial do CA possui permissão de gestão;
/// estudantes autenticados são elegíveis para enquetes direcionadas a todos os estudantes.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultPollAuthorization;
#[async_trait]
impl PollAuthorizationPort for DefaultPollAuthorization {
    async fn is_user_permitted_to_manage(
        &self,
        user_id: Uuid,
        ca: &AcademicCenter,
    ) -> Result<bool, PollApplicationError> {
        Ok(ca.created_by_id() == Some(user_id))
    }

    async fn is_student_eligible_to_vote(
        &self,
        _user_id: Uuid,
        _poll: &StudentPoll,
    ) -> Result<bool, PollApplicationError> {
        // No escopo atual de consultas estudantis, o público padrão "all_students"
        // abrange qualquer estudante autenticado do Centro Acadêmico.
        Ok(true)
    }
}
/// Erros emitidos pelas portas e casos de uso de autorização.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AuthorizationServiceError {
    /// O usuário não possui permissão para executar a operação no CA requisitado.
    #[error("Operação recusada por falta de permissão: {0}")]
    Forbidden(String),

    /// Tentativa de utilizar credenciais de um Centro Acadêmico em outro distinto.
    #[error(
        "Isolamento violado: o cargo pertence ao CA '{role_ca_id}', mas o recurso alvo é do CA '{target_ca_id}'."
    )]
    AcademicCenterMismatch {
        /// CA ao qual o cargo pertence.
        role_ca_id: Uuid,
        /// CA do recurso acessado.
        target_ca_id: Uuid,
    },

    /// O usuário não possui nenhum cargo ativo no Centro Acadêmico informado.
    #[error("O usuário '{user_id}' não possui nenhum cargo ativo no CA '{ca_id}'.")]
    NoActiveRoleInCa {
        /// Identificador do usuário.
        user_id: Uuid,
        /// Identificador do CA.
        ca_id: Uuid,
    },

    /// Falha técnica no repositório subjacente.
    #[error("Falha técnica no serviço de autorização: {0}")]
    RepositoryFailure(String),
}
/// Erros decorrentes de persistência ou recuperação de cargos.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RoleRepositoryError {
    /// Outro cargo ativo já usa esse nome neste CA.
    #[error("Já existe um cargo com esse nome.")]
    DuplicateName,
    /// O novo limite é menor que o total de integrantes em exercício.
    #[error("O cargo já tem mais integrantes do que o novo limite.")]
    CapacityBelowAssignments,
    /// Cargo não localizado.
    #[error("Cargo '{0}' não encontrado.")]
    NotFound(Uuid),

    /// Falha técnica no armazenamento de cargos.
    #[error("Falha técnica no repositório de cargos: {0}")]
    DatabaseFailure(String),
}
/// Erros decorrentes de persistência ou recuperação de vinculações de integrantes.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RoleAssignmentRepositoryError {
    /// Atribuição não localizada.
    #[error("Vinculação de cargo '{0}' não encontrada.")]
    NotFound(Uuid),

    /// A gestão já atingiu o limite de integrantes para esse cargo.
    #[error("O cargo atingiu o limite de integrantes nesta gestão.")]
    RoleCapacityExceeded,

    /// Falha técnica no armazenamento de vinculações.
    #[error("Falha técnica no repositório de vinculações: {0}")]
    DatabaseFailure(String),
}
/// Porta do serviço de autorização institucional nos Centros Acadêmicos.
#[async_trait]
pub trait AuthorizationServicePort: Send + Sync {
    /// Valida se o usuário tem a permissão requerida no CA, retornando erro detalhado em caso de recusa.
    async fn check_permission(
        &self,
        user_id: Uuid,
        ca_id: Uuid,
        permission: &Permission,
    ) -> Result<(), AuthorizationServiceError>;

    /// Retorna verdadeiro se o usuário possuir a permissão requerida no CA informado.
    async fn has_permission(
        &self,
        user_id: Uuid,
        ca_id: Uuid,
        permission: &Permission,
    ) -> Result<bool, AuthorizationServiceError>;

    /// Consolida o conjunto completo de todas as permissões ativas e derivadas do usuário no CA informado.
    async fn get_effective_permissions(
        &self,
        user_id: Uuid,
        ca_id: Uuid,
    ) -> Result<HashSet<Permission>, AuthorizationServiceError>;

    /// Lista os cargos atualmente exercidos pelo usuário no CA informado.
    async fn list_active_roles(
        &self,
        user_id: Uuid,
        ca_id: Uuid,
    ) -> Result<Vec<Role>, AuthorizationServiceError>;
}
/// Porta para repositório de cargos administrativos de Centros Acadêmicos.
#[async_trait]
pub trait RoleRepositoryPort: Send + Sync {
    /// Salva ou atualiza um cargo administrativo.
    async fn save_role(&self, role: &Role) -> Result<(), RoleRepositoryError>;

    /// Busca um cargo pelo seu identificador único.
    async fn find_role_by_id(&self, id: RoleId) -> Result<Option<Role>, RoleRepositoryError>;

    /// Lista todos os cargos vinculados a um Centro Acadêmico específico.
    async fn find_roles_by_ca_id(&self, ca_id: Uuid) -> Result<Vec<Role>, RoleRepositoryError>;

    /// Busca um cargo padrão por nome no contexto de um CA.
    async fn find_standard_role_by_name(
        &self,
        ca_id: Uuid,
        name: &str,
    ) -> Result<Option<Role>, RoleRepositoryError>;

    /// Remove um cargo administrativo do CA.
    async fn delete_role(&self, id: RoleId) -> Result<bool, RoleRepositoryError>;
}
/// Porta para repositório de vinculação de integrantes e histórico administrativo.
#[async_trait]
pub trait RoleAssignmentRepositoryPort: Send + Sync {
    /// Persiste uma nova vinculação de integrante.
    async fn save_assignment(
        &self,
        assignment: &RoleAssignment,
        max_members: i32,
    ) -> Result<(), RoleAssignmentRepositoryError>;

    /// Localiza um registro de vinculação pelo ID.
    async fn find_assignment_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<RoleAssignment>, RoleAssignmentRepositoryError>;

    /// Lista as vinculações ativas de um usuário em determinado CA.
    async fn find_active_by_user_and_ca(
        &self,
        user_id: Uuid,
        ca_id: Uuid,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError>;

    /// Lista todas as vinculações ativas de um usuário em qualquer Centro Acadêmico.
    async fn find_active_by_user(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError>;

    /// Lista o histórico integral de vinculações (ativas e revogadas) de um usuário no CA.
    async fn find_history_by_user_and_ca(
        &self,
        user_id: Uuid,
        ca_id: Uuid,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError>;

    /// Lista as vinculações ativas para um cargo específico.
    async fn find_active_by_role_id(
        &self,
        role_id: RoleId,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError>;

    /// Revoga uma vinculação pelo seu identificador, marcando a data de término sem remover o registro.
    async fn revoke_assignment(
        &self,
        id: Uuid,
        revoked_at: DateTime<Utc>,
    ) -> Result<(), RoleAssignmentRepositoryError>;
}

/// Consulta das ofertas de cursos de uma instituição.
#[async_trait]
pub trait InstitutionCourseRepository: Send + Sync {
    /// Lista os cursos ofertados pela instituição em ordem de nome de exibição.
    async fn list_offered_courses(
        &self,
        institution_id: InstitutionId,
    ) -> Result<Vec<OfferedCourse>, InstitutionCourseRepositoryError>;

    /// Verifica todos os IDs em uma consulta. Uma lista vazia retorna `true`.
    async fn offers_all_courses(
        &self,
        institution_id: InstitutionId,
        course_ids: &[CourseId],
    ) -> Result<bool, InstitutionCourseRepositoryError>;
}
