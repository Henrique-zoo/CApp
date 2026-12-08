//! Casos de uso de inscrição e gerenciamento de participantes (§ 9.1).
//!
//! O próprio usuário declara o papel (calouro ou veterano); o serviço só valida
//! a elegibilidade:
//!
//! - o programa precisa aceitar inscrição no instante (aberto e dentro das datas);
//! - o usuário precisa de verificação estudantil válida na instituição do CA
//!   (calouro e veterano);
//! - o veterano ainda precisa passar por
//!   [`ParticipationPolicy::can_enroll_mentor`](crate::modules::mentorship::domain::rules::ParticipationPolicy::can_enroll_mentor):
//!   curso representado pelo CA ou programa com `allow_other_courses`. A
//!   restrição de curso não vale para o calouro.
//!
//! A inscrição lê o programa sob bloqueio compartilhado
//! ([`MentorshipParticipantRepository::lock_for_enrollment`]), o que a serializa
//! contra a reconfiguração do programa sem serializar inscrições entre si.
//!
//! O papel não pode ser corrigido depois: o banco o torna imutável e a
//! unicidade `(programa, usuário)` impede nova inscrição após a saída. Sair do
//! programa só desativa o participante. Criar vínculos pertence ao pareamento
//! manual (`ManualPairingService`, § 9.2); encerrá-los ainda não tem caso de
//! uso. Vínculos vigentes de quem saiu ou foi removido continuam vigentes até
//! que esse encerramento exista.
//!
//! `include_other_courses_in_quiz` pertence ao quiz (§ 9.7) e nasce `false`.
//!
//! Gestão e listagem passam por [`MentorshipAuthorization::can_manage_program`]
//! antes de revelar qualquer dado, como no serviço de configuração.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::super::{
    commands::{EnrollParticipant, LeaveProgram, RemoveParticipant},
    error::{NotEligibleReason, ProgramError},
    ports::{
        EnrollmentTransaction, MentorshipAuthorization, MentorshipParticipantRepository,
        OpenProgramCatalog, ParticipantCourseLookup, ParticipantFilter, ParticipantSummary,
    },
    queries::{GetOwnParticipation, ListOpenPrograms, ListParticipants},
};
use crate::modules::mentorship::domain::entities::{MentorshipParticipant, MentorshipProgram};
use crate::modules::mentorship::domain::rules::ParticipationPolicy;

/// Coordena domínio, elegibilidade, autorização e persistência dos participantes.
#[derive(Debug, Clone)]
pub struct ParticipantEnrollmentService<P, C, L, A> {
    participants: P,
    catalog: C,
    courses: L,
    authorization: A,
}

impl<P, C, L, A> ParticipantEnrollmentService<P, C, L, A>
where
    P: MentorshipParticipantRepository,
    C: OpenProgramCatalog,
    L: ParticipantCourseLookup,
    A: MentorshipAuthorization,
{
    /// Monta o serviço sobre as portas de persistência, curso e autorização.
    pub fn new(participants: P, catalog: C, courses: L, authorization: A) -> Self {
        Self {
            participants,
            catalog,
            courses,
            authorization,
        }
    }

    /// Inscreve o próprio ator no programa com o papel declarado.
    ///
    /// # Erros
    ///
    /// - [`ProgramError::NotFound`] se o programa não existe.
    /// - [`ProgramError::EnrollmentClosed`] se o programa não aceita inscrição
    ///   em `command.now` (rascunho, encerrado ou fora da vigência).
    /// - [`ProgramError::NotEligible`] com
    ///   [`NotEligibleReason::NotVerifiedStudent`] sem verificação estudantil
    ///   válida, ou [`NotEligibleReason::CourseNotAllowed`] para veterano de
    ///   curso fora do alcance do programa.
    /// - [`ProgramError::AlreadyEnrolled`] se já há inscrição do ator no
    ///   programa, ativa ou não, inclusive por inscrição concorrente.
    ///
    /// Em erro nenhuma inscrição é gravada.
    pub async fn enroll(
        &self,
        command: EnrollParticipant,
    ) -> Result<MentorshipParticipant, ProgramError> {
        let (program, mut transaction) = self
            .participants
            .lock_for_enrollment(command.program_id)
            .await?
            .ok_or(ProgramError::NotFound)?;
        if !program.accepts_enrollment(command.now) {
            return Err(ProgramError::EnrollmentClosed);
        }

        let enrollment_id = self
            .courses
            .ensure_enrollment(program.ca_id(), command.actor)
            .await?
            .ok_or(ProgramError::NotEligible(
                NotEligibleReason::NotVerifiedStudent,
            ))?;
        if command.role.is_mentor() {
            let policy = ParticipationPolicy::for_program(&program);
            if !self
                .courses
                .can_enroll_mentor(&policy, program.ca_id(), command.actor)
                .await?
            {
                return Err(ProgramError::NotEligible(
                    NotEligibleReason::CourseNotAllowed,
                ));
            }
        }

        if transaction
            .existing_for_user(command.actor)
            .await?
            .is_some()
        {
            return Err(ProgramError::AlreadyEnrolled);
        }
        let participant = MentorshipParticipant::enroll(
            Uuid::new_v4(),
            &program,
            command.actor,
            enrollment_id,
            command.role,
            false,
            command.now,
            &[],
        )
        .map_err(|_| ProgramError::InvalidParticipant)?;

        transaction.insert(&participant).await?;
        transaction.commit().await?;
        Ok(participant)
    }

    /// Lê a inscrição do próprio ator no programa, de qualquer situação.
    ///
    /// # Erros
    ///
    /// [`ProgramError::ParticipantNotFound`] se o ator não está inscrito.
    pub async fn get_own_participation(
        &self,
        query: GetOwnParticipation,
    ) -> Result<MentorshipParticipant, ProgramError> {
        self.participants
            .find_by_user(query.program_id, query.actor)
            .await?
            .ok_or(ProgramError::ParticipantNotFound)
    }

    /// O próprio ator sai do programa. Permitido com o programa aberto ou
    /// encerrado; a inscrição permanece como histórico.
    ///
    /// # Erros
    ///
    /// - [`ProgramError::ParticipantNotFound`] se o ator não está inscrito.
    /// - [`ProgramError::InvalidParticipant`] se a inscrição já está inativa.
    pub async fn leave(
        &self,
        command: LeaveProgram,
    ) -> Result<MentorshipParticipant, ProgramError> {
        let mut participant = self
            .participants
            .find_by_user(command.program_id, command.actor)
            .await?
            .ok_or(ProgramError::ParticipantNotFound)?;
        participant
            .leave(command.now)
            .map_err(|_| ProgramError::InvalidParticipant)?;
        self.participants.save_leave(&participant).await?;
        Ok(participant)
    }

    /// Um gestor retira um participante do programa; a inscrição vira histórico.
    ///
    /// # Erros
    ///
    /// - [`ProgramError::NotFound`] e [`ProgramError::Forbidden`], como em
    ///   [`Self::list_participants`].
    /// - [`ProgramError::ParticipantNotFound`] se a inscrição não pertence ao programa.
    /// - [`ProgramError::InvalidParticipant`] se já está inativa.
    pub async fn remove(
        &self,
        command: RemoveParticipant,
    ) -> Result<MentorshipParticipant, ProgramError> {
        self.manageable_program(command.actor, command.program_id)
            .await?;
        let mut participant = self
            .participants
            .find(command.program_id, command.participant_id)
            .await?
            .ok_or(ProgramError::ParticipantNotFound)?;
        participant
            .leave(command.now)
            .map_err(|_| ProgramError::InvalidParticipant)?;
        self.participants.save_leave(&participant).await?;
        Ok(participant)
    }

    /// Lista os participantes do programa, com filtro por papel e situação.
    ///
    /// # Erros
    ///
    /// [`ProgramError::NotFound`] se o programa não existe e
    /// [`ProgramError::Forbidden`] se o ator não pode geri-lo.
    pub async fn list_participants(
        &self,
        query: ListParticipants,
    ) -> Result<Vec<ParticipantSummary>, ProgramError> {
        self.manageable_program(query.actor, query.program_id)
            .await?;
        self.participants
            .list(
                query.program_id,
                ParticipantFilter {
                    role: query.role,
                    status: query.status,
                },
            )
            .await
    }

    /// Lista os programas do CA que aceitam inscrição em `query.now`.
    ///
    /// Exige curso verificado na instituição do CA, para não expor programas a
    /// contas sem direitos estudantis.
    ///
    /// # Erros
    ///
    /// [`ProgramError::NotEligible`] com [`NotEligibleReason::NotVerifiedStudent`]
    /// sem verificação válida (inclui CA inexistente).
    pub async fn list_open_programs(
        &self,
        query: ListOpenPrograms,
    ) -> Result<Vec<MentorshipProgram>, ProgramError> {
        if self
            .courses
            .verified_course(query.ca_id, query.actor)
            .await?
            .is_none()
        {
            return Err(ProgramError::NotEligible(
                NotEligibleReason::NotVerifiedStudent,
            ));
        }
        let programs = self.catalog.open_programs(query.ca_id).await?;
        Ok(programs
            .into_iter()
            .filter(|program| program.accepts_enrollment(query.now))
            .collect())
    }

    /// Lista para a comunidade da instituição os programas anteriores do CA.
    pub async fn list_program_history(
        &self,
        ca_id: Uuid,
        institution: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<MentorshipProgram>, ProgramError> {
        self.catalog.past_programs(ca_id, institution, now).await
    }

    /// Lê o programa e confere que o ator pode geri-lo.
    async fn manageable_program(
        &self,
        actor: Uuid,
        program_id: Uuid,
    ) -> Result<MentorshipProgram, ProgramError> {
        let program = self
            .participants
            .find_program(program_id)
            .await?
            .ok_or(ProgramError::NotFound)?;
        if self
            .authorization
            .can_manage_program(actor, &program)
            .await?
        {
            Ok(program)
        } else {
            Err(ProgramError::Forbidden)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::mentorship::domain::entities::program::ProgramConfig;
    use crate::modules::mentorship::domain::{
        MatchingStrategy, MentorshipParticipantRole, MentorshipParticipantStatus,
        MentorshipProgramStatus,
    };
    use chrono::{DateTime, TimeZone, Utc};
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use MentorshipParticipantRole::{Calouro, Veterano};

    fn at(month: u32, day: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, month, day, 12, 0, 0).unwrap()
    }

    #[derive(Default)]
    struct State {
        programs: HashMap<Uuid, MentorshipProgram>,
        participants: Vec<MentorshipParticipant>,
    }

    type Shared = Arc<Mutex<State>>;

    /// Repositório e catálogo em memória sobre o mesmo estado.
    #[derive(Clone, Default)]
    struct FakeRepository {
        state: Shared,
        fail_insert: bool,
    }

    struct FakeEnrollment {
        state: Shared,
        program_id: Uuid,
        fail_insert: bool,
    }

    #[async_trait::async_trait]
    impl MentorshipParticipantRepository for FakeRepository {
        type Transaction = FakeEnrollment;

        async fn lock_for_enrollment(
            &self,
            program_id: Uuid,
        ) -> Result<Option<(MentorshipProgram, FakeEnrollment)>, ProgramError> {
            let program = self
                .state
                .lock()
                .unwrap()
                .programs
                .get(&program_id)
                .cloned();
            Ok(program.map(|program| {
                (
                    program,
                    FakeEnrollment {
                        state: self.state.clone(),
                        program_id,
                        fail_insert: self.fail_insert,
                    },
                )
            }))
        }

        async fn find_program(
            &self,
            program_id: Uuid,
        ) -> Result<Option<MentorshipProgram>, ProgramError> {
            Ok(self
                .state
                .lock()
                .unwrap()
                .programs
                .get(&program_id)
                .cloned())
        }

        async fn find(
            &self,
            program_id: Uuid,
            participant_id: Uuid,
        ) -> Result<Option<MentorshipParticipant>, ProgramError> {
            Ok(self
                .state
                .lock()
                .unwrap()
                .participants
                .iter()
                .find(|p| p.program_id() == program_id && p.id() == participant_id)
                .cloned())
        }

        async fn find_by_user(
            &self,
            program_id: Uuid,
            user_id: Uuid,
        ) -> Result<Option<MentorshipParticipant>, ProgramError> {
            Ok(self
                .state
                .lock()
                .unwrap()
                .participants
                .iter()
                .find(|p| p.program_id() == program_id && p.user_id() == user_id)
                .cloned())
        }

        async fn list(
            &self,
            program_id: Uuid,
            filter: ParticipantFilter,
        ) -> Result<Vec<ParticipantSummary>, ProgramError> {
            Ok(self
                .state
                .lock()
                .unwrap()
                .participants
                .iter()
                .filter(|p| p.program_id() == program_id)
                .filter(|p| filter.role.is_none_or(|role| p.role() == role))
                .filter(|p| filter.status.is_none_or(|status| p.status() == status))
                .map(|p| ParticipantSummary {
                    participant: p.clone(),
                    display_name: "Aluno".into(),
                    course_name: "Ciência da Computação".into(),
                })
                .collect())
        }

        async fn save_leave(
            &self,
            participant: &MentorshipParticipant,
        ) -> Result<(), ProgramError> {
            let mut state = self.state.lock().unwrap();
            let stored = state
                .participants
                .iter_mut()
                .find(|p| p.id() == participant.id())
                .ok_or(ProgramError::ParticipantNotFound)?;
            *stored = participant.clone();
            Ok(())
        }
    }

    #[async_trait::async_trait]
    impl EnrollmentTransaction for FakeEnrollment {
        async fn existing_for_user(
            &mut self,
            user_id: Uuid,
        ) -> Result<Option<MentorshipParticipant>, ProgramError> {
            Ok(self
                .state
                .lock()
                .unwrap()
                .participants
                .iter()
                .find(|p| p.program_id() == self.program_id && p.user_id() == user_id)
                .cloned())
        }

        async fn insert(
            &mut self,
            participant: &MentorshipParticipant,
        ) -> Result<(), ProgramError> {
            if self.fail_insert {
                return Err(ProgramError::Storage("falha simulada".into()));
            }
            let mut state = self.state.lock().unwrap();
            if state.participants.iter().any(|p| {
                p.program_id() == participant.program_id() && p.user_id() == participant.user_id()
            }) {
                return Err(ProgramError::AlreadyEnrolled);
            }
            state.participants.push(participant.clone());
            Ok(())
        }

        async fn commit(self) -> Result<(), ProgramError> {
            Ok(())
        }
    }

    #[async_trait::async_trait]
    impl OpenProgramCatalog for FakeRepository {
        async fn past_programs(
            &self,
            _ca_id: Uuid,
            _institution: Uuid,
            _now: DateTime<Utc>,
        ) -> Result<Vec<MentorshipProgram>, ProgramError> {
            Ok(Vec::new())
        }

        async fn open_programs(&self, ca_id: Uuid) -> Result<Vec<MentorshipProgram>, ProgramError> {
            let mut programs: Vec<_> = self
                .state
                .lock()
                .unwrap()
                .programs
                .values()
                .filter(|p| p.ca_id() == ca_id && p.status() == MentorshipProgramStatus::Open)
                .cloned()
                .collect();
            programs.sort_by_key(|p| (p.starts_at(), p.id()));
            Ok(programs)
        }
    }

    /// Cursos representados pelo CA e curso comprovado por usuário.
    #[derive(Clone, Default)]
    struct FakeLookup {
        represented: Vec<String>,
        verified: Arc<Mutex<HashMap<Uuid, String>>>,
    }

    #[async_trait::async_trait]
    impl ParticipantCourseLookup for FakeLookup {
        async fn represented_courses(&self, _ca_id: Uuid) -> Result<Vec<String>, ProgramError> {
            Ok(self.represented.clone())
        }

        async fn verified_course(
            &self,
            _ca_id: Uuid,
            user_id: Uuid,
        ) -> Result<Option<String>, ProgramError> {
            Ok(self.verified.lock().unwrap().get(&user_id).cloned())
        }

        /// O identificador da matrícula é o do usuário, o que a torna idempotente.
        async fn ensure_enrollment(
            &self,
            _ca_id: Uuid,
            user_id: Uuid,
        ) -> Result<Option<Uuid>, ProgramError> {
            Ok(self
                .verified
                .lock()
                .unwrap()
                .contains_key(&user_id)
                .then_some(user_id))
        }
    }

    #[derive(Clone)]
    struct FakeAuthorization {
        allowed: Uuid,
    }

    #[async_trait::async_trait]
    impl MentorshipAuthorization for FakeAuthorization {
        async fn can_create_program(
            &self,
            actor: Uuid,
            _ca_id: Uuid,
        ) -> Result<bool, ProgramError> {
            Ok(actor == self.allowed)
        }

        async fn can_manage_program(
            &self,
            actor: Uuid,
            _program: &MentorshipProgram,
        ) -> Result<bool, ProgramError> {
            Ok(actor == self.allowed)
        }
    }

    type Service =
        ParticipantEnrollmentService<FakeRepository, FakeRepository, FakeLookup, FakeAuthorization>;

    struct Fixture {
        service: Service,
        repository: FakeRepository,
        lookup: FakeLookup,
        manager: Uuid,
        ca_id: Uuid,
    }

    const COURSE: &str = "Ciência da Computação";

    fn fixture() -> Fixture {
        let manager = Uuid::new_v4();
        let repository = FakeRepository::default();
        let lookup = FakeLookup {
            represented: vec![COURSE.into()],
            ..FakeLookup::default()
        };
        Fixture {
            service: ParticipantEnrollmentService::new(
                repository.clone(),
                repository.clone(),
                lookup.clone(),
                FakeAuthorization { allowed: manager },
            ),
            repository,
            lookup,
            manager,
            ca_id: Uuid::new_v4(),
        }
    }

    impl Fixture {
        fn config(allow_other_courses: bool) -> ProgramConfig {
            ProgramConfig {
                name: "Apadrinhamento 2026.1".into(),
                matching_strategy: MatchingStrategy::Manual,
                mentors_per_mentee: 1,
                allow_other_courses,
                starts_at: at(3, 1),
                ends_at: Some(at(7, 1)),
            }
        }

        /// Programa do CA da fixture, vigente de 1/3 a 1/7 de 2026.
        fn add_program(&self, allow_other_courses: bool, status: MentorshipProgramStatus) -> Uuid {
            self.add_program_in(self.ca_id, allow_other_courses, status)
        }

        fn add_program_in(
            &self,
            ca_id: Uuid,
            allow_other_courses: bool,
            status: MentorshipProgramStatus,
        ) -> Uuid {
            let mut program = MentorshipProgram::draft(
                Uuid::new_v4(),
                ca_id,
                self.manager,
                Self::config(allow_other_courses),
            )
            .unwrap();
            if status != MentorshipProgramStatus::Draft {
                program.open().unwrap();
            }
            if status == MentorshipProgramStatus::Closed {
                program.close().unwrap();
            }
            let id = program.id();
            self.repository
                .state
                .lock()
                .unwrap()
                .programs
                .insert(id, program);
            id
        }

        fn open_program(&self, allow_other_courses: bool) -> Uuid {
            self.add_program(allow_other_courses, MentorshipProgramStatus::Open)
        }

        fn verified_user(&self, course: &str) -> Uuid {
            let user = Uuid::new_v4();
            self.lookup
                .verified
                .lock()
                .unwrap()
                .insert(user, course.to_owned());
            user
        }

        async fn enroll(
            &self,
            actor: Uuid,
            program_id: Uuid,
            role: MentorshipParticipantRole,
        ) -> Result<MentorshipParticipant, ProgramError> {
            self.service
                .enroll(EnrollParticipant {
                    actor,
                    program_id,
                    role,
                    now: at(4, 1),
                })
                .await
        }

        fn stored_count(&self) -> usize {
            self.repository.state.lock().unwrap().participants.len()
        }
    }

    #[tokio::test]
    async fn enroll_creates_active_participant_with_declared_role() {
        let f = fixture();
        let program_id = f.open_program(false);
        let mentee = f.verified_user("Medicina");
        let mentor = f.verified_user(COURSE);

        let calouro = f.enroll(mentee, program_id, Calouro).await.unwrap();
        let veterano = f.enroll(mentor, program_id, Veterano).await.unwrap();

        assert_eq!(calouro.role(), Calouro);
        assert_eq!(calouro.status(), MentorshipParticipantStatus::Active);
        assert_eq!(calouro.program_id(), program_id);
        assert_eq!(calouro.user_id(), mentee);
        assert_eq!(calouro.enrollment_id(), mentee);
        assert_eq!(calouro.joined_at(), at(4, 1));
        assert!(!calouro.include_other_courses_in_quiz());
        assert_eq!(veterano.role(), Veterano);
        assert!(!veterano.include_other_courses_in_quiz());
        assert_eq!(f.stored_count(), 2);
    }

    #[tokio::test]
    async fn mentor_course_restriction_depends_on_program_reach_and_skips_mentees() {
        let f = fixture();
        let restricted = f.open_program(false);
        let multi_course = f.open_program(true);
        let outsider = f.verified_user("Medicina");

        let refused = f.enroll(outsider, restricted, Veterano).await;
        assert!(matches!(
            refused,
            Err(ProgramError::NotEligible(
                NotEligibleReason::CourseNotAllowed
            ))
        ));
        assert_eq!(f.stored_count(), 0);

        f.enroll(outsider, multi_course, Veterano).await.unwrap();
        // A restrição de curso não vale para o calouro.
        f.enroll(outsider, restricted, Calouro).await.unwrap();
    }

    #[tokio::test]
    async fn enroll_requires_verified_student_for_any_role() {
        let f = fixture();
        let program_id = f.open_program(true);
        let stranger = Uuid::new_v4();

        for role in [Calouro, Veterano] {
            let result = f.enroll(stranger, program_id, role).await;
            assert!(matches!(
                result,
                Err(ProgramError::NotEligible(
                    NotEligibleReason::NotVerifiedStudent
                ))
            ));
        }
        assert_eq!(f.stored_count(), 0);
    }

    #[tokio::test]
    async fn enroll_refuses_programs_that_do_not_accept_enrollment() {
        let f = fixture();
        let user = f.verified_user(COURSE);
        let draft = f.add_program(false, MentorshipProgramStatus::Draft);
        let closed = f.add_program(false, MentorshipProgramStatus::Closed);
        let open = f.open_program(false);

        for program_id in [draft, closed] {
            let result = f.enroll(user, program_id, Calouro).await;
            assert!(matches!(result, Err(ProgramError::EnrollmentClosed)));
        }
        for now in [at(2, 28), at(7, 1)] {
            let result = f
                .service
                .enroll(EnrollParticipant {
                    actor: user,
                    program_id: open,
                    role: Calouro,
                    now,
                })
                .await;
            assert!(matches!(result, Err(ProgramError::EnrollmentClosed)));
        }
        let missing = f.enroll(user, Uuid::new_v4(), Calouro).await;
        assert!(matches!(missing, Err(ProgramError::NotFound)));
        assert_eq!(f.stored_count(), 0);
    }

    #[tokio::test]
    async fn enroll_twice_is_refused_even_after_leaving_or_with_another_role() {
        let f = fixture();
        let program_id = f.open_program(false);
        let user = f.verified_user(COURSE);
        f.enroll(user, program_id, Calouro).await.unwrap();

        for role in [Calouro, Veterano] {
            let result = f.enroll(user, program_id, role).await;
            assert!(matches!(result, Err(ProgramError::AlreadyEnrolled)));
        }

        f.service
            .leave(LeaveProgram {
                actor: user,
                program_id,
                now: at(5, 1),
            })
            .await
            .unwrap();
        let after_leave = f.enroll(user, program_id, Veterano).await;
        assert!(matches!(after_leave, Err(ProgramError::AlreadyEnrolled)));
        assert_eq!(f.stored_count(), 1);

        // Outro programa não é afetado.
        let other = f.open_program(false);
        f.enroll(user, other, Veterano).await.unwrap();
    }

    #[tokio::test]
    async fn concurrent_duplicate_reported_by_the_repository_is_already_enrolled() {
        let f = fixture();
        let program_id = f.open_program(false);
        let user = f.verified_user(COURSE);
        let participant = f.enroll(user, program_id, Calouro).await.unwrap();

        // O banco recusa o par repetido mesmo que a leitura prévia não o tenha visto.
        let mut transaction = FakeEnrollment {
            state: f.repository.state.clone(),
            program_id,
            fail_insert: false,
        };
        assert!(matches!(
            transaction.insert(&participant).await,
            Err(ProgramError::AlreadyEnrolled)
        ));
    }

    #[tokio::test]
    async fn storage_failure_on_insert_is_propagated_without_persisting() {
        let mut f = fixture();
        let program_id = f.open_program(false);
        let user = f.verified_user(COURSE);
        f.repository.fail_insert = true;
        let service = ParticipantEnrollmentService::new(
            f.repository.clone(),
            f.repository.clone(),
            f.lookup.clone(),
            FakeAuthorization { allowed: f.manager },
        );

        let result = service
            .enroll(EnrollParticipant {
                actor: user,
                program_id,
                role: Calouro,
                now: at(4, 1),
            })
            .await;

        assert!(matches!(result, Err(ProgramError::Storage(_))));
        assert_eq!(f.stored_count(), 0);
    }

    #[tokio::test]
    async fn get_own_participation_returns_the_actors_enrollment() {
        let f = fixture();
        let program_id = f.open_program(false);
        let user = f.verified_user(COURSE);
        let other = f.verified_user(COURSE);
        let enrolled = f.enroll(user, program_id, Calouro).await.unwrap();

        let own = f
            .service
            .get_own_participation(GetOwnParticipation {
                actor: user,
                program_id,
            })
            .await
            .unwrap();
        assert_eq!(own.id(), enrolled.id());

        let not_enrolled = f
            .service
            .get_own_participation(GetOwnParticipation {
                actor: other,
                program_id,
            })
            .await;
        assert!(matches!(
            not_enrolled,
            Err(ProgramError::ParticipantNotFound)
        ));
    }

    #[tokio::test]
    async fn leave_deactivates_the_participant_and_keeps_history() {
        let f = fixture();
        let program_id = f.open_program(false);
        let user = f.verified_user(COURSE);
        let enrolled = f.enroll(user, program_id, Veterano).await.unwrap();
        let leave = LeaveProgram {
            actor: user,
            program_id,
            now: at(5, 1),
        };

        let left = f.service.leave(leave).await.unwrap();

        assert_eq!(left.id(), enrolled.id());
        assert_eq!(left.status(), MentorshipParticipantStatus::Inactive);
        assert_eq!(left.left_at(), Some(at(5, 1)));
        let stored = f.repository.state.lock().unwrap().participants[0].clone();
        assert_eq!(stored.status(), MentorshipParticipantStatus::Inactive);
        assert_eq!(stored.role(), Veterano);

        assert!(matches!(
            f.service.leave(leave).await,
            Err(ProgramError::InvalidParticipant)
        ));
        let stranger = f
            .service
            .leave(LeaveProgram {
                actor: Uuid::new_v4(),
                ..leave
            })
            .await;
        assert!(matches!(stranger, Err(ProgramError::ParticipantNotFound)));
    }

    #[tokio::test]
    async fn leave_is_allowed_after_the_program_closed() {
        let f = fixture();
        let program_id = f.open_program(false);
        let user = f.verified_user(COURSE);
        f.enroll(user, program_id, Calouro).await.unwrap();
        f.repository
            .state
            .lock()
            .unwrap()
            .programs
            .get_mut(&program_id)
            .unwrap()
            .close()
            .unwrap();

        let left = f
            .service
            .leave(LeaveProgram {
                actor: user,
                program_id,
                now: at(8, 1),
            })
            .await
            .unwrap();

        assert_eq!(left.status(), MentorshipParticipantStatus::Inactive);
    }

    #[tokio::test]
    async fn manager_lists_participants_with_filters() {
        let f = fixture();
        let program_id = f.open_program(false);
        let mentor = f.verified_user(COURSE);
        let mentee = f.verified_user(COURSE);
        let gone = f.verified_user(COURSE);
        f.enroll(mentor, program_id, Veterano).await.unwrap();
        f.enroll(mentee, program_id, Calouro).await.unwrap();
        f.enroll(gone, program_id, Calouro).await.unwrap();
        f.service
            .leave(LeaveProgram {
                actor: gone,
                program_id,
                now: at(5, 1),
            })
            .await
            .unwrap();
        let list = |role, status| ListParticipants {
            actor: f.manager,
            program_id,
            role,
            status,
        };

        let all = f.service.list_participants(list(None, None)).await.unwrap();
        let mentors = f
            .service
            .list_participants(list(Some(Veterano), None))
            .await
            .unwrap();
        let active_mentees = f
            .service
            .list_participants(list(
                Some(Calouro),
                Some(MentorshipParticipantStatus::Active),
            ))
            .await
            .unwrap();
        let inactive = f
            .service
            .list_participants(list(None, Some(MentorshipParticipantStatus::Inactive)))
            .await
            .unwrap();

        assert_eq!(all.len(), 3);
        assert_eq!(mentors.len(), 1);
        assert_eq!(mentors[0].participant.user_id(), mentor);
        assert_eq!(active_mentees.len(), 1);
        assert_eq!(active_mentees[0].participant.user_id(), mentee);
        assert_eq!(inactive.len(), 1);
        assert_eq!(inactive[0].participant.user_id(), gone);
    }

    #[tokio::test]
    async fn listing_requires_management_permission_and_an_existing_program() {
        let f = fixture();
        let program_id = f.open_program(false);
        let user = f.verified_user(COURSE);
        f.enroll(user, program_id, Calouro).await.unwrap();

        let forbidden = f
            .service
            .list_participants(ListParticipants {
                actor: user,
                program_id,
                role: None,
                status: None,
            })
            .await;
        assert!(matches!(forbidden, Err(ProgramError::Forbidden)));

        let missing = f
            .service
            .list_participants(ListParticipants {
                actor: f.manager,
                program_id: Uuid::new_v4(),
                role: None,
                status: None,
            })
            .await;
        assert!(matches!(missing, Err(ProgramError::NotFound)));
    }

    #[tokio::test]
    async fn manager_removes_participant_and_refusals_change_nothing() {
        let f = fixture();
        let program_id = f.open_program(false);
        let other_program = f.open_program(false);
        let user = f.verified_user(COURSE);
        let enrolled = f.enroll(user, program_id, Calouro).await.unwrap();
        let remove = RemoveParticipant {
            actor: f.manager,
            program_id,
            participant_id: enrolled.id(),
            now: at(5, 1),
        };

        let forbidden = f
            .service
            .remove(RemoveParticipant {
                actor: user,
                ..remove
            })
            .await;
        assert!(matches!(forbidden, Err(ProgramError::Forbidden)));
        assert!(f.repository.state.lock().unwrap().participants[0].is_active());

        let wrong_program = f
            .service
            .remove(RemoveParticipant {
                program_id: other_program,
                ..remove
            })
            .await;
        assert!(matches!(
            wrong_program,
            Err(ProgramError::ParticipantNotFound)
        ));
        let unknown_participant = f
            .service
            .remove(RemoveParticipant {
                participant_id: Uuid::new_v4(),
                ..remove
            })
            .await;
        assert!(matches!(
            unknown_participant,
            Err(ProgramError::ParticipantNotFound)
        ));
        let unknown_program = f
            .service
            .remove(RemoveParticipant {
                program_id: Uuid::new_v4(),
                ..remove
            })
            .await;
        assert!(matches!(unknown_program, Err(ProgramError::NotFound)));

        let removed = f.service.remove(remove).await.unwrap();
        assert_eq!(removed.status(), MentorshipParticipantStatus::Inactive);
        assert_eq!(removed.left_at(), Some(at(5, 1)));
        assert!(!f.repository.state.lock().unwrap().participants[0].is_active());

        assert!(matches!(
            f.service.remove(remove).await,
            Err(ProgramError::InvalidParticipant)
        ));
    }

    #[tokio::test]
    async fn open_programs_lists_only_enrollable_programs_of_the_ca_for_verified_students() {
        let f = fixture();
        let user = f.verified_user("Medicina");
        let open = f.open_program(false);
        f.add_program(false, MentorshipProgramStatus::Draft);
        f.add_program(false, MentorshipProgramStatus::Closed);
        f.add_program_in(Uuid::new_v4(), false, MentorshipProgramStatus::Open);
        let query = |actor, now| ListOpenPrograms {
            actor,
            ca_id: f.ca_id,
            now,
        };

        let programs = f
            .service
            .list_open_programs(query(user, at(4, 1)))
            .await
            .unwrap();
        assert_eq!(programs.len(), 1);
        assert_eq!(programs[0].id(), open);

        let outside_window = f
            .service
            .list_open_programs(query(user, at(8, 1)))
            .await
            .unwrap();
        assert!(outside_window.is_empty());

        let unverified = f
            .service
            .list_open_programs(query(Uuid::new_v4(), at(4, 1)))
            .await;
        assert!(matches!(
            unverified,
            Err(ProgramError::NotEligible(
                NotEligibleReason::NotVerifiedStudent
            ))
        ));
    }
}
