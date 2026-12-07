//! Portas de persistência e integração do módulo de demandas.
//!
//! Define os contratos abstratos utilizados pelos casos de uso para persistir
//! demandas e consultar vínculos acadêmicos e representatividade do CA.

use crate::modules::demands::application::error::AffiliationError;
use crate::modules::demands::application::error::DemandRepositoryError;
use crate::modules::demands::domain::entities::Demand;
use crate::modules::demands::domain::entities::DemandComment;
use crate::modules::demands::domain::entities::DemandForum;
use crate::modules::demands::domain::entities::DemandNotification;
use crate::modules::demands::domain::entities::DemandStatus;
use uuid::Uuid;
/// Critérios de filtragem para listagem de demandas no repositório.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemandFilter {
    /// Centro Acadêmico obrigatório (garante isolamento estrito entre CAs).
    pub academic_center_id: Uuid,
    /// Fórum específico opcional (ex: apenas `physical_space` ou `institutional`).
    pub forum: Option<DemandForum>,
    /// Status específico opcional (ex: apenas `open`).
    pub status: Option<DemandStatus>,
    /// Autor específico opcional (utilizado para filtragem de demandas próprias).
    pub author_id: Option<Uuid>,
    /// Limite máximo de registros retornados.
    pub limit: Option<usize>,
    /// Deslocamento inicial de registros.
    pub offset: Option<usize>,
}
/// Contrato de persistência para entidades e histórico de demandas.
#[async_trait::async_trait]
pub trait DemandRepository: Send + Sync {
    /// Cria e persiste uma nova demanda e seu registro inicial no histórico de status de forma transacional.
    async fn create(&self, demand: &Demand) -> Result<(), DemandRepositoryError>;

    /// Localiza uma demanda por seu identificador único estável.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Demand>, DemandRepositoryError>;

    /// Lista e filtra demandas persistidas de acordo com os critérios fornecidos.
    async fn list(&self, filter: &DemandFilter) -> Result<Vec<Demand>, DemandRepositoryError>;

    /// Atualiza o status, data de modificação e histórico de uma demanda existente.
    async fn update(&self, demand: &Demand) -> Result<(), DemandRepositoryError>;
}
#[async_trait::async_trait]
impl<T: DemandRepository + ?Sized> DemandRepository for &T {
    async fn create(&self, demand: &Demand) -> Result<(), DemandRepositoryError> {
        (**self).create(demand).await
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Demand>, DemandRepositoryError> {
        (**self).find_by_id(id).await
    }

    async fn list(&self, filter: &DemandFilter) -> Result<Vec<Demand>, DemandRepositoryError> {
        (**self).list(filter).await
    }

    async fn update(&self, demand: &Demand) -> Result<(), DemandRepositoryError> {
        (**self).update(demand).await
    }
}
/// Contrato de persistência para comentários e interações em demandas.
#[async_trait::async_trait]
pub trait DemandCommentRepository: Send + Sync {
    /// Cria e persiste um novo comentário em uma demanda.
    async fn create(&self, comment: &DemandComment) -> Result<(), DemandRepositoryError>;

    /// Lista todos os comentários de uma demanda em ordem cronológica ascendente (`created_at ASC, id ASC`).
    async fn list_by_demand_id(
        &self,
        demand_id: Uuid,
    ) -> Result<Vec<DemandComment>, DemandRepositoryError>;
}
#[async_trait::async_trait]
impl<T: DemandCommentRepository + ?Sized> DemandCommentRepository for &T {
    async fn create(&self, comment: &DemandComment) -> Result<(), DemandRepositoryError> {
        (**self).create(comment).await
    }

    async fn list_by_demand_id(
        &self,
        demand_id: Uuid,
    ) -> Result<Vec<DemandComment>, DemandRepositoryError> {
        (**self).list_by_demand_id(demand_id).await
    }
}
/// Representa a fotografia de vínculo do estudante e do Centro Acadêmico consultada pelos casos de uso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcademicAffiliation {
    /// Indica se o Centro Acadêmico existe no cadastro.
    pub academic_center_exists: bool,

    /// Indica se o Centro Acadêmico está com status ativo.
    pub academic_center_active: bool,

    /// Indica se o autor possui vínculo estudantil ativo na instituição de ensino.
    pub has_active_student_membership: bool,

    /// Curso do estudante informado institucionalmente, se houver.
    pub student_course: Option<String>,

    /// Cursos oficialmente representados pelo Centro Acadêmico.
    pub ca_represented_courses: Vec<String>,

    /// Indica se o autor integra a diretoria/gestão do Centro Acadêmico em questão.
    pub is_ca_manager: bool,
}
impl AcademicAffiliation {
    /// Cria uma nova estrutura de vínculo acadêmico para o contexto do CA.
    pub fn new(
        academic_center_exists: bool,
        academic_center_active: bool,
        has_active_student_membership: bool,
        student_course: Option<String>,
        ca_represented_courses: Vec<String>,
        is_ca_manager: bool,
    ) -> Self {
        Self {
            academic_center_exists,
            academic_center_active,
            has_active_student_membership,
            student_course,
            ca_represented_courses,
            is_ca_manager,
        }
    }

    /// Verifica se o curso informado é representado pelo Centro Acadêmico.
    ///
    /// A comparação normaliza espaços e não diferencia maiúsculas e minúsculas.
    pub fn ca_represents_course(&self, course_name: &str) -> bool {
        let target = course_name
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if target.is_empty() {
            return false;
        }

        self.ca_represented_courses.iter().any(|represented| {
            represented
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase()
                == target
        })
    }
}
/// Contrato para verificação de vínculo estudantil e representação do curso pelo CA.
#[async_trait::async_trait]
pub trait AcademicAffiliationPort: Send + Sync {
    /// Consulta os dados de vínculo e autorização do autor em relação ao Centro Acadêmico alvo.
    async fn get_affiliation(
        &self,
        author_id: Uuid,
        academic_center_id: Uuid,
    ) -> Result<AcademicAffiliation, AffiliationError>;
}
#[async_trait::async_trait]
impl<T: AcademicAffiliationPort + ?Sized> AcademicAffiliationPort for &T {
    async fn get_affiliation(
        &self,
        author_id: Uuid,
        academic_center_id: Uuid,
    ) -> Result<AcademicAffiliation, AffiliationError> {
        (**self)
            .get_affiliation(author_id, academic_center_id)
            .await
    }
}
/// Contrato de persistência para notificações de demandas acadêmicas e de espaço físico.
#[async_trait::async_trait]
pub trait DemandNotificationRepository: Send + Sync {
    /// Persiste uma nova notificação de demanda.
    async fn create(&self, notification: &DemandNotification) -> Result<(), DemandRepositoryError>;

    /// Localiza uma notificação por seu identificador único estável.
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<DemandNotification>, DemandRepositoryError>;

    /// Lista notificações destinadas a um estudante específico com paginação e filtro opcional por não lidas.
    async fn list_by_recipient(
        &self,
        recipient_user_id: Uuid,
        unread_only: bool,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Result<Vec<DemandNotification>, DemandRepositoryError>;

    /// Atualiza o estado da notificação (ex.: registro de leitura).
    async fn update(&self, notification: &DemandNotification) -> Result<(), DemandRepositoryError>;
}
#[async_trait::async_trait]
impl<T: DemandNotificationRepository + ?Sized> DemandNotificationRepository for &T {
    async fn create(&self, notification: &DemandNotification) -> Result<(), DemandRepositoryError> {
        (**self).create(notification).await
    }

    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<DemandNotification>, DemandRepositoryError> {
        (**self).find_by_id(id).await
    }

    async fn list_by_recipient(
        &self,
        recipient_user_id: Uuid,
        unread_only: bool,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Result<Vec<DemandNotification>, DemandRepositoryError> {
        (**self)
            .list_by_recipient(recipient_user_id, unread_only, limit, offset)
            .await
    }

    async fn update(&self, notification: &DemandNotification) -> Result<(), DemandRepositoryError> {
        (**self).update(notification).await
    }
}
/// Implementação no-op de conveniência para casos onde notificações não são capturadas.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoopNotificationRepository;
#[async_trait::async_trait]
impl DemandNotificationRepository for NoopNotificationRepository {
    async fn create(
        &self,
        _notification: &DemandNotification,
    ) -> Result<(), DemandRepositoryError> {
        Ok(())
    }

    async fn find_by_id(
        &self,
        _id: Uuid,
    ) -> Result<Option<DemandNotification>, DemandRepositoryError> {
        Ok(None)
    }

    async fn list_by_recipient(
        &self,
        _recipient_user_id: Uuid,
        _unread_only: bool,
        _limit: Option<usize>,
        _offset: Option<usize>,
    ) -> Result<Vec<DemandNotification>, DemandRepositoryError> {
        Ok(Vec::new())
    }

    async fn update(
        &self,
        _notification: &DemandNotification,
    ) -> Result<(), DemandRepositoryError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::AcademicAffiliation;

    #[test]
    fn represented_course_requires_the_registered_course_name() {
        let affiliation = AcademicAffiliation::new(
            true,
            true,
            true,
            Some("Engenharia de Software".to_owned()),
            vec!["Engenharia de Software".to_owned()],
            false,
        );

        assert!(affiliation.ca_represents_course("  engenharia  de software "));
        assert!(!affiliation.ca_represents_course("Software"));
        assert!(!affiliation.ca_represents_course("Engenharia de Software Aplicada"));
    }
}
