//! Persiste chapas e seus integrantes durante a preparação eleitoral.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    infrastructure::database::PgDatabase,
    modules::elections::{
        application::{
            ports::ElectionSlateRepository,
            services::{
                setup::SetupActor,
                slates::{RegisteredSlate, SlateError, SlateOptions, SlateRegistration, SlateRole},
            },
        },
        domain::identifiers::ElectionId,
    },
};

impl From<sqlx::Error> for SlateError {
    fn from(error: sqlx::Error) -> Self {
        Self::Storage(Box::new(error))
    }
}

#[derive(sqlx::FromRow)]
struct SlateElection {
    academic_center_id: Uuid,
    status: String,
    modality: String,
    automated: bool,
    slate_registration_ends_at: Option<DateTime<Utc>>,
}

impl SlateElection {
    async fn accepts_slates(&self, connection: &mut PgConnection) -> Result<bool, sqlx::Error> {
        if self.status != "preparing" {
            return Ok(false);
        }

        let Some(deadline) = self.slate_registration_ends_at else {
            return Ok(false);
        };

        sqlx::query_scalar("SELECT clock_timestamp() < $1")
            .bind(deadline)
            .fetch_one(connection)
            .await
    }
}

#[async_trait::async_trait]
impl ElectionSlateRepository for PgDatabase {
    async fn slate_options(
        &self,
        actor: SetupActor,
        election: ElectionId,
    ) -> Result<SlateOptions, SlateError> {
        let id = election.into_uuid();
        let mut connection = self.pool.acquire().await?;
        let setup = load_election(&mut connection, id, actor.institution, false).await?;
        let rows = sqlx::query_as::<_, (Uuid, String, bool)>(
            "SELECT slate_id, slate_name, account_id = $2
             FROM election_authority WHERE election_id = $1 AND role = 'slate'
             ORDER BY position",
        )
        .bind(id)
        .bind(actor.account)
        .fetch_all(&mut *connection)
        .await?;
        let slates: Vec<_> = rows
            .into_iter()
            .map(|(id, name, representative)| RegisteredSlate {
                id,
                name,
                representative,
            })
            .collect();

        let can_register = setup.accepts_slates(&mut connection).await?
            && eligible_accounts(
                &mut connection,
                id,
                setup.academic_center_id,
                &[actor.account],
            )
            .await?
            && !slates.iter().any(|slate| slate.representative);
        let roles = if can_register {
            active_roles(&mut connection, setup.academic_center_id).await?
        } else {
            Vec::new()
        };

        Ok(SlateOptions {
            registration_ends_at: setup.slate_registration_ends_at,
            can_register,
            roles,
            slates,
        })
    }

    async fn register_slate(
        &self,
        actor: SetupActor,
        election: ElectionId,
        draft: SlateRegistration,
        credential: Option<(Uuid, serde_json::Value)>,
    ) -> Result<Uuid, SlateError> {
        let id = election.into_uuid();
        let mut transaction = self.pool.begin().await?;
        // O mesmo bloqueio é utilizado ao publicar ou cancelar a eleição.
        let setup = load_election(&mut transaction, id, actor.institution, true).await?;
        if !setup.accepts_slates(&mut transaction).await? {
            return Err(SlateError::RegistrationClosed);
        }

        if setup.automated
            && draft.name.chars().count() > crate::modules::ca::domain::MAX_MANAGEMENT_NAME_LENGTH
        {
            return Err(SlateError::Invalid(
                "O nome da chapa deve ter até 120 caracteres.",
            ));
        }
        if (setup.automated && setup.modality == "confidential") != credential.is_some() {
            return Err(SlateError::Invalid(
                "A credencial da chapa não corresponde à modalidade.",
            ));
        }

        let accounts: HashSet<_> = draft
            .members
            .iter()
            .map(|member| member.account_id)
            .collect();
        let accounts: Vec<_> = accounts.into_iter().collect();
        if !eligible_accounts(&mut transaction, id, setup.academic_center_id, &accounts).await? {
            return Err(SlateError::Ineligible);
        }

        let (positions, name_taken, already_represents) = sqlx::query_as::<_, (i32, bool, bool)>(
            "SELECT COALESCE(MAX(position), 0),
                    COALESCE(bool_or(lower(slate_name) = lower($2)), false),
                    COALESCE(bool_or(account_id = $3), false)
             FROM election_authority WHERE election_id = $1 AND role = 'slate'",
        )
        .bind(id)
        .bind(&draft.name)
        .bind(actor.account)
        .fetch_one(&mut *transaction)
        .await?;
        if name_taken || already_represents {
            return Err(SlateError::Conflict);
        }
        if positions >= 50 {
            return Err(SlateError::LimitReached);
        }

        let roles = active_roles(&mut transaction, setup.academic_center_id).await?;
        let mut counts = HashMap::new();
        for member in &draft.members {
            *counts.entry(member.role_id).or_insert(0) += 1;
        }
        for role in &roles {
            let count = counts.remove(&role.id).unwrap_or_default();
            if (role.required && count == 0) || count > role.max_members {
                return Err(SlateError::Invalid(
                    "Preencha os cargos obrigatórios e respeite o limite de integrantes por cargo.",
                ));
            }
        }
        if !counts.is_empty() {
            return Err(SlateError::Invalid(
                "Selecione apenas cargos ativos deste CA.",
            ));
        }

        let (slate_id, credential) = match credential {
            Some((slate_id, credential)) if slate_id != id => (slate_id, Some(credential)),
            Some(_) => return Err(SlateError::Invalid("Identificador de chapa inválido.")),
            None => (Uuid::new_v4(), None),
        };
        let existing = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM election_authority WHERE election_id = $1 AND authority_id = $2)",
        ).bind(id).bind(slate_id).fetch_one(&mut *transaction).await?;
        if existing {
            return Err(SlateError::Conflict);
        }

        let slate = sqlx::query_scalar::<_, Uuid>(
            "INSERT INTO election_authority
                (election_id, authority_id, account_id, role, slate_id, slate_name, position, credential)
             VALUES ($1, $5, $2, 'slate', $5, $3, $4, $6)
             RETURNING slate_id",
        )
        .bind(id)
        .bind(actor.account)
        .bind(draft.name)
        .bind(positions + 1)
        .bind(slate_id)
        .bind(credential)
        .fetch_one(&mut *transaction)
        .await?;

        let (role_ids, account_ids): (Vec<_>, Vec<_>) = draft
            .members
            .into_iter()
            .map(|member| (member.role_id, member.account_id))
            .unzip();
        sqlx::query(
            "INSERT INTO election_slate_member (election_id, slate_id, role_id, account_id)
             SELECT $1, $2, role_id, account_id
             FROM unnest($3::uuid[], $4::uuid[]) AS member(role_id, account_id)",
        )
        .bind(id)
        .bind(slate)
        .bind(role_ids)
        .bind(account_ids)
        .execute(&mut *transaction)
        .await?;

        transaction.commit().await?;
        Ok(slate)
    }
}

async fn load_election(
    connection: &mut PgConnection,
    election: Uuid,
    institution: Uuid,
    lock: bool,
) -> Result<SlateElection, SlateError> {
    let sql = "SELECT e.academic_center_id, e.status, e.modality, e.takeover_date IS NOT NULL AS automated,
                CASE WHEN e.takeover_date IS NOT NULL THEN e.starts_at ELSE e.slate_registration_ends_at END AS slate_registration_ends_at
               FROM election e JOIN academic_center c ON c.id = e.academic_center_id
               WHERE e.election_id = $1 AND c.institution_id = $2 AND c.status = 'active'";
    let locked;
    let sql = if lock {
        locked = format!("{sql} FOR UPDATE OF e FOR SHARE OF c");
        &locked
    } else {
        sql
    };
    sqlx::query_as(sql)
        .bind(election)
        .bind(institution)
        .fetch_optional(connection)
        .await?
        .ok_or(SlateError::NotFound)
}

async fn active_roles(
    connection: &mut PgConnection,
    center: Uuid,
) -> Result<Vec<SlateRole>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (Uuid, String, bool, i32)>(
        "SELECT id, name, is_mandatory, max_members FROM academic_center_role
         WHERE academic_center_id = $1 AND archived_at IS NULL
         ORDER BY is_mandatory DESC, lower(name), id FOR SHARE",
    )
    .bind(center)
    .fetch_all(connection)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(id, name, required, max_members)| SlateRole {
            id,
            name,
            required,
            max_members,
        })
        .collect())
}

async fn eligible_accounts(
    connection: &mut PgConnection,
    election: Uuid,
    center: Uuid,
    accounts: &[Uuid],
) -> Result<bool, sqlx::Error> {
    let eligible = sqlx::query_scalar::<_, Uuid>(
        "SELECT u.id FROM app_user u
         JOIN institutional_verification v ON v.user_id = u.id
         JOIN academic_center c ON c.id = $2 AND c.institution_id = v.institution_id
         JOIN institution i ON i.id = c.institution_id
         WHERE u.id = ANY($3) AND u.status = 'active'
           AND v.student_membership_confirmed
           AND v.microsoft_tenant_id = i.microsoft_tenant_id
           AND v.microsoft_student_group_id = i.microsoft_student_group_id
           AND v.checked_at <= statement_timestamp() AND v.expires_at > statement_timestamp()
           AND EXISTS (
               SELECT 1 FROM academic_center_course course
               WHERE course.academic_center_id = c.id
                 AND lower(btrim(course.course_name)) = lower(btrim(v.course_name))
           )
           AND NOT EXISTS (
               SELECT 1 FROM election_authority a
               WHERE a.election_id = $1 AND a.account_id = u.id AND a.role = 'commission'
           )
         ORDER BY u.id FOR SHARE OF u, v",
    )
    .bind(election)
    .bind(center)
    .bind(accounts)
    .fetch_all(connection)
    .await?;
    Ok(eligible.len() == accounts.len())
}
