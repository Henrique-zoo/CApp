//! Contratos dos casos de uso de configuração com os adaptadores de infraestrutura.
//!
//! A autorização e a persistência são portas: o serviço não conhece SQL, HTTP
//! nem a regra de permissão vigente. A implementação provisória da autorização
//! (criador do programa ou gestor do CA) pode ser trocada pelo RBAC real sem
//! alterar os casos de uso.

use uuid::Uuid;

use super::error::ProgramError;
use crate::modules::mentorship::domain::entities::MentorshipProgram;
use crate::modules::mentorship::domain::rules::ParticipationPolicy;

/// Decide se um usuário pode gerir o apadrinhamento ("Gerenciar o apadrinhamento").
///
/// A porta recebe apenas identidades; não conhece sessão nem HTTP. Falha técnica
/// da consulta é [`ProgramError::Storage`], nunca uma negativa implícita.
#[async_trait::async_trait]
pub trait MentorshipAuthorization: Send + Sync {
    /// Indica se `actor` pode criar programas no CA `ca_id`.
    ///
    /// Um CA inexistente nunca autoriza.
    async fn can_create_program(&self, actor: Uuid, ca_id: Uuid) -> Result<bool, ProgramError>;

    /// Indica se `actor` pode ler, configurar, abrir e encerrar `program`.
    async fn can_manage_program(
        &self,
        actor: Uuid,
        program: &MentorshipProgram,
    ) -> Result<bool, ProgramError>;
}

/// Persiste o programa de apadrinhamento.
///
/// O serviço valida e decide; o adaptador só grava. Alterações de um programa
/// existente passam por [`Self::lock`], que serializa configuração, abertura e
/// encerramento (`SELECT ... FOR UPDATE`).
#[async_trait::async_trait]
pub trait MentorshipProgramRepository: Send + Sync {
    /// Transação que conserva o bloqueio do programa até gravar ou descartar.
    type Transaction: ProgramTransaction;

    /// Grava um programa novo, em rascunho.
    ///
    /// # Erros
    ///
    /// [`ProgramError::NotFound`] se o CA não existe.
    async fn insert(&self, program: &MentorshipProgram) -> Result<(), ProgramError>;

    /// Lê o programa sem bloqueá-lo. `Ok(None)` indica que não existe.
    async fn find(&self, program_id: Uuid) -> Result<Option<MentorshipProgram>, ProgramError>;

    /// Lê o programa sob bloqueio de escrita. `Ok(None)` indica que não existe.
    ///
    /// Descartar a transação sem [`ProgramTransaction::save`] libera o bloqueio
    /// sem alterar nada.
    async fn lock(
        &self,
        program_id: Uuid,
    ) -> Result<Option<(MentorshipProgram, Self::Transaction)>, ProgramError>;
}

/// Origem do curso do veterano e dos cursos representados pelo CA (§ 9.6).
///
/// Alimenta [`ParticipationPolicy::can_enroll_mentor`]. Ainda não existe
/// `academic_enrollment`, então a implementação vigente cruza a evidência
/// institucional (`institutional_verification.course_name`) com
/// `academic_center_course`. Quando a matrícula existir, basta outra
/// implementação desta porta: a política e os casos de uso não mudam.
///
/// Falha técnica é [`ProgramError::Storage`]; nunca vira "sem curso".
#[async_trait::async_trait]
pub trait ParticipantCourseLookup: Send + Sync {
    /// Cursos representados pelo CA `ca_id`, em ordem estável. CA inexistente
    /// ou sem cursos devolve lista vazia.
    async fn represented_courses(&self, ca_id: Uuid) -> Result<Vec<String>, ProgramError>;

    /// Curso comprovado de `user_id` perante a instituição do CA `ca_id`.
    ///
    /// `Ok(None)` quando não há curso comprovado: usuário sem verificação
    /// estudantil confirmada, verificação vencida ou de outra instituição, ou
    /// usuário inativo. Quem não tem curso comprovado não tem direitos
    /// estudantis.
    async fn verified_course(
        &self,
        ca_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<String>, ProgramError>;

    /// Indica se `user_id` pode se inscrever como padrinho no CA `ca_id`.
    ///
    /// Sem curso comprovado a resposta é sempre `false`, mesmo com
    /// `allow_other_courses` ligado: o alcance multicurso amplia os cursos
    /// aceitos, não dispensa a comprovação.
    async fn can_enroll_mentor(
        &self,
        policy: &ParticipationPolicy,
        ca_id: Uuid,
        user_id: Uuid,
    ) -> Result<bool, ProgramError> {
        let Some(course) = self.verified_course(ca_id, user_id).await? else {
            return Ok(false);
        };
        let represented = self.represented_courses(ca_id).await?;
        Ok(policy.can_enroll_mentor(&represented, &course))
    }
}

/// Escrita do estado decidido pelo serviço sob o bloqueio do programa.
#[async_trait::async_trait]
pub trait ProgramTransaction: Send {
    /// Persiste estado e configuração do programa e confirma a transação.
    async fn save(self, program: &MentorshipProgram) -> Result<(), ProgramError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::mentorship::domain::MatchingStrategy;
    use crate::modules::mentorship::domain::entities::program::ProgramConfig;
    use chrono::{TimeZone, Utc};

    struct FakeLookup {
        courses: Vec<String>,
        verified: Option<String>,
    }

    #[async_trait::async_trait]
    impl ParticipantCourseLookup for FakeLookup {
        async fn represented_courses(&self, _ca_id: Uuid) -> Result<Vec<String>, ProgramError> {
            Ok(self.courses.clone())
        }

        async fn verified_course(
            &self,
            _ca_id: Uuid,
            _user_id: Uuid,
        ) -> Result<Option<String>, ProgramError> {
            Ok(self.verified.clone())
        }
    }

    fn policy(allow_other_courses: bool) -> ParticipationPolicy {
        let program = MentorshipProgram::draft(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            ProgramConfig {
                name: "Apadrinhamento".into(),
                matching_strategy: MatchingStrategy::Manual,
                mentors_per_mentee: 1,
                allow_other_courses,
                starts_at: Utc.with_ymd_and_hms(2026, 3, 1, 12, 0, 0).unwrap(),
                ends_at: None,
            },
        )
        .unwrap();
        ParticipationPolicy::for_program(&program)
    }

    async fn can_enroll(
        allow_other_courses: bool,
        verified: Option<&str>,
    ) -> Result<bool, ProgramError> {
        let lookup = FakeLookup {
            courses: vec!["Ciência da Computação".into()],
            verified: verified.map(str::to_owned),
        };
        lookup
            .can_enroll_mentor(&policy(allow_other_courses), Uuid::new_v4(), Uuid::new_v4())
            .await
    }

    #[tokio::test]
    async fn can_enroll_mentor_accepts_represented_course() {
        assert!(
            can_enroll(false, Some("Ciência da Computação"))
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn can_enroll_mentor_gates_other_courses_by_configuration() {
        assert!(!can_enroll(false, Some("Medicina")).await.unwrap());
        assert!(can_enroll(true, Some("Medicina")).await.unwrap());
    }

    #[tokio::test]
    async fn can_enroll_mentor_requires_a_verified_course_even_across_courses() {
        assert!(!can_enroll(true, None).await.unwrap());
        assert!(!can_enroll(false, None).await.unwrap());
    }
}
