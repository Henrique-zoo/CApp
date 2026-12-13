//! Persistência dos mandatos e leitura da composição de suas gestões.
//!
//! O cadastro de CA usa a mesma escrita de mandato dentro de sua transação.
//! A composição consultada para exibição e autorização vem dos vínculos de
//! uma única gestão, identificada pelo mandato.

use std::{
    collections::HashMap,
    str::FromStr,
    sync::{Arc, RwLock},
};

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    infrastructure::database::PgDatabase,
    modules::ca::{
        application::ports::{ManagementAssignment, MandateRepository, MandateRepositoryError},
        domain::entities::{Mandate, MandateMember, MandateStatus},
        infrastructure::repository::roles,
    },
};

/// Registro relacional do mandato. A composição é carregada pela gestão.
#[derive(Debug, sqlx::FromRow)]
struct MandateRow {
    id: Uuid,
    academic_center_id: Uuid,
    management_id: Uuid,
    created_by_id: Uuid,
    management_name: Option<String>,
    start_date: NaiveDate,
    end_date: NaiveDate,
    status: String,
    concluded_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl MandateRow {
    fn into_entity(self, members: Vec<MandateMember>) -> Result<Mandate, MandateRepositoryError> {
        let status = MandateStatus::from_str(&self.status)
            .map_err(|error| MandateRepositoryError::Internal(error.to_string()))?;

        Mandate::reconstitute(
            self.id,
            self.academic_center_id,
            self.created_by_id,
            self.management_name,
            self.start_date,
            self.end_date,
            status,
            self.concluded_at,
            members,
            self.created_at,
            self.updated_at,
        )
        .map_err(|error| MandateRepositoryError::Internal(error.to_string()))
    }
}

/// Campos públicos e históricos selecionados dos vínculos de uma gestão.
#[derive(Debug, sqlx::FromRow)]
struct MandateMemberRow {
    management_id: Uuid,
    id: Uuid,
    user_id: Option<Uuid>,
    member_name: String,
    role_name: String,
    is_active: bool,
    assigned_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
}

impl MandateMemberRow {
    fn into_entity(self) -> Result<MandateMember, MandateRepositoryError> {
        MandateMember::reconstitute(
            self.id,
            self.user_id,
            self.member_name,
            self.role_name,
            self.is_active,
            self.assigned_at,
            self.revoked_at,
        )
        .map_err(|error| MandateRepositoryError::Internal(error.to_string()))
    }
}

const MANAGEMENT_MEMBERS: &str = "SELECT management_id, id, user_id, member_name, role_name,
            is_active, assigned_at, revoked_at
     FROM academic_center_role_assignment
     WHERE management_id = ANY($1)
     ORDER BY assigned_at, id";

impl From<sqlx::Error> for MandateRepositoryError {
    fn from(error: sqlx::Error) -> Self {
        if error
            .as_database_error()
            .and_then(|error| error.constraint())
            == Some("idx_academic_center_mandate_single_active")
        {
            return Self::Conflict("já existe um mandato ativo para este Centro Acadêmico".into());
        }
        if roles::is_role_capacity_error(&error) {
            return Self::RoleCapacityExceeded;
        }
        Self::Internal(error.to_string())
    }
}

/// Persiste o mandato na conexão do chamador e retorna o UUID da sua gestão.
///
/// O primeiro registro cria uma gestão; atualizações preservam esse vínculo.
/// O chamador confirma a transação após gravar os demais dados do fluxo.
pub(super) async fn store_mandate(
    connection: &mut PgConnection,
    mandate: &Mandate,
) -> Result<Uuid, sqlx::Error> {
    let existing = sqlx::query_scalar::<_, Uuid>(
        "SELECT management_id FROM academic_center_mandate WHERE id = $1 FOR UPDATE",
    )
    .bind(mandate.id())
    .fetch_optional(&mut *connection)
    .await?;

    let management_id = match existing {
        Some(id) => id,
        None => {
            sqlx::query_scalar(
                "INSERT INTO academic_center_management (name) VALUES ($1) RETURNING id",
            )
            .bind(mandate.management_name())
            .fetch_one(&mut *connection)
            .await?
        }
    };

    sqlx::query_scalar(
        "INSERT INTO academic_center_mandate (
             id, academic_center_id, management_id, created_by_id,
             start_date, end_date, status, concluded_at, created_at, updated_at
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         ON CONFLICT (id) DO UPDATE SET
             start_date = EXCLUDED.start_date,
             end_date = EXCLUDED.end_date,
             status = EXCLUDED.status,
             concluded_at = EXCLUDED.concluded_at,
             updated_at = EXCLUDED.updated_at
         WHERE academic_center_mandate.management_id = EXCLUDED.management_id
           AND (academic_center_mandate.status = EXCLUDED.status
                OR (academic_center_mandate.status = 'active' AND EXCLUDED.status = 'concluded')
                OR (academic_center_mandate.status <> 'archived' AND EXCLUDED.status = 'archived'))
         RETURNING management_id",
    )
    .bind(mandate.id())
    .bind(mandate.academic_center_id())
    .bind(management_id)
    .bind(mandate.created_by_id())
    .bind(mandate.start_date())
    .bind(mandate.end_date())
    .bind(mandate.status().as_str())
    .bind(mandate.concluded_at())
    .bind(mandate.created_at())
    .bind(mandate.updated_at())
    .fetch_one(connection)
    .await
}

/// Grava alterações da composição no mesmo vínculo usado pela autorização.
///
/// Um integrante informado só por nome continua no histórico. Para conceder
/// permissões, o vínculo precisa de uma conta e de um cargo do catálogo do CA.
/// Uma gravação concorrente nunca reativa um vínculo revogado.
async fn store_members(
    connection: &mut PgConnection,
    mandate: &Mandate,
    management_id: Uuid,
) -> Result<(), MandateRepositoryError> {
    let mut revoked = false;
    for member in mandate.members() {
        let change = sqlx::query(
            "INSERT INTO academic_center_role_assignment (
                 id, management_id, academic_center_id, user_id, role_id,
                 member_name, role_name, is_active, assigned_at, revoked_at
             ) VALUES ($1, $2, $3, $4, (
                 SELECT id FROM academic_center_role
                 WHERE academic_center_id = $3 AND lower(name) = lower($6)
                   AND archived_at IS NULL
                 FOR NO KEY UPDATE
             ), $5, $6, $7, $8, $9)
             ON CONFLICT (id) DO UPDATE SET
                 is_active = FALSE,
                 revoked_at = EXCLUDED.revoked_at
             WHERE academic_center_role_assignment.management_id = EXCLUDED.management_id
               AND academic_center_role_assignment.is_active AND NOT EXCLUDED.is_active",
        )
        .bind(member.id())
        .bind(management_id)
        .bind(mandate.academic_center_id())
        .bind(member.user_id())
        .bind(member.name())
        .bind(member.role())
        .bind(member.is_active())
        .bind(member.joined_at())
        .bind(member.left_at())
        .execute(&mut *connection)
        .await?;
        revoked |= !member.is_active() && change.rows_affected() > 0;
    }
    if revoked && !roles::keeps_management_administrator(connection, management_id).await? {
        return Err(MandateRepositoryError::LastManager);
    }
    Ok(())
}

impl PgDatabase {
    /// Efetiva a gestão eleita sob a transação do resultado, preservando o histórico.
    pub(crate) async fn install_elected_mandate(
        connection: &mut PgConnection,
        successor: &Mandate,
        assignments: &[ManagementAssignment],
    ) -> Result<(), MandateRepositoryError> {
        let center = successor.academic_center_id();
        sqlx::query("SELECT id FROM academic_center WHERE id = $1 FOR UPDATE")
            .bind(center)
            .fetch_one(&mut *connection)
            .await?;
        sqlx::query("UPDATE academic_center_mandate
                     SET status = 'concluded', concluded_at = clock_timestamp(), updated_at = clock_timestamp()
                     WHERE academic_center_id = $1 AND status = 'active'")
            .bind(center).execute(&mut *connection).await?;

        let management_id = store_mandate(connection, successor).await?;
        roles::create_successor_assignments(connection, center, management_id, assignments).await
    }
}

impl PgDatabase {
    /// Carrega a composição de todos os mandatos solicitados em uma consulta.
    async fn mandates_with_members(
        &self,
        rows: Vec<MandateRow>,
    ) -> Result<Vec<Mandate>, MandateRepositoryError> {
        if rows.is_empty() {
            return Ok(Vec::new());
        }

        let management_ids: Vec<_> = rows.iter().map(|row| row.management_id).collect();
        let members = sqlx::query_as::<_, MandateMemberRow>(MANAGEMENT_MEMBERS)
            .bind(&management_ids)
            .fetch_all(&self.pool)
            .await?;

        let mut by_management = HashMap::<_, Vec<_>>::new();
        for member in members {
            by_management
                .entry(member.management_id)
                .or_default()
                .push(member.into_entity()?);
        }

        rows.into_iter()
            .map(|row| {
                let members = by_management.remove(&row.management_id).unwrap_or_default();
                row.into_entity(members)
            })
            .collect()
    }
}

#[async_trait]
impl MandateRepository for PgDatabase {
    async fn save(&self, mandate: &Mandate) -> Result<(), MandateRepositoryError> {
        let mut tx = self.pool.begin().await?;
        let management_id = store_mandate(&mut tx, mandate).await?;
        store_members(&mut tx, mandate, management_id).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn save_transition(
        &self,
        previous: Option<&Mandate>,
        successor: &Mandate,
        assignments: &[ManagementAssignment],
    ) -> Result<Mandate, MandateRepositoryError> {
        let mut tx = self.pool.begin().await?;
        if let Some(previous) = previous {
            store_mandate(&mut tx, previous).await?;
        }

        let management_id = store_mandate(&mut tx, successor).await?;
        roles::create_successor_assignments(
            &mut tx,
            successor.academic_center_id(),
            management_id,
            assignments,
        )
        .await?;
        let row: MandateRow = sqlx::query_as(
            "SELECT m.*, g.name AS management_name FROM academic_center_mandate m
             JOIN academic_center_management g ON g.id = m.management_id WHERE m.id = $1",
        )
        .bind(successor.id())
        .fetch_one(&mut *tx)
        .await?;
        let members = sqlx::query_as::<_, MandateMemberRow>(MANAGEMENT_MEMBERS)
            .bind(&[management_id][..])
            .fetch_all(&mut *tx)
            .await?
            .into_iter()
            .map(MandateMemberRow::into_entity)
            .collect::<Result<_, _>>()?;
        let mandate = row.into_entity(members)?;
        tx.commit().await?;
        Ok(mandate)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Mandate>, MandateRepositoryError> {
        let row = sqlx::query_as(
            "SELECT m.*, g.name AS management_name FROM academic_center_mandate m
             JOIN academic_center_management g ON g.id = m.management_id WHERE m.id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(self
            .mandates_with_members(row.into_iter().collect())
            .await?
            .pop())
    }

    async fn find_active_by_academic_center_id(
        &self,
        academic_center_id: Uuid,
    ) -> Result<Option<Mandate>, MandateRepositoryError> {
        let row = sqlx::query_as(
            "SELECT m.*, g.name AS management_name FROM academic_center_mandate m
             JOIN academic_center_management g ON g.id = m.management_id
             WHERE m.academic_center_id = $1 AND m.status = 'active'",
        )
        .bind(academic_center_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(self
            .mandates_with_members(row.into_iter().collect())
            .await?
            .pop())
    }

    async fn find_all_by_academic_center_id(
        &self,
        academic_center_id: Uuid,
    ) -> Result<Vec<Mandate>, MandateRepositoryError> {
        let rows = sqlx::query_as(
            "SELECT m.*, g.name AS management_name FROM academic_center_mandate m
             JOIN academic_center_management g ON g.id = m.management_id
             WHERE m.academic_center_id = $1 ORDER BY m.start_date DESC, m.created_at DESC",
        )
        .bind(academic_center_id)
        .fetch_all(&self.pool)
        .await?;
        self.mandates_with_members(rows).await
    }
}

/// Repositório de mandatos em memória, thread-safe para testes.
#[derive(Debug, Default, Clone)]
pub struct InMemoryMandateRepository {
    /// Lista em memória dos mandatos persistidos.
    pub mandates: Arc<RwLock<Vec<Mandate>>>,
}
impl InMemoryMandateRepository {
    /// Cria uma nova instância vazia.
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait]
impl MandateRepository for InMemoryMandateRepository {
    async fn save(&self, mandate: &Mandate) -> Result<(), MandateRepositoryError> {
        let mut list = self.mandates.write().unwrap();

        // Verifica unicidade de mandato ativo por Centro Acadêmico
        if mandate.is_active() {
            let conflict = list.iter().any(|m| {
                m.id() != mandate.id()
                    && m.academic_center_id() == mandate.academic_center_id()
                    && m.is_active()
            });
            if conflict {
                return Err(MandateRepositoryError::Conflict(
                    "já existe mandato ativo para este CA".into(),
                ));
            }
        }

        list.retain(|m| m.id() != mandate.id());
        list.push(mandate.clone());
        Ok(())
    }

    async fn save_transition(
        &self,
        previous: Option<&Mandate>,
        successor: &Mandate,
        assignments: &[ManagementAssignment],
    ) -> Result<Mandate, MandateRepositoryError> {
        if !assignments.is_empty() {
            return Err(MandateRepositoryError::InvalidManagement);
        }
        let mut mandates = self.mandates.write().unwrap();
        if mandates.iter().any(|mandate| {
            mandate.academic_center_id() == successor.academic_center_id()
                && mandate.is_active()
                && previous.is_none_or(|previous| mandate.id() != previous.id())
        }) {
            return Err(MandateRepositoryError::Conflict(
                "já existe mandato ativo para este CA".into(),
            ));
        }
        if let Some(previous) = previous {
            mandates.retain(|mandate| mandate.id() != previous.id());
            mandates.push(previous.clone());
        }
        mandates.push(successor.clone());
        Ok(successor.clone())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Mandate>, MandateRepositoryError> {
        Ok(self
            .mandates
            .read()
            .unwrap()
            .iter()
            .find(|m| m.id() == id)
            .cloned())
    }

    async fn find_active_by_academic_center_id(
        &self,
        academic_center_id: Uuid,
    ) -> Result<Option<Mandate>, MandateRepositoryError> {
        Ok(self
            .mandates
            .read()
            .unwrap()
            .iter()
            .find(|m| m.academic_center_id() == academic_center_id && m.is_active())
            .cloned())
    }

    async fn find_all_by_academic_center_id(
        &self,
        academic_center_id: Uuid,
    ) -> Result<Vec<Mandate>, MandateRepositoryError> {
        let mut list: Vec<Mandate> = self
            .mandates
            .read()
            .unwrap()
            .iter()
            .filter(|m| m.academic_center_id() == academic_center_id)
            .cloned()
            .collect();

        // Ordenação cronológica estrita: start_date DESC, created_at DESC
        list.sort_by(|a, b| {
            b.start_date()
                .cmp(&a.start_date())
                .then_with(|| b.created_at().cmp(&a.created_at()))
        });

        Ok(list)
    }
}
