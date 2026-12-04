//! Repositório PostgreSQL dos vínculos de padrinho e afilhado (§ 9.2).
//!
//! Implementa [`MentorshipMatchRepository`] sobre `mentorship_match`,
//! `mentorship_participant`, `mentorship_program`, `app_user` e
//! `academic_enrollment`.
//!
//! O pareamento lê o programa com `SELECT ... FOR SHARE`
//! ([`MentorshipMatchRepository::lock_for_pairing`]), como a inscrição: o
//! bloqueio compartilhado conflita com a reconfiguração e o encerramento
//! (`FOR UPDATE`), mas não com outro pareamento. Por isso dois pareamentos
//! concorrentes podem passar juntos pelas conferências do serviço, e o banco
//! tem a palavra final:
//!
//! - a violação de `uk_mentorship_match_active_pair` (par vigente repetido)
//!   vira [`PairingRefusal::AlreadyPaired`];
//! - o `check_violation` (23514) do gatilho `validate_mentorship_match` vira o
//!   motivo correspondente à mensagem da exceção, por exemplo
//!   [`PairingRefusal::MentorCapacityReached`] quando duas confirmações
//!   disputam a última vaga do afilhado. O gatilho serializa essas disputas
//!   com `FOR UPDATE` na linha do afilhado, e a segunda confirmação enxerga a
//!   primeira;
//! - qualquer outra recusa de regra do banco é [`ProgramError::PairingRefused`],
//!   nunca [`ProgramError::Storage`], que fica para falha técnica.
//!
//! O repositório só grava vínculos novos; encerrá-los não faz parte deste caso
//! de uso.

use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::infrastructure::database::PgDatabase;

use super::{
    super::{
        application::{
            error::{PairingRefusal, ProgramError},
            ports::{MentorshipMatchRepository, PairingSummary, PairingTransaction},
        },
        domain::{
            MentorshipMatchStatus,
            entities::{MentorshipMatch, MentorshipParticipant, MentorshipProgram},
        },
    },
    participant_repository::PARTICIPANT_COLUMNS,
    repository::PROGRAM_COLUMNS,
};

/// Índice único parcial do par vigente `(program_id, mentor_id, mentee_id)`.
const UNIQUE_ACTIVE_PAIR: &str = "uk_mentorship_match_active_pair";

/// Restrição que impede padrinho e afilhado de serem a mesma inscrição.
const CHECK_DISTINCT_PARTICIPANTS: &str = "chk_mentorship_match_distinct_participants";

/// Colunas lidas por [`MentorshipMatch`] (`sqlx::FromRow`).
const MATCH_COLUMNS: &str = "id, program_id, mentor_id, mentee_id, suggestion_id, \
     confirmed_by_id, status, starts_at, ends_at";

/// Linha da listagem do gestor.
#[derive(sqlx::FromRow)]
struct SummaryRow {
    #[sqlx(flatten)]
    pairing: MentorshipMatch,
    mentor_display_name: String,
    mentor_course_name: String,
    mentee_display_name: String,
    mentee_course_name: String,
}

impl From<SummaryRow> for PairingSummary {
    fn from(row: SummaryRow) -> Self {
        Self {
            pairing: row.pairing,
            mentor_display_name: row.mentor_display_name,
            mentor_course_name: row.mentor_course_name,
            mentee_display_name: row.mentee_display_name,
            mentee_course_name: row.mentee_course_name,
        }
    }
}

/// Transação que conserva o `FOR SHARE` do programa até confirmar ou descartar.
///
/// Descartar a transação sem [`PairingTransaction::commit`] faz o SQLx
/// desfazê-la (`ROLLBACK`) e liberar o bloqueio sem gravar nada.
pub struct PgPairingTransaction {
    transaction: Transaction<'static, Postgres>,
    program_id: Uuid,
}

#[async_trait::async_trait]
impl MentorshipMatchRepository for PgDatabase {
    type Transaction = PgPairingTransaction;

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

    async fn lock_for_pairing(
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
                PgPairingTransaction {
                    transaction,
                    program_id,
                },
            )
        }))
    }

    async fn list(
        &self,
        program_id: Uuid,
        status: Option<MentorshipMatchStatus>,
    ) -> Result<Vec<PairingSummary>, ProgramError> {
        // O nome exibido é o apelido ou, na falta dele, o nome; usuário
        // provisionado sem nenhum dos dois aparece com texto vazio.
        let rows = sqlx::query_as::<_, SummaryRow>(
            "SELECT m.id, m.program_id, m.mentor_id, m.mentee_id, m.suggestion_id,
                    m.confirmed_by_id, m.status, m.starts_at, m.ends_at,
                    COALESCE(NULLIF(btrim(mentor_user.nickname), ''),
                             NULLIF(btrim(mentor_user.name), ''), '') AS mentor_display_name,
                    mentor_enrollment.course_name AS mentor_course_name,
                    COALESCE(NULLIF(btrim(mentee_user.nickname), ''),
                             NULLIF(btrim(mentee_user.name), ''), '') AS mentee_display_name,
                    mentee_enrollment.course_name AS mentee_course_name
             FROM mentorship_match m
             JOIN mentorship_participant mentor ON mentor.id = m.mentor_id
             JOIN app_user mentor_user ON mentor_user.id = mentor.user_id
             JOIN academic_enrollment mentor_enrollment ON mentor_enrollment.id = mentor.enrollment_id
             JOIN mentorship_participant mentee ON mentee.id = m.mentee_id
             JOIN app_user mentee_user ON mentee_user.id = mentee.user_id
             JOIN academic_enrollment mentee_enrollment ON mentee_enrollment.id = mentee.enrollment_id
             WHERE m.program_id = $1
               AND ($2::mentorship_match_status IS NULL OR m.status = $2)
             ORDER BY m.starts_at, m.id",
        )
        .bind(program_id)
        .bind(status)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(PairingSummary::from).collect())
    }
}

#[async_trait::async_trait]
impl PairingTransaction for PgPairingTransaction {
    async fn find_participant(
        &mut self,
        participant_id: Uuid,
    ) -> Result<Option<MentorshipParticipant>, ProgramError> {
        let participant = sqlx::query_as::<_, MentorshipParticipant>(&format!(
            "SELECT {PARTICIPANT_COLUMNS} FROM mentorship_participant
             WHERE program_id = $1 AND id = $2"
        ))
        .bind(self.program_id)
        .bind(participant_id)
        .fetch_optional(&mut *self.transaction)
        .await?;
        Ok(participant)
    }

    async fn active_matches_of_mentee(
        &mut self,
        mentee_id: Uuid,
    ) -> Result<Vec<MentorshipMatch>, ProgramError> {
        let matches = sqlx::query_as::<_, MentorshipMatch>(&format!(
            "SELECT {MATCH_COLUMNS} FROM mentorship_match
             WHERE program_id = $1 AND mentee_id = $2 AND status = 'active'
             ORDER BY starts_at, id"
        ))
        .bind(self.program_id)
        .bind(mentee_id)
        .fetch_all(&mut *self.transaction)
        .await?;
        Ok(matches)
    }

    async fn insert(&mut self, pairing: &MentorshipMatch) -> Result<(), ProgramError> {
        let result = sqlx::query(
            "INSERT INTO mentorship_match
                 (id, program_id, mentor_id, mentee_id, suggestion_id, confirmed_by_id,
                  status, starts_at, ends_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(pairing.id())
        .bind(pairing.program_id())
        .bind(pairing.mentor_id())
        .bind(pairing.mentee_id())
        .bind(pairing.suggestion_id())
        .bind(pairing.confirmed_by_id())
        .bind(pairing.status())
        .bind(pairing.starts_at())
        .bind(pairing.ends_at())
        .execute(&mut *self.transaction)
        .await;

        match result {
            Ok(_) => Ok(()),
            Err(sqlx::Error::Database(error))
                if error.is_unique_violation()
                    && error.constraint() == Some(UNIQUE_ACTIVE_PAIR) =>
            {
                Err(ProgramError::PairingRefused(PairingRefusal::AlreadyPaired))
            }
            Err(sqlx::Error::Database(error)) if error.is_check_violation() => {
                Err(ProgramError::PairingRefused(refusal_from_check_violation(
                    error.constraint(),
                    error.message(),
                )))
            }
            Err(error) => Err(error.into()),
        }
    }

    async fn commit(self) -> Result<(), ProgramError> {
        self.transaction.commit().await?;
        Ok(())
    }
}

/// Traduz um `check_violation` (23514) de `mentorship_match` no motivo da recusa.
///
/// Dois emissores existem: a restrição `CHECK` da tabela, identificada pelo
/// nome, e o gatilho `validate_mentorship_match`, que não nomeia restrição e é
/// identificado pelo texto da exceção. Uma violação que nenhum dos dois explica
/// (por exemplo, uma regra nova do gatilho ainda sem motivo próprio) é
/// [`PairingRefusal::ProgramNotAcceptingPairings`]: um conflito com o estado
/// atual, devolvido como recusa e não como falha técnica.
fn refusal_from_check_violation(constraint: Option<&str>, message: &str) -> PairingRefusal {
    if constraint == Some(CHECK_DISTINCT_PARTICIPANTS) {
        return PairingRefusal::SameParticipant;
    }
    if message.contains("maximum number of active mentors") {
        PairingRefusal::MentorCapacityReached
    } else if message.contains("requires active participants") {
        PairingRefusal::InactiveParticipant
    } else if message.contains("requires a veterano mentor and a calouro mentee") {
        PairingRefusal::RoleMismatch
    } else {
        PairingRefusal::ProgramNotAcceptingPairings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trigger_messages_map_to_their_refusal() {
        assert_eq!(
            refusal_from_check_violation(
                None,
                "mentee already has the maximum number of active mentors"
            ),
            PairingRefusal::MentorCapacityReached
        );
        assert_eq!(
            refusal_from_check_violation(None, "mentorship match requires active participants"),
            PairingRefusal::InactiveParticipant
        );
        assert_eq!(
            refusal_from_check_violation(
                None,
                "mentorship match requires a veterano mentor and a calouro mentee"
            ),
            PairingRefusal::RoleMismatch
        );
        assert_eq!(
            refusal_from_check_violation(
                None,
                "mentorship program does not accept matches at this time"
            ),
            PairingRefusal::ProgramNotAcceptingPairings
        );
    }

    #[test]
    fn distinct_participants_constraint_maps_to_same_participant() {
        assert_eq!(
            refusal_from_check_violation(
                Some(CHECK_DISTINCT_PARTICIPANTS),
                "new row violates check constraint"
            ),
            PairingRefusal::SameParticipant
        );
    }

    #[test]
    fn unknown_check_violation_is_still_a_refusal() {
        assert_eq!(
            refusal_from_check_violation(Some("chk_other"), "algo inesperado"),
            PairingRefusal::ProgramNotAcceptingPairings
        );
    }
}
