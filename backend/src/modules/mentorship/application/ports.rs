//! Contratos dos casos de uso de configuração, de inscrição e de pareamento
//! manual com os adaptadores de infraestrutura.
//!
//! As portas permitem que os casos de uso solicitem persistência e autorização
//! sem depender de HTTP ou de como o CA mantém os seus cargos.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::error::ProgramError;
use crate::modules::mentorship::domain::entities::{
    MentorshipMatch, MentorshipParticipant, MentorshipProgram,
};
use crate::modules::mentorship::domain::rules::ParticipationPolicy;
use crate::modules::mentorship::domain::{
    MentorshipMatchStatus, MentorshipParticipantRole, MentorshipParticipantStatus,
};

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

    /// Lista os programas cadastrados no CA para a tela de gestão.
    async fn list_for_management(
        &self,
        ca_id: Uuid,
    ) -> Result<Vec<MentorshipProgram>, ProgramError>;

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
/// Alimenta [`ParticipationPolicy::can_enroll_mentor`]. A implementação vigente
/// cruza a evidência institucional (`institutional_verification.course_name`)
/// com `academic_center_course`; `academic_enrollment` existe só na forma
/// mínima (`course_name`) e é gravada por [`Self::ensure_enrollment`]. Trocar a
/// origem do curso é outra implementação desta porta: a política e os casos de
/// uso não mudam.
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

    /// Garante o vínculo acadêmico de `user_id` com a instituição do CA `ca_id`
    /// e devolve o seu identificador (`academic_enrollment.id`).
    ///
    /// É um upsert idempotente a partir da verificação institucional vigente e
    /// do semestre de ingresso do usuário: chamar de novo devolve o mesmo
    /// identificador. As mesmas condições de [`Self::verified_course`] valem;
    /// sem elas devolve `Ok(None)` e nada é gravado.
    async fn ensure_enrollment(
        &self,
        ca_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<Uuid>, ProgramError>;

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

/// Filtros opcionais da listagem de participantes. `None` não filtra.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ParticipantFilter {
    /// Mantém só o papel informado.
    pub role: Option<MentorshipParticipantRole>,
    /// Mantém só a situação informada.
    pub status: Option<MentorshipParticipantStatus>,
}

/// Linha da listagem do gestor: a inscrição e os dados para identificá-la.
#[derive(Debug, Clone)]
pub struct ParticipantSummary {
    /// Inscrição no programa.
    pub participant: MentorshipParticipant,
    /// Apelido do usuário ou, na falta dele, o nome.
    pub display_name: String,
    /// Curso do vínculo acadêmico usado na inscrição.
    pub course_name: String,
}

/// Persiste as inscrições de participantes.
///
/// A inscrição passa por [`Self::lock_for_enrollment`], que bloqueia o programa
/// com `SELECT ... FOR SHARE`: serializa contra a reconfiguração (que usa
/// `FOR UPDATE`) sem serializar inscrições entre si. A unicidade
/// `(program_id, user_id)` fica a cargo do banco.
#[async_trait::async_trait]
pub trait MentorshipParticipantRepository: Send + Sync {
    /// Transação que conserva o bloqueio compartilhado até confirmar ou descartar.
    type Transaction: EnrollmentTransaction;

    /// Lê o programa sob bloqueio compartilhado. `Ok(None)` indica que não existe.
    ///
    /// Descartar a transação sem [`EnrollmentTransaction::commit`] libera o
    /// bloqueio sem gravar nada.
    async fn lock_for_enrollment(
        &self,
        program_id: Uuid,
    ) -> Result<Option<(MentorshipProgram, Self::Transaction)>, ProgramError>;

    /// Lê o programa sem bloqueá-lo. `Ok(None)` indica que não existe.
    async fn find_program(
        &self,
        program_id: Uuid,
    ) -> Result<Option<MentorshipProgram>, ProgramError>;

    /// Lê a inscrição `participant_id` do programa. `Ok(None)` se não pertence a ele.
    async fn find(
        &self,
        program_id: Uuid,
        participant_id: Uuid,
    ) -> Result<Option<MentorshipParticipant>, ProgramError>;

    /// Lê a inscrição de `user_id` no programa, de qualquer situação.
    async fn find_by_user(
        &self,
        program_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<MentorshipParticipant>, ProgramError>;

    /// Lista os participantes do programa conforme `filter`, em ordem estável
    /// (entrada no programa, depois identificador).
    async fn list(
        &self,
        program_id: Uuid,
        filter: ParticipantFilter,
    ) -> Result<Vec<ParticipantSummary>, ProgramError>;

    /// Grava a saída de `participant` (situação e `left_at`).
    ///
    /// # Erros
    ///
    /// [`ProgramError::InvalidParticipant`] se a inscrição gravada já estava
    /// inativa (saída concorrente) e [`ProgramError::ParticipantNotFound`] se
    /// ela não existe mais.
    async fn save_leave(&self, participant: &MentorshipParticipant) -> Result<(), ProgramError>;
}

/// Escrita da inscrição sob o bloqueio compartilhado do programa.
#[async_trait::async_trait]
pub trait EnrollmentTransaction: Send {
    /// Inscrição já existente de `user_id` no programa bloqueado, de qualquer situação.
    async fn existing_for_user(
        &mut self,
        user_id: Uuid,
    ) -> Result<Option<MentorshipParticipant>, ProgramError>;

    /// Grava a inscrição nova.
    ///
    /// # Erros
    ///
    /// [`ProgramError::AlreadyEnrolled`] se `(program_id, user_id)` já existe,
    /// inclusive por inscrição concorrente.
    async fn insert(&mut self, participant: &MentorshipParticipant) -> Result<(), ProgramError>;

    /// Confirma a transação e libera o bloqueio.
    async fn commit(self) -> Result<(), ProgramError>;
}

/// Leitura dos programas que aceitam inscrição, para a tela do estudante.
#[async_trait::async_trait]
pub trait OpenProgramCatalog: Send + Sync {
    /// Programas do CA `ca_id` com status aberto, em ordem estável (início da
    /// vigência, depois identificador). A vigência por data é conferida pelo
    /// chamador com [`MentorshipProgram::accepts_enrollment`]. CA inexistente
    /// devolve lista vazia.
    async fn open_programs(&self, ca_id: Uuid) -> Result<Vec<MentorshipProgram>, ProgramError>;

    /// Programas encerrados ou cuja janela de inscrição acabou, sem rascunhos.
    async fn past_programs(
        &self,
        ca_id: Uuid,
        institution: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<MentorshipProgram>, ProgramError>;
}

/// Linha da listagem do gestor: o vínculo e os dados para identificar o par.
#[derive(Debug, Clone)]
pub struct PairingSummary {
    /// Vínculo de apadrinhamento.
    pub pairing: MentorshipMatch,
    /// Apelido do padrinho ou, na falta dele, o nome.
    pub mentor_display_name: String,
    /// Curso do vínculo acadêmico usado na inscrição do padrinho.
    pub mentor_course_name: String,
    /// Apelido do afilhado ou, na falta dele, o nome.
    pub mentee_display_name: String,
    /// Curso do vínculo acadêmico usado na inscrição do afilhado.
    pub mentee_course_name: String,
}

/// Persiste os vínculos de padrinho e afilhado.
///
/// O pareamento passa por [`Self::lock_for_pairing`], que bloqueia o programa
/// com `SELECT ... FOR SHARE`, como a inscrição: serializa contra a
/// reconfiguração e o encerramento (`FOR UPDATE`) sem serializar pareamentos
/// entre si. A capacidade do afilhado e o par vigente único têm a palavra final
/// no banco (gatilho `validate_mentorship_match` e `uk_mentorship_match_active_pair`).
#[async_trait::async_trait]
pub trait MentorshipMatchRepository: Send + Sync {
    /// Transação que conserva o bloqueio compartilhado até confirmar ou descartar.
    type Transaction: PairingTransaction;

    /// Lê o programa sem bloqueá-lo. `Ok(None)` indica que não existe.
    async fn find_program(
        &self,
        program_id: Uuid,
    ) -> Result<Option<MentorshipProgram>, ProgramError>;

    /// Lê o programa sob bloqueio compartilhado. `Ok(None)` indica que não existe.
    ///
    /// Descartar a transação sem [`PairingTransaction::commit`] libera o
    /// bloqueio sem gravar nada.
    async fn lock_for_pairing(
        &self,
        program_id: Uuid,
    ) -> Result<Option<(MentorshipProgram, Self::Transaction)>, ProgramError>;

    /// Lista os vínculos do programa, com os dados do padrinho e do afilhado.
    ///
    /// `status` filtra pela situação; `None` traz vigentes e encerrados. A
    /// ordem é estável: início da vigência, depois identificador.
    async fn list(
        &self,
        program_id: Uuid,
        status: Option<MentorshipMatchStatus>,
    ) -> Result<Vec<PairingSummary>, ProgramError>;
}

/// Leitura e escrita do vínculo sob o bloqueio compartilhado do programa.
#[async_trait::async_trait]
pub trait PairingTransaction: Send {
    /// Lê a inscrição `participant_id` do programa bloqueado, de qualquer
    /// situação. `Ok(None)` se ela não pertence a ele.
    async fn find_participant(
        &mut self,
        participant_id: Uuid,
    ) -> Result<Option<MentorshipParticipant>, ProgramError>;

    /// Vínculos vigentes do afilhado `mentee_id`, para conferir o par único e
    /// o limite de padrinhos.
    async fn active_matches_of_mentee(
        &mut self,
        mentee_id: Uuid,
    ) -> Result<Vec<MentorshipMatch>, ProgramError>;

    /// Grava o vínculo novo.
    ///
    /// # Erros
    ///
    /// - [`ProgramError::PairingRefused`] com
    ///   [`AlreadyPaired`](super::error::PairingRefusal::AlreadyPaired) se o par
    ///   já tem vínculo vigente, inclusive por pareamento concorrente.
    /// - [`ProgramError::PairingRefused`] com
    ///   [`MentorCapacityReached`](super::error::PairingRefusal::MentorCapacityReached)
    ///   ou [`InactiveParticipant`](super::error::PairingRefusal::InactiveParticipant)
    ///   se o gatilho do banco recusar por disputa concorrente. Qualquer outra
    ///   recusa do banco também é `PairingRefused`, nunca [`ProgramError::Storage`].
    async fn insert(&mut self, pairing: &MentorshipMatch) -> Result<(), ProgramError>;

    /// Confirma a transação e libera o bloqueio.
    async fn commit(self) -> Result<(), ProgramError>;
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

        async fn ensure_enrollment(
            &self,
            _ca_id: Uuid,
            _user_id: Uuid,
        ) -> Result<Option<Uuid>, ProgramError> {
            Ok(self.verified.as_ref().map(|_| Uuid::new_v4()))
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
