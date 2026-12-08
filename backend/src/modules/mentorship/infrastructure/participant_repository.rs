//! Repositório PostgreSQL das inscrições de participantes (§ 9.1).
//!
//! Implementa [`MentorshipParticipantRepository`] e [`OpenProgramCatalog`] sobre
//! `mentorship_participant`, `mentorship_program`, `app_user` e
//! `academic_enrollment`.
//!
//! A inscrição lê o programa com `SELECT ... FOR SHARE`
//! ([`MentorshipParticipantRepository::lock_for_enrollment`]). O bloqueio
//! compartilhado conflita com a reconfiguração (`FOR UPDATE` e o `UPDATE`
//! posterior), mas não com outra inscrição, e a unicidade `(program_id,
//! user_id)` fica a cargo do banco: a violação de
//! `uk_mentorship_participant_program_user` vira [`ProgramError::AlreadyEnrolled`],
//! inclusive quando duas inscrições do mesmo usuário correm.
//!
//! A saída só altera `status` e `left_at`; programa, usuário e papel são
//! imutáveis por gatilho do banco. Nenhum vínculo é tocado.

use chrono::{DateTime, Utc};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::infrastructure::database::PgDatabase;

use super::{
    super::{
        application::{
            error::ProgramError,
            ports::{
                EnrollmentTransaction, MentorshipParticipantRepository, OpenProgramCatalog,
                ParticipantFilter, ParticipantSummary,
            },
        },
        domain::entities::{MentorshipParticipant, MentorshipProgram},
    },
    repository::PROGRAM_COLUMNS,
};

/// Restrição de unicidade `(program_id, user_id)` de `mentorship_participant`.
const UNIQUE_PROGRAM_USER: &str = "uk_mentorship_participant_program_user";

/// Colunas lidas por [`MentorshipParticipant`] (`sqlx::FromRow`).
pub(super) const PARTICIPANT_COLUMNS: &str = "id, program_id, user_id, enrollment_id, role, status, \
     include_other_courses_in_quiz, joined_at, left_at";

/// Linha da listagem do gestor.
#[derive(sqlx::FromRow)]
struct SummaryRow {
    #[sqlx(flatten)]
    participant: MentorshipParticipant,
    display_name: String,
    course_name: String,
}

impl From<SummaryRow> for ParticipantSummary {
    fn from(row: SummaryRow) -> Self {
        Self {
            participant: row.participant,
            display_name: row.display_name,
            course_name: row.course_name,
        }
    }
}

/// Transação que conserva o `FOR SHARE` do programa até confirmar ou descartar.
///
/// Descartar a transação sem [`EnrollmentTransaction::commit`] faz o SQLx
/// desfazê-la (`ROLLBACK`) e liberar o bloqueio sem gravar nada.
pub struct PgEnrollmentTransaction {
    transaction: Transaction<'static, Postgres>,
    program_id: Uuid,
}

#[async_trait::async_trait]
impl MentorshipParticipantRepository for PgDatabase {
    type Transaction = PgEnrollmentTransaction;

    async fn lock_for_enrollment(
        &self,
        program_id: Uuid,
    ) -> Result<Option<(MentorshipProgram, Self::Transaction)>, ProgramError> {
        let mut transaction = self.pool.begin().await?;
        let program = sqlx::query_as::<_, MentorshipProgram>(&format!(
            "SELECT {PROGRAM_COLUMNS} FROM mentorship_program WHERE id = $1 FOR SHARE"
        ))
        .bind(program_id)
        .fetch_optional(&mut *transaction)
        .await?;

        Ok(program.map(|program| {
            (
                program,
                PgEnrollmentTransaction {
                    transaction,
                    program_id,
                },
            )
        }))
    }

    async fn find_program(
        &self,
        program_id: Uuid,
    ) -> Result<Option<MentorshipProgram>, ProgramError> {
        let program = sqlx::query_as::<_, MentorshipProgram>(&format!(
            "SELECT {PROGRAM_COLUMNS} FROM mentorship_program WHERE id = $1"
        ))
        .bind(program_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(program)
    }

    async fn find(
        &self,
        program_id: Uuid,
        participant_id: Uuid,
    ) -> Result<Option<MentorshipParticipant>, ProgramError> {
        let participant = sqlx::query_as::<_, MentorshipParticipant>(&format!(
            "SELECT {PARTICIPANT_COLUMNS} FROM mentorship_participant
             WHERE program_id = $1 AND id = $2"
        ))
        .bind(program_id)
        .bind(participant_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(participant)
    }

    async fn find_by_user(
        &self,
        program_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<MentorshipParticipant>, ProgramError> {
        let participant = sqlx::query_as::<_, MentorshipParticipant>(&format!(
            "SELECT {PARTICIPANT_COLUMNS} FROM mentorship_participant
             WHERE program_id = $1 AND user_id = $2"
        ))
        .bind(program_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(participant)
    }

    async fn list(
        &self,
        program_id: Uuid,
        filter: ParticipantFilter,
    ) -> Result<Vec<ParticipantSummary>, ProgramError> {
        // O nome exibido é o apelido ou, na falta dele, o nome; usuário
        // provisionado sem nenhum dos dois aparece com texto vazio.
        let rows = sqlx::query_as::<_, SummaryRow>(
            "SELECT p.id, p.program_id, p.user_id, p.enrollment_id, p.role, p.status,
                    p.include_other_courses_in_quiz, p.joined_at, p.left_at,
                    COALESCE(NULLIF(btrim(u.nickname), ''), NULLIF(btrim(u.name), ''), '')
                        AS display_name,
                    e.course_name
             FROM mentorship_participant p
             JOIN app_user u ON u.id = p.user_id
             JOIN academic_enrollment e ON e.id = p.enrollment_id
             WHERE p.program_id = $1
               AND ($2::mentorship_participant_role IS NULL OR p.role = $2)
               AND ($3::mentorship_participant_status IS NULL OR p.status = $3)
             ORDER BY p.joined_at, p.id",
        )
        .bind(program_id)
        .bind(filter.role)
        .bind(filter.status)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(ParticipantSummary::from).collect())
    }

    async fn save_leave(&self, participant: &MentorshipParticipant) -> Result<(), ProgramError> {
        // Só uma inscrição ativa pode sair; o filtro por status resolve a saída
        // concorrente sem ler antes.
        let updated = sqlx::query(
            "UPDATE mentorship_participant
             SET status = $3, left_at = $4
             WHERE program_id = $1 AND id = $2 AND status = 'active'",
        )
        .bind(participant.program_id())
        .bind(participant.id())
        .bind(participant.status())
        .bind(participant.left_at())
        .execute(&self.pool)
        .await?;

        if updated.rows_affected() == 1 {
            return Ok(());
        }

        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (
                 SELECT 1 FROM mentorship_participant WHERE program_id = $1 AND id = $2
             )",
        )
        .bind(participant.program_id())
        .bind(participant.id())
        .fetch_one(&self.pool)
        .await?;

        if exists {
            Err(ProgramError::InvalidParticipant)
        } else {
            Err(ProgramError::ParticipantNotFound)
        }
    }
}

#[async_trait::async_trait]
impl EnrollmentTransaction for PgEnrollmentTransaction {
    async fn existing_for_user(
        &mut self,
        user_id: Uuid,
    ) -> Result<Option<MentorshipParticipant>, ProgramError> {
        let participant = sqlx::query_as::<_, MentorshipParticipant>(&format!(
            "SELECT {PARTICIPANT_COLUMNS} FROM mentorship_participant
             WHERE program_id = $1 AND user_id = $2"
        ))
        .bind(self.program_id)
        .bind(user_id)
        .fetch_optional(&mut *self.transaction)
        .await?;
        Ok(participant)
    }

    async fn insert(&mut self, participant: &MentorshipParticipant) -> Result<(), ProgramError> {
        let result = sqlx::query(
            "INSERT INTO mentorship_participant
                 (id, program_id, user_id, enrollment_id, role, status,
                  include_other_courses_in_quiz, joined_at, left_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(participant.id())
        .bind(participant.program_id())
        .bind(participant.user_id())
        .bind(participant.enrollment_id())
        .bind(participant.role())
        .bind(participant.status())
        .bind(participant.include_other_courses_in_quiz())
        .bind(participant.joined_at())
        .bind(participant.left_at())
        .execute(&mut *self.transaction)
        .await;

        match result {
            Ok(_) => Ok(()),
            Err(sqlx::Error::Database(error))
                if error.is_unique_violation()
                    && error.constraint() == Some(UNIQUE_PROGRAM_USER) =>
            {
                Err(ProgramError::AlreadyEnrolled)
            }
            Err(error) => Err(error.into()),
        }
    }

    async fn commit(self) -> Result<(), ProgramError> {
        self.transaction.commit().await?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl OpenProgramCatalog for PgDatabase {
    async fn open_programs(&self, ca_id: Uuid) -> Result<Vec<MentorshipProgram>, ProgramError> {
        let programs = sqlx::query_as::<_, MentorshipProgram>(&format!(
            "SELECT {PROGRAM_COLUMNS} FROM mentorship_program
             WHERE ca_id = $1 AND status = 'open'
             ORDER BY starts_at, id"
        ))
        .bind(ca_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(programs)
    }

    async fn past_programs(
        &self,
        ca_id: Uuid,
        institution: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<MentorshipProgram>, ProgramError> {
        Ok(sqlx::query_as::<_, MentorshipProgram>(&format!(
            "SELECT {PROGRAM_COLUMNS} FROM mentorship_program
             WHERE ca_id = $1
               AND EXISTS (SELECT 1 FROM academic_center
                           WHERE id = $1 AND institution_id = $2 AND status = 'active')
               AND (status = 'closed' OR (status = 'open' AND ends_at <= $3))
             ORDER BY ends_at DESC NULLS LAST, starts_at DESC, id
             LIMIT 30"
        ))
        .bind(ca_id)
        .bind(institution)
        .bind(now)
        .fetch_all(&self.pool)
        .await?)
    }
}
