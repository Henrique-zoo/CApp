//! Repositório PostgreSQL do programa de apadrinhamento.
//!
//! Implementa [`MentorshipProgramRepository`] sobre `mentorship_program`. A
//! reconfiguração, a abertura e o encerramento leem a linha com
//! `SELECT ... FOR UPDATE` ([`MentorshipProgramRepository::lock`]) e a gravam na
//! mesma transação, de modo que não corram entre si nem com outra reconfiguração.
//! O bloqueio se mantém até [`ProgramTransaction::save`] ou o descarte da
//! transação, que desfaz o que houver e libera a linha.
//!
//! A gravação só altera estado e configuração: `id`, `ca_id` e `created_by_id`
//! são imutáveis depois da inserção. Participantes, vínculos e execuções não são
//! tocados; nenhuma mudança retroage sobre eles.

use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::infrastructure::database::PgDatabase;

use super::super::{
    application::{
        error::ProgramError,
        ports::{MentorshipProgramRepository, ProgramTransaction},
    },
    domain::entities::MentorshipProgram,
};

/// Colunas lidas por [`MentorshipProgram`] (`sqlx::FromRow`).
pub(super) const PROGRAM_COLUMNS: &str = "id, ca_id, created_by_id, name, status, matching_strategy, \
     mentors_per_mentee, allow_other_courses, starts_at, ends_at";

impl From<sqlx::Error> for ProgramError {
    fn from(value: sqlx::Error) -> Self {
        Self::Storage(Box::new(value))
    }
}

/// Transação que conserva o bloqueio da linha do programa até gravar ou descartar.
///
/// Descartar a transação sem [`ProgramTransaction::save`] faz o SQLx desfazê-la
/// (`ROLLBACK`) e liberar a linha sem alterá-la.
pub struct PgProgramTransaction {
    transaction: Transaction<'static, Postgres>,
}

#[async_trait::async_trait]
impl MentorshipProgramRepository for PgDatabase {
    type Transaction = PgProgramTransaction;

    async fn insert(&self, program: &MentorshipProgram) -> Result<(), ProgramError> {
        let result = sqlx::query(
            "INSERT INTO mentorship_program
                 (id, ca_id, created_by_id, name, status, matching_strategy,
                  mentors_per_mentee, allow_other_courses, starts_at, ends_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(program.id())
        .bind(program.ca_id())
        .bind(program.created_by_id())
        .bind(program.name())
        .bind(program.status())
        .bind(program.matching_strategy())
        .bind(program.mentors_per_mentee())
        .bind(program.allow_other_courses())
        .bind(program.starts_at())
        .bind(program.ends_at())
        .execute(&self.pool)
        .await;

        match result {
            Ok(_) => Ok(()),
            Err(sqlx::Error::Database(error))
                if error.is_foreign_key_violation()
                    && error
                        .constraint()
                        .is_some_and(|constraint| constraint.contains("ca_id")) =>
            {
                Err(ProgramError::NotFound)
            }
            Err(error) => Err(error.into()),
        }
    }

    async fn list_for_management(
        &self,
        ca_id: Uuid,
    ) -> Result<Vec<MentorshipProgram>, ProgramError> {
        Ok(sqlx::query_as::<_, MentorshipProgram>(&format!(
            "SELECT {PROGRAM_COLUMNS} FROM mentorship_program WHERE ca_id = $1
             ORDER BY starts_at DESC, id"
        ))
        .bind(ca_id)
        .fetch_all(&self.pool)
        .await?)
    }

    async fn find(&self, program_id: Uuid) -> Result<Option<MentorshipProgram>, ProgramError> {
        let program = sqlx::query_as::<_, MentorshipProgram>(&format!(
            "SELECT {PROGRAM_COLUMNS} FROM mentorship_program WHERE id = $1"
        ))
        .bind(program_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(program)
    }

    async fn lock(
        &self,
        program_id: Uuid,
    ) -> Result<Option<(MentorshipProgram, Self::Transaction)>, ProgramError> {
        let mut transaction = self.pool.begin().await?;
        let program = sqlx::query_as::<_, MentorshipProgram>(&format!(
            "SELECT {PROGRAM_COLUMNS} FROM mentorship_program WHERE id = $1 FOR UPDATE"
        ))
        .bind(program_id)
        .fetch_optional(&mut *transaction)
        .await?;

        Ok(program.map(|program| (program, PgProgramTransaction { transaction })))
    }
}

#[async_trait::async_trait]
impl ProgramTransaction for PgProgramTransaction {
    async fn save(mut self, program: &MentorshipProgram) -> Result<(), ProgramError> {
        let updated = sqlx::query(
            "UPDATE mentorship_program
             SET name = $2, status = $3, matching_strategy = $4, mentors_per_mentee = $5,
                 allow_other_courses = $6, starts_at = $7, ends_at = $8
             WHERE id = $1",
        )
        .bind(program.id())
        .bind(program.name())
        .bind(program.status())
        .bind(program.matching_strategy())
        .bind(program.mentors_per_mentee())
        .bind(program.allow_other_courses())
        .bind(program.starts_at())
        .bind(program.ends_at())
        .execute(&mut *self.transaction)
        .await?;

        // A linha está bloqueada por esta transação; não ser encontrada indica
        // que o programa não é o que foi lido sob `lock`.
        if updated.rows_affected() != 1 {
            return Err(ProgramError::NotFound);
        }
        self.transaction.commit().await?;
        Ok(())
    }
}
