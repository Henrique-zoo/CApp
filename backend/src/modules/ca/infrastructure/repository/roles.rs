//! Repositórios e adaptadores de persistência de cargos e autorizações do CA.
//!
//! O cadastro grava os cargos e as atribuições na transação do CA. O serviço
//! de autorização consulta esses registros no PostgreSQL. Os adaptadores em
//! memória permitem exercitar as regras sem iniciar o banco.

use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{
    infrastructure::database::PgDatabase,
    modules::ca::{
        application::{
            commands::{InitialRole, InitialRoleDefinition},
            error::{MandateApplicationError, PollApplicationError},
            ports::{
                AcademicCenterAuthorizationPort, AcademicCenterRepositoryError,
                PollAuthorizationPort, RoleAssignmentRepositoryError, RoleAssignmentRepositoryPort,
                RoleRepositoryError, RoleRepositoryPort,
            },
        },
        domain::{
            entities::{
                AcademicCenter, Permission, Role, RoleAssignment, RoleAssignmentError, StudentPoll,
                role::STANDARD_ROLE_TEMPLATES,
            },
            ids::RoleId,
        },
    },
};

/// Confere se uma conta tem a permissão informada na gestão de um CA ativo.
///
/// Reúne as permissões de cargos vigentes e aplica as implicações do domínio.
/// A autoria só vale para CAs cadastrados antes da composição por cargos,
/// identificados pela ausência do cargo padrão obrigatório. Após o cadastro
/// da gestão inicial, a autoria do CA não concede nenhuma permissão.
pub(crate) async fn has_management_permission(
    pool: &PgPool,
    center_id: Uuid,
    user_id: Uuid,
    permission: Permission,
) -> Result<bool, sqlx::Error> {
    let access = sqlx::query_as::<_, (bool, Vec<String>)>(
        "SELECT
            COALESCE(c.created_by_id = $2, FALSE) AND NOT EXISTS (
                SELECT 1 FROM academic_center_role AS r
                WHERE r.academic_center_id = c.id AND r.is_mandatory
            ),
            ARRAY(
                SELECT DISTINCT unnest(r.permissions)
                FROM academic_center_role_assignment AS a
                JOIN academic_center_role AS r
                  ON r.academic_center_id = a.academic_center_id AND r.id = a.role_id
                WHERE a.academic_center_id = c.id AND a.user_id = $2
                  AND a.is_active AND r.archived_at IS NULL
            )
         FROM academic_center AS c
         WHERE c.id = $1 AND c.status = 'active'",
    )
    .bind(center_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    let Some((has_legacy_access, grants)) = access else {
        return Ok(false);
    };
    for grant in grants {
        let grant = grant
            .parse::<Permission>()
            .map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
        if permission.is_satisfied_by(&grant) {
            return Ok(true);
        }
    }

    Ok(has_legacy_access)
}

#[async_trait]
impl AcademicCenterAuthorizationPort for PgDatabase {
    /// Exige permissão de gestão para configurar ou alterar mandatos do CA.
    async fn is_user_permitted(
        &self,
        user_id: Uuid,
        ca: &AcademicCenter,
    ) -> Result<bool, MandateApplicationError> {
        has_management_permission(&self.pool, ca.id(), user_id, Permission::ManageMembers)
            .await
            .map_err(|error| MandateApplicationError::Repository(error.to_string()))
    }
}

#[async_trait]
impl PollAuthorizationPort for PgDatabase {
    /// Confere a permissão de criação e encerramento de enquetes no CA.
    async fn is_user_permitted_to_manage(
        &self,
        user_id: Uuid,
        ca: &AcademicCenter,
    ) -> Result<bool, PollApplicationError> {
        has_management_permission(&self.pool, ca.id(), user_id, Permission::CreateStudentPolls)
            .await
            .map_err(|error| PollApplicationError::Repository(error.to_string()))
    }

    /// Mantém a participação de estudantes autenticados conforme a política atual.
    async fn is_student_eligible_to_vote(
        &self,
        _user_id: Uuid,
        _poll: &StudentPoll,
    ) -> Result<bool, PollApplicationError> {
        Ok(true)
    }
}

/// Representação SQL de um cargo, com os códigos de permissão em texto.
#[derive(sqlx::FromRow)]
struct RoleRow {
    id: RoleId,
    academic_center_id: Uuid,
    name: String,
    description: Option<String>,
    is_standard: bool,
    is_mandatory: bool,
    permissions: Vec<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<RoleRow> for Role {
    type Error = RoleRepositoryError;

    /// Reconstrói o conjunto de permissões e recusa códigos desconhecidos.
    fn try_from(row: RoleRow) -> Result<Self, Self::Error> {
        let permissions = row
            .permissions
            .iter()
            .map(|permission| permission.parse::<Permission>())
            .collect::<Result<_, _>>()
            .map_err(|error| RoleRepositoryError::DatabaseFailure(error.to_string()))?;

        Ok(Self {
            id: row.id,
            academic_center_id: row.academic_center_id,
            name: row.name,
            description: row.description,
            is_standard: row.is_standard,
            is_mandatory: row.is_mandatory,
            permissions,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

impl From<sqlx::Error> for RoleRepositoryError {
    fn from(error: sqlx::Error) -> Self {
        Self::DatabaseFailure(error.to_string())
    }
}

impl From<sqlx::Error> for RoleAssignmentRepositoryError {
    fn from(error: sqlx::Error) -> Self {
        Self::DatabaseFailure(error.to_string())
    }
}

impl From<RoleAssignmentError> for AcademicCenterRepositoryError {
    fn from(error: RoleAssignmentError) -> Self {
        Self::Internal(error.to_string())
    }
}

/// Cria os cargos já validados e vincula seus integrantes na transação do CA.
///
/// `center_id` é o identificador retornado pelo PostgreSQL ao inserir o CA.
/// Cada cargo novo também recebe seu UUID do PostgreSQL, e esse UUID é usado
/// para gravar os vínculos dentro da mesma transação. `initial_management`
/// deve incluir os modelos padrão resolvidos pela aplicação.
///
/// # Erros
///
/// Propaga falhas de inserção, referência inválida de integrante ou composição
/// inconsistente. O chamador só confirma a transação após o sucesso.
pub(super) async fn create_initial_management(
    connection: &mut PgConnection,
    center_id: Uuid,
    initial_management: &[InitialRole],
) -> Result<(), AcademicCenterRepositoryError> {
    for InitialRole {
        definition,
        user_ids,
    } in initial_management
    {
        let (name, description, is_standard, is_mandatory, mut permissions) = match definition {
            InitialRoleDefinition::Template { template_id } => {
                let template = STANDARD_ROLE_TEMPLATES
                    .iter()
                    .find(|template| template.id == *template_id)
                    .ok_or_else(|| {
                        AcademicCenterRepositoryError::Internal(
                            "modelo de cargo ausente na composição da gestão inicial".to_owned(),
                        )
                    })?;
                (
                    template.name,
                    Some(template.description),
                    true,
                    template.is_mandatory,
                    template
                        .permissions
                        .iter()
                        .map(Permission::as_str)
                        .collect::<Vec<_>>(),
                )
            }
            InitialRoleDefinition::Custom { name, permissions } => (
                name.as_str(),
                None,
                false,
                false,
                permissions.iter().map(Permission::as_str).collect(),
            ),
        };
        permissions.sort_unstable();

        let role_id = sqlx::query_scalar::<_, RoleId>(
            "INSERT INTO academic_center_role
                (academic_center_id, name, description, is_standard, is_mandatory, permissions,
                 created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $7)
             RETURNING id",
        )
        .bind(center_id)
        .bind(name)
        .bind(description)
        .bind(is_standard)
        .bind(is_mandatory)
        .bind(permissions)
        .bind(Utc::now())
        .fetch_one(&mut *connection)
        .await?;

        for &user_id in user_ids {
            let assignment =
                RoleAssignment::new(Uuid::new_v4(), user_id.into(), center_id, role_id, name)?;
            store_role_assignment(connection, &assignment).await?;
        }
    }

    Ok(())
}

/// Grava um cargo cujo identificador já foi atribuído pelo chamador.
async fn store_role(connection: &mut PgConnection, role: &Role) -> Result<(), sqlx::Error> {
    let mut permissions: Vec<_> = role
        .permissions
        .iter()
        .map(|permission| permission.as_str())
        .collect();
    permissions.sort_unstable();

    sqlx::query_scalar::<_, RoleId>(
        "INSERT INTO academic_center_role
            (id, academic_center_id, name, description, is_standard, is_mandatory, permissions, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         ON CONFLICT (id) DO UPDATE SET
             name = EXCLUDED.name, description = EXCLUDED.description,
             permissions = EXCLUDED.permissions, updated_at = EXCLUDED.updated_at
         WHERE academic_center_role.academic_center_id = EXCLUDED.academic_center_id
           AND academic_center_role.archived_at IS NULL
         RETURNING id"
    )
    .bind(role.id)
    .bind(role.academic_center_id)
    .bind(&role.name)
    .bind(role.description.as_deref())
    .bind(role.is_standard)
    .bind(role.is_mandatory)
    .bind(permissions)
    .bind(role.created_at)
    .bind(role.updated_at)
    .fetch_one(connection)
    .await?;

    Ok(())
}

/// Grava um vínculo da gestão com os IDs do usuário e do cargo efetivo.
///
/// O cargo precisa pertencer ao CA e permanecer ativo durante a escrita.
/// Quando o vínculo já existe, atualiza apenas o estado e a data de revogação.
/// Retorna erro se a identidade relacional do vínculo não coincidir.
async fn store_role_assignment(
    connection: &mut PgConnection,
    assignment: &RoleAssignment,
) -> Result<(), sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO academic_center_role_assignment
            (id, user_id, academic_center_id, role_id, role_name, is_active, assigned_at, revoked_at)
         SELECT $1, $2, $3, $4, $5, $6, $7, $8
         FROM academic_center_role
         WHERE academic_center_id = $3 AND id = $4 AND archived_at IS NULL
         FOR SHARE
         ON CONFLICT (id) DO UPDATE SET
             is_active = EXCLUDED.is_active, revoked_at = EXCLUDED.revoked_at
         WHERE academic_center_role_assignment.user_id = EXCLUDED.user_id
           AND academic_center_role_assignment.academic_center_id = EXCLUDED.academic_center_id
           AND academic_center_role_assignment.role_id = EXCLUDED.role_id
         RETURNING id"
    )
    .bind(assignment.id)
    .bind(assignment.user_id)
    .bind(assignment.academic_center_id)
    .bind(assignment.role_id)
    .bind(&assignment.role_name)
    .bind(assignment.is_active)
    .bind(assignment.assigned_at)
    .bind(assignment.revoked_at)
    .fetch_one(connection)
    .await?;

    Ok(())
}

#[async_trait]
impl RoleRepositoryPort for PgDatabase {
    async fn save_role(&self, role: &Role) -> Result<(), RoleRepositoryError> {
        store_role(&mut *self.pool.acquire().await?, role).await?;
        Ok(())
    }

    async fn find_role_by_id(&self, id: RoleId) -> Result<Option<Role>, RoleRepositoryError> {
        sqlx::query_as::<_, RoleRow>(
            "SELECT * FROM academic_center_role WHERE id = $1 AND archived_at IS NULL",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .map(Role::try_from)
        .transpose()
    }

    async fn find_roles_by_ca_id(&self, ca_id: Uuid) -> Result<Vec<Role>, RoleRepositoryError> {
        sqlx::query_as::<_, RoleRow>(
            "SELECT * FROM academic_center_role WHERE academic_center_id = $1 AND archived_at IS NULL",
        )
        .bind(ca_id)
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(Role::try_from)
        .collect()
    }

    async fn find_standard_role_by_name(
        &self,
        ca_id: Uuid,
        name: &str,
    ) -> Result<Option<Role>, RoleRepositoryError> {
        sqlx::query_as::<_, RoleRow>(
            "SELECT * FROM academic_center_role
             WHERE academic_center_id = $1 AND lower(name) = lower($2)
               AND is_standard AND archived_at IS NULL",
        )
        .bind(ca_id)
        .bind(name.trim())
        .fetch_optional(&self.pool)
        .await?
        .map(Role::try_from)
        .transpose()
    }

    async fn delete_role(&self, id: RoleId) -> Result<(), RoleRepositoryError> {
        let mut transaction = self.pool.begin().await?;
        sqlx::query_scalar::<_, RoleId>(
            "SELECT id FROM academic_center_role WHERE id = $1 FOR UPDATE",
        )
        .bind(id)
        .fetch_optional(&mut *transaction)
        .await?;

        sqlx::query(
            "UPDATE academic_center_role SET archived_at = now(), updated_at = now()
             WHERE id = $1 AND NOT is_mandatory AND archived_at IS NULL
               AND NOT EXISTS (
                   SELECT 1 FROM academic_center_role_assignment WHERE role_id = $1 AND is_active
               )",
        )
        .bind(id)
        .execute(&mut *transaction)
        .await?;

        transaction.commit().await?;
        Ok(())
    }
}

#[async_trait]
impl RoleAssignmentRepositoryPort for PgDatabase {
    async fn save_assignment(
        &self,
        assignment: &RoleAssignment,
    ) -> Result<(), RoleAssignmentRepositoryError> {
        store_role_assignment(&mut *self.pool.acquire().await?, assignment).await?;
        Ok(())
    }

    async fn find_assignment_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<RoleAssignment>, RoleAssignmentRepositoryError> {
        Ok(
            sqlx::query_as("SELECT * FROM academic_center_role_assignment WHERE id = $1")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?,
        )
    }

    async fn find_active_by_user_and_ca(
        &self,
        user_id: Uuid,
        ca_id: Uuid,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError> {
        Ok(sqlx::query_as(
            "SELECT * FROM academic_center_role_assignment
             WHERE user_id = $1 AND academic_center_id = $2 AND is_active",
        )
        .bind(user_id)
        .bind(ca_id)
        .fetch_all(&self.pool)
        .await?)
    }

    async fn find_active_by_user(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError> {
        Ok(sqlx::query_as(
            "SELECT * FROM academic_center_role_assignment WHERE user_id = $1 AND is_active",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?)
    }

    async fn find_history_by_user_and_ca(
        &self,
        user_id: Uuid,
        ca_id: Uuid,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError> {
        Ok(sqlx::query_as(
            "SELECT * FROM academic_center_role_assignment
             WHERE user_id = $1 AND academic_center_id = $2 ORDER BY assigned_at, id",
        )
        .bind(user_id)
        .bind(ca_id)
        .fetch_all(&self.pool)
        .await?)
    }

    async fn find_active_by_role_id(
        &self,
        role_id: RoleId,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError> {
        Ok(sqlx::query_as(
            "SELECT * FROM academic_center_role_assignment WHERE role_id = $1 AND is_active",
        )
        .bind(role_id)
        .fetch_all(&self.pool)
        .await?)
    }

    async fn revoke_assignment(
        &self,
        id: Uuid,
        revoked_at: DateTime<Utc>,
    ) -> Result<(), RoleAssignmentRepositoryError> {
        sqlx::query_scalar::<_, Uuid>(
            "UPDATE academic_center_role_assignment
             SET is_active = false, revoked_at = COALESCE(revoked_at, $2)
             WHERE id = $1 RETURNING id",
        )
        .bind(id)
        .bind(revoked_at)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(RoleAssignmentRepositoryError::NotFound(id))?;

        Ok(())
    }
}

/// Repositório de cargos em memória, seguro para concorrência entre threads.
#[derive(Debug, Default, Clone)]
pub struct InMemoryRoleRepository {
    roles: Arc<RwLock<HashMap<RoleId, Role>>>,
}

impl InMemoryRoleRepository {
    /// Cria uma nova instância vazia do repositório de cargos em memória.
    pub fn new() -> Self {
        Self {
            roles: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Cria uma instância preenchida com os cargos padrão didáticos da UnB (CAER e CACC).
    pub fn with_didactic_roles(caer_id: Uuid, cacc_id: Uuid) -> Self {
        let mut repo = Self::new();
        let mut map = HashMap::new();

        // Cargos de CAER
        let pres_caer = Role::presidente(caer_id);
        let vice_caer = Role::vice_presidente(caer_id);
        let tes_caer = Role::tesoureiro(caer_id);
        let dir_com_caer = Role::diretor_comunicacao(caer_id);
        let dir_eve_caer = Role::diretor_eventos(caer_id);

        map.insert(pres_caer.id, pres_caer);
        map.insert(vice_caer.id, vice_caer);
        map.insert(tes_caer.id, tes_caer);
        map.insert(dir_com_caer.id, dir_com_caer);
        map.insert(dir_eve_caer.id, dir_eve_caer);

        // Cargos de CACC
        let pres_cacc = Role::presidente(cacc_id);
        let vice_cacc = Role::vice_presidente(cacc_id);
        let tes_cacc = Role::tesoureiro(cacc_id);

        map.insert(pres_cacc.id, pres_cacc);
        map.insert(vice_cacc.id, vice_cacc);
        map.insert(tes_cacc.id, tes_cacc);

        repo.roles = Arc::new(RwLock::new(map));
        repo
    }
}

#[async_trait]
impl RoleRepositoryPort for InMemoryRoleRepository {
    async fn save_role(&self, role: &Role) -> Result<(), RoleRepositoryError> {
        let mut lock = self.roles.write().await;
        lock.insert(role.id, role.clone());
        Ok(())
    }

    async fn find_role_by_id(&self, id: RoleId) -> Result<Option<Role>, RoleRepositoryError> {
        let lock = self.roles.read().await;
        Ok(lock.get(&id).cloned())
    }

    async fn find_roles_by_ca_id(&self, ca_id: Uuid) -> Result<Vec<Role>, RoleRepositoryError> {
        let lock = self.roles.read().await;
        Ok(lock
            .values()
            .filter(|r| r.academic_center_id == ca_id)
            .cloned()
            .collect())
    }

    async fn find_standard_role_by_name(
        &self,
        ca_id: Uuid,
        name: &str,
    ) -> Result<Option<Role>, RoleRepositoryError> {
        let lock = self.roles.read().await;
        let normalized = name.trim().to_lowercase();
        Ok(lock
            .values()
            .find(|r| r.academic_center_id == ca_id && r.name.to_lowercase() == normalized)
            .cloned())
    }

    async fn delete_role(&self, id: RoleId) -> Result<(), RoleRepositoryError> {
        let mut lock = self.roles.write().await;
        lock.remove(&id);
        Ok(())
    }
}

/// Repositório de vinculações e histórico administrativo em memória.
#[derive(Debug, Default, Clone)]
pub struct InMemoryRoleAssignmentRepository {
    assignments: Arc<RwLock<Vec<RoleAssignment>>>,
}

impl InMemoryRoleAssignmentRepository {
    /// Constrói um repositório em memória vazio.
    pub fn new() -> Self {
        Self {
            assignments: Arc::new(RwLock::new(Vec::new())),
        }
    }
}

#[async_trait]
impl RoleAssignmentRepositoryPort for InMemoryRoleAssignmentRepository {
    async fn save_assignment(
        &self,
        assignment: &RoleAssignment,
    ) -> Result<(), RoleAssignmentRepositoryError> {
        let mut lock = self.assignments.write().await;
        if let Some(pos) = lock.iter().position(|a| a.id == assignment.id) {
            lock[pos] = assignment.clone();
        } else {
            lock.push(assignment.clone());
        }
        Ok(())
    }

    async fn find_assignment_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<RoleAssignment>, RoleAssignmentRepositoryError> {
        let lock = self.assignments.read().await;
        Ok(lock.iter().find(|a| a.id == id).cloned())
    }

    async fn find_active_by_user_and_ca(
        &self,
        user_id: Uuid,
        ca_id: Uuid,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError> {
        let lock = self.assignments.read().await;
        Ok(lock
            .iter()
            .filter(|a| a.user_id == user_id && a.academic_center_id == ca_id && a.is_active())
            .cloned()
            .collect())
    }

    async fn find_active_by_user(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError> {
        let lock = self.assignments.read().await;
        Ok(lock
            .iter()
            .filter(|a| a.user_id == user_id && a.is_active())
            .cloned()
            .collect())
    }

    async fn find_history_by_user_and_ca(
        &self,
        user_id: Uuid,
        ca_id: Uuid,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError> {
        let lock = self.assignments.read().await;
        Ok(lock
            .iter()
            .filter(|a| a.user_id == user_id && a.academic_center_id == ca_id)
            .cloned()
            .collect())
    }

    async fn find_active_by_role_id(
        &self,
        role_id: RoleId,
    ) -> Result<Vec<RoleAssignment>, RoleAssignmentRepositoryError> {
        let lock = self.assignments.read().await;
        Ok(lock
            .iter()
            .filter(|a| a.role_id == role_id && a.is_active())
            .cloned()
            .collect())
    }

    async fn revoke_assignment(
        &self,
        id: Uuid,
        revoked_at: DateTime<Utc>,
    ) -> Result<(), RoleAssignmentRepositoryError> {
        let mut lock = self.assignments.write().await;
        if let Some(assignment) = lock.iter_mut().find(|a| a.id == id) {
            let _ = assignment.revoke(revoked_at);
            Ok(())
        } else {
            Err(RoleAssignmentRepositoryError::NotFound(id))
        }
    }
}
