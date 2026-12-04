//! Origem provisória do curso dos participantes (§ 9.6).
//!
//! **Limitação conhecida:** `academic_enrollment` existe só na forma mínima
//! (`course_name`, sem a tabela `course`) e não há `represented_course`. Esta
//! implementação ainda deriva o curso da verificação institucional e grava a
//! matrícula mínima na inscrição ([`ParticipantCourseLookup::ensure_enrollment`]):
//!
//! - cursos representados: `academic_center_course` do CA do programa;
//! - curso do veterano: `institutional_verification.course_name`, a evidência do
//!   diretório, aceita só se a verificação estudantil está confirmada, não
//!   venceu, pertence à instituição do CA (tenant e grupo estudantil iguais aos
//!   da instituição, como na política de eleições) e o usuário não está inativo.
//!
//! A troca por `course_id` é uma nova implementação de
//! [`ParticipantCourseLookup`]; a política de participação não muda.

use uuid::Uuid;

use crate::infrastructure::database::PgDatabase;

use super::super::application::{error::ProgramError, ports::ParticipantCourseLookup};

/// Implementação provisória de [`ParticipantCourseLookup`] sobre PostgreSQL.
///
/// Clonar compartilha o pool de [`PgDatabase`].
#[derive(Debug, Clone)]
pub struct VerifiedCourseLookup {
    database: PgDatabase,
}

impl VerifiedCourseLookup {
    /// Cria o adaptador sobre o acesso PostgreSQL compartilhado.
    pub fn new(database: PgDatabase) -> Self {
        Self { database }
    }
}

#[async_trait::async_trait]
impl ParticipantCourseLookup for VerifiedCourseLookup {
    async fn represented_courses(&self, ca_id: Uuid) -> Result<Vec<String>, ProgramError> {
        let courses = sqlx::query_scalar(
            "SELECT course_name FROM academic_center_course
             WHERE academic_center_id = $1
             ORDER BY course_name",
        )
        .bind(ca_id)
        .fetch_all(&self.database.pool)
        .await?;
        Ok(courses)
    }

    async fn verified_course(
        &self,
        ca_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<String>, ProgramError> {
        let course = sqlx::query_scalar(
            "SELECT btrim(v.course_name)
             FROM academic_center c
             JOIN institution i ON i.id = c.institution_id
             JOIN institutional_verification v ON v.institution_id = i.id
             JOIN app_user u ON u.id = v.user_id
             WHERE c.id = $1 AND v.user_id = $2
               AND v.student_membership_confirmed
               AND v.microsoft_tenant_id = i.microsoft_tenant_id
               AND v.microsoft_student_group_id = i.microsoft_student_group_id
               AND v.checked_at <= clock_timestamp()
               AND v.expires_at > clock_timestamp()
               AND u.status <> 'inactive'",
        )
        .bind(ca_id)
        .bind(user_id)
        .fetch_optional(&self.database.pool)
        .await?;
        Ok(course)
    }

    async fn ensure_enrollment(
        &self,
        ca_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<Uuid>, ProgramError> {
        // Mesmas condições de `verified_course`; sem elas o SELECT não produz
        // linha e nada é gravado.
        let enrollment_id = sqlx::query_scalar(
            "INSERT INTO academic_enrollment
                 (user_id, institution_id, course_name, entry_semester, last_verified_at)
             SELECT u.id, i.id, btrim(v.course_name), u.institution_entry_semester,
                    clock_timestamp()
             FROM academic_center c
             JOIN institution i ON i.id = c.institution_id
             JOIN institutional_verification v ON v.institution_id = i.id
             JOIN app_user u ON u.id = v.user_id
             WHERE c.id = $1 AND v.user_id = $2
               AND v.student_membership_confirmed
               AND v.microsoft_tenant_id = i.microsoft_tenant_id
               AND v.microsoft_student_group_id = i.microsoft_student_group_id
               AND v.checked_at <= clock_timestamp()
               AND v.expires_at > clock_timestamp()
               AND u.status <> 'inactive'
             ON CONFLICT (user_id, institution_id, course_name)
             DO UPDATE SET last_verified_at = EXCLUDED.last_verified_at,
                           entry_semester = EXCLUDED.entry_semester
             RETURNING id",
        )
        .bind(ca_id)
        .bind(user_id)
        .fetch_optional(&self.database.pool)
        .await?;
        Ok(enrollment_id)
    }
}
