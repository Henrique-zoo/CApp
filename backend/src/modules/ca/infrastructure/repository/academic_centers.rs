//! Persistência do cadastro e do catálogo de Centros Acadêmicos.
//!
//! Consulta CAs ativos e a oferta institucional de cursos. O cadastro grava
//! o CA, os cursos e o mandato da primeira gestão na mesma transação.

use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
    sync::{Arc, RwLock},
};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    infrastructure::database::PgDatabase,
    modules::ca::{
        application::{
            AcademicCenterCatalog, AcademicCenterCreationRepository, AcademicCenterRepository,
            AcademicCenterRepositoryError, AcademicCenterSummary, InitialMemberOption,
            InstitutionCourseRepository, InstitutionCourseRepositoryError, NewAcademicCenter,
            OfferedCourse,
        },
        domain::{
            entities::{AcademicCenter, AcademicCenterStatus, Mandate, Permission},
            ids::{AcademicCenterId, AccountId, CourseId, InstitutionId},
        },
        infrastructure::repository::{mandates, roles},
    },
};

/// Estrutura de mapeamento relacional (Row) da tabela `academic_center`.
#[derive(Debug, sqlx::FromRow)]
pub struct AcademicCenterRow {
    /// Identificador do Centro Acadêmico.
    pub id: Uuid,
    /// Identificador da instituição associada.
    pub institution_id: Uuid,
    /// Identificador do usuário criador / responsável inicial, se houver.
    pub created_by_id: Option<Uuid>,
    /// Nome oficial do Centro Acadêmico.
    pub name: String,
    /// Sigla do Centro Acadêmico (opcional).
    pub acronym: Option<String>,
    /// Descrição institucional.
    pub description: String,
    /// Status cadastral ('active' ou 'archived').
    pub status: String,
    /// Instante UTC de criação.
    pub created_at: DateTime<Utc>,
    /// Instante UTC da última modificação.
    pub updated_at: DateTime<Utc>,
}
impl AcademicCenterRow {
    /// Converte o registro SQL para a entidade de domínio [`AcademicCenter`].
    pub fn into_entity(self) -> Result<AcademicCenter, AcademicCenterRepositoryError> {
        let status = AcademicCenterStatus::from_str(&self.status)
            .map_err(|e| AcademicCenterRepositoryError::Internal(e.to_string()))?;

        AcademicCenter::reconstitute(
            self.id,
            self.institution_id,
            self.created_by_id,
            self.name,
            self.acronym,
            self.description,
            status,
            self.created_at,
            self.updated_at,
        )
        .map_err(|e| AcademicCenterRepositoryError::Internal(e.to_string()))
    }
}

#[async_trait]
impl AcademicCenterRepository for PgDatabase {
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<AcademicCenter>, AcademicCenterRepositoryError> {
        let row = sqlx::query_as::<_, AcademicCenterRow>(
            "SELECT id, institution_id, created_by_id, name, acronym, description, status, created_at, updated_at \
             FROM academic_center \
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            tracing::error!(%e, %id, "Falha ao consultar Centro Acadêmico");
            AcademicCenterRepositoryError::Internal(e.to_string())
        })?;

        row.map(AcademicCenterRow::into_entity).transpose()
    }

    async fn management_permissions(
        &self,
        center_id: Uuid,
        user_id: Uuid,
    ) -> Result<Vec<Permission>, AcademicCenterRepositoryError> {
        Ok(roles::management_permissions(&self.pool, center_id, user_id).await?)
    }

    async fn represented_course_names(
        &self,
        center_id: Uuid,
    ) -> Result<Vec<String>, AcademicCenterRepositoryError> {
        Ok(sqlx::query_scalar(
            "SELECT DISTINCT COALESCE(course.name, represented.course_name) AS name
             FROM academic_center_course represented
             JOIN academic_center center ON center.id = represented.academic_center_id
             LEFT JOIN institution_course offer
               ON offer.institution_id = center.institution_id AND offer.graph_name = represented.course_name
             LEFT JOIN course ON course.id = offer.course_id
             WHERE center.id = $1 ORDER BY name",
        )
        .bind(center_id)
        .fetch_all(&self.pool)
        .await?)
    }
}

impl From<sqlx::Error> for AcademicCenterRepositoryError {
    /// Identifica a FK de integrante para sinalizar a conta que deixou de existir.
    fn from(error: sqlx::Error) -> Self {
        if error
            .as_database_error()
            .and_then(|error| error.constraint())
            == Some("academic_center_role_assignment_user_id_fkey")
        {
            return Self::InitialMemberNotFound;
        }

        Self::Internal(error.to_string())
    }
}

#[async_trait]
impl AcademicCenterCreationRepository for PgDatabase {
    /// Gera o UUID no INSERT e usa o mesmo ID para os cursos e os cargos.
    ///
    /// A consulta que grava os vínculos trava as ofertas que deram origem aos
    /// nomes. Se um curso deixar de ser ofertado, abandonar a transação reverte
    /// o CA e os vínculos anteriores.
    async fn create(
        &self,
        academic_center: NewAcademicCenter,
    ) -> Result<AcademicCenterId, AcademicCenterRepositoryError> {
        let NewAcademicCenter {
            institution_id,
            author_id,
            name,
            acronym,
            description,
            course_ids,
            initial_management,
            initial_mandate,
        } = academic_center;
        let mut transaction = self.pool.begin().await?;

        let institution_id = Uuid::from(institution_id);
        let author_id = Uuid::from(author_id);
        let member_ids: HashSet<Uuid> = initial_management
            .roles
            .iter()
            .flat_map(|role| role.user_ids.iter().copied().map(Uuid::from))
            .collect();
        let valid_members = sqlx::query_scalar::<_, Uuid>(
            "SELECT u.id FROM app_user u
             JOIN institutional_verification v ON v.user_id = u.id
             WHERE u.id = ANY($1) AND u.status = 'active'
               AND v.institution_id = $2
               AND v.checked_at <= clock_timestamp()
               AND v.expires_at > clock_timestamp()
             FOR SHARE OF u, v",
        )
        .bind(member_ids.iter().copied().collect::<Vec<_>>())
        .bind(institution_id)
        .fetch_all(&mut *transaction)
        .await?;
        if valid_members.len() != member_ids.len() {
            return Err(AcademicCenterRepositoryError::InitialMemberNotFound);
        }

        let academic_center_id = sqlx::query_scalar::<_, Uuid>(
            "INSERT INTO academic_center
                (institution_id, created_by_id, name, acronym, description)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING id",
        )
        .bind(institution_id)
        .bind(author_id)
        .bind(name)
        .bind(acronym.as_deref())
        .bind(description)
        .fetch_one(&mut *transaction)
        .await?;

        let linked_courses = sqlx::query(
            "INSERT INTO academic_center_course (academic_center_id, course_name)
             SELECT $1, graph_name
             FROM institution_course
             WHERE institution_id = $2 AND course_id = ANY($3)
             FOR SHARE",
        )
        .bind(academic_center_id)
        .bind(institution_id)
        .bind(course_ids.as_slice())
        .execute(&mut *transaction)
        .await?
        .rows_affected();

        if linked_courses != course_ids.len() as u64 {
            return Err(AcademicCenterRepositoryError::CourseOfferUnavailable);
        }

        let mandate = Mandate::new(
            academic_center_id,
            author_id,
            initial_management.name.as_deref(),
            initial_mandate.start_date,
            initial_mandate.end_date,
        )
        .map_err(|error| AcademicCenterRepositoryError::Internal(error.to_string()))?;
        let management_id = mandates::store_mandate(&mut transaction, &mandate).await?;
        roles::create_initial_management(
            &mut transaction,
            academic_center_id,
            management_id,
            &initial_management.roles,
        )
        .await?;

        transaction.commit().await?;
        Ok(academic_center_id.into())
    }

    /// Seleciona contas ativas com vínculo vigente na instituição autenticada.
    async fn find_initial_members(
        &self,
        institution_id: InstitutionId,
        search: &str,
    ) -> Result<Vec<InitialMemberOption>, AcademicCenterRepositoryError> {
        let members = sqlx::query_as::<_, (AccountId, String)>(
            "SELECT u.id, u.nickname
             FROM app_user u
             JOIN institutional_verification v ON v.user_id = u.id
             WHERE u.status = 'active'
               AND v.institution_id = $1
               AND v.checked_at <= clock_timestamp()
               AND v.expires_at > clock_timestamp()
               AND u.nickname IS NOT NULL
               AND strpos(lower(u.nickname), lower($2)) > 0
             ORDER BY lower(u.nickname), u.id
             LIMIT 20",
        )
        .bind(Uuid::from(institution_id))
        .bind(search)
        .fetch_all(&self.pool)
        .await?;

        Ok(members
            .into_iter()
            .map(|(id, nickname)| InitialMemberOption { id, nickname })
            .collect())
    }
}

#[async_trait]
impl AcademicCenterCatalog for PgDatabase {
    async fn list_active(
        &self,
        institution_id: Uuid,
        search: &str,
        limit: u32,
        offset: i64,
        verified_course: Option<&str>,
    ) -> Result<Vec<AcademicCenterSummary>, AcademicCenterRepositoryError> {
        let centers = sqlx::query_as::<_, AcademicCenterSummary>(
            "
            SELECT id, name, acronym,
                EXISTS (
                    SELECT 1 FROM academic_center_course cc
                    WHERE cc.academic_center_id = academic_center.id
                      AND cc.course_name = $4
                ) AS represents_course
            FROM academic_center
            WHERE institution_id = $1
            AND status = 'active'
            AND (
                name ILIKE ('%' || $2 || '%')
                OR acronym ILIKE ('%' || $2 || '%')
            )
            ORDER BY
                CASE
                    WHEN name ILIKE ($2 || '%') OR acronym ILIKE ($2 || '%') THEN 0
                    ELSE 1
                END,
                represents_course DESC,
                name,
                id
            LIMIT $3 OFFSET $5
            ",
        )
        .bind(institution_id)
        .bind(search)
        .bind(i64::from(limit))
        .bind(verified_course)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .inspect_err(|error| {
            tracing::error!(%error, %institution_id, "Falha ao listar Centros Acadêmicos");
        })?;

        Ok(centers)
    }
}

impl From<sqlx::Error> for InstitutionCourseRepositoryError {
    /// Registra a causa SQL e devolve o erro do catálogo à aplicação.
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(%error, "Falha ao consultar a oferta institucional de cursos");
        Self
    }
}

#[async_trait]
impl InstitutionCourseRepository for PgDatabase {
    /// Consulta o ID e o nome de exibição a partir da oferta institucional.
    async fn list_offered_courses(
        &self,
        institution_id: InstitutionId,
    ) -> Result<Vec<OfferedCourse>, InstitutionCourseRepositoryError> {
        let courses = sqlx::query_as::<_, (CourseId, String)>(
            "SELECT c.id, c.name
             FROM institution_course AS ic
             JOIN course AS c ON c.id = ic.course_id
             WHERE ic.institution_id = $1
             ORDER BY c.name, c.id",
        )
        .bind(Uuid::from(institution_id))
        .fetch_all(&self.pool)
        .await?;

        Ok(courses
            .into_iter()
            .map(|(id, name)| OfferedCourse { id, name })
            .collect())
    }

    /// Retorna falso ao encontrar um ID sem oferta na instituição informada.
    async fn offers_all_courses(
        &self,
        institution_id: InstitutionId,
        course_ids: &[CourseId],
    ) -> Result<bool, InstitutionCourseRepositoryError> {
        let all_offered = sqlx::query_scalar::<_, bool>(
            "SELECT NOT EXISTS (
                SELECT 1
                FROM unnest($2::uuid[]) AS requested(course_id)
                WHERE NOT EXISTS (
                    SELECT 1
                    FROM institution_course AS offered
                    WHERE offered.institution_id = $1
                    AND offered.course_id = requested.course_id
                )
            )",
        )
        .bind(Uuid::from(institution_id))
        .bind(course_ids)
        .fetch_one(&self.pool)
        .await?;

        Ok(all_offered)
    }
}

/// Repositório de Centro Acadêmico em memória, thread-safe para testes.
#[derive(Debug, Default, Clone)]
pub struct InMemoryAcademicCenterRepository {
    /// Mapa em memória indexado por identificador único de Centro Acadêmico.
    pub centers: Arc<RwLock<HashMap<Uuid, AcademicCenter>>>,
}
impl InMemoryAcademicCenterRepository {
    /// Cria uma nova instância vazia.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insere ou atualiza um Centro Acadêmico em memória.
    pub fn insert(&self, ca: AcademicCenter) {
        self.centers.write().unwrap().insert(ca.id(), ca);
    }
}
#[async_trait]
impl AcademicCenterRepository for InMemoryAcademicCenterRepository {
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<AcademicCenter>, AcademicCenterRepositoryError> {
        Ok(self.centers.read().unwrap().get(&id).cloned())
    }
}
