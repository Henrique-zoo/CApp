//! Casos de uso do pareamento manual de padrinho e afilhado (§ 9.2).
//!
//! A gestão escolhe um veterano e um calouro inscritos no programa e confirma o
//! vínculo. O serviço só pareia participantes válidos do programa:
//!
//! 1. o programa existe ([`ProgramError::NotFound`]) e o ator pode geri-lo
//!    ([`ProgramError::Forbidden`]), nessa ordem, antes de qualquer outra
//!    informação;
//! 2. a seleção está completa ([`PairingRefusal::IncompleteSelection`]);
//! 3. as duas inscrições pertencem ao programa
//!    ([`ProgramError::ParticipantNotFound`]); uma pessoa sem inscrição não é
//!    pareada, o que cobre o cenário de quem nunca se inscreveu;
//! 4. o par passa pelas regras do vínculo, com um motivo próprio para cada recusa
//!    ([`PairingRefusal`]).
//!
//! O pareamento lê o programa sob bloqueio compartilhado
//! ([`MentorshipMatchRepository::lock_for_pairing`]), o que o serializa contra a
//! reconfiguração e o encerramento sem serializar pareamentos entre si. Como
//! dois pareamentos concorrentes podem passar juntos pelas conferências, o
//! banco tem a palavra final sobre o par vigente único e a capacidade do
//! afilhado; a recusa dele chega como o mesmo [`ProgramError::PairingRefused`].
//!
//! Os diagnósticos existem só para explicar a recusa à gestão. A autoridade
//! sobre o que é um vínculo válido continua sendo
//! [`MentorshipMatch::assign`], chamada depois deles.
//!
//! Encerrar vínculos e o pareamento automático não fazem parte deste caso de uso.

use uuid::Uuid;

use super::super::{
    commands::AssignPairing,
    error::{PairingRefusal, ProgramError},
    ports::{
        MentorshipAuthorization, MentorshipMatchRepository, PairingSummary, PairingTransaction,
    },
    queries::ListPairings,
};
use crate::modules::mentorship::domain::MentorshipParticipantRole;
use crate::modules::mentorship::domain::entities::{
    MentorshipMatch, MentorshipParticipant, MentorshipProgram,
};
use crate::modules::mentorship::domain::rules::ParticipationPolicy;

/// Coordena domínio, autorização e persistência do pareamento manual.
#[derive(Debug, Clone)]
pub struct ManualPairingService<M, A> {
    matches: M,
    authorization: A,
}

impl<M, A> ManualPairingService<M, A>
where
    M: MentorshipMatchRepository,
    A: MentorshipAuthorization,
{
    /// Monta o serviço sobre as portas de persistência e de autorização.
    pub fn new(matches: M, authorization: A) -> Self {
        Self {
            matches,
            authorization,
        }
    }

    /// Forma o vínculo entre o padrinho e o afilhado escolhidos pela gestão.
    ///
    /// O vínculo nasce vigente, sem sugestão de origem, confirmado por
    /// `command.actor` e com início em `command.now`.
    ///
    /// # Erros
    ///
    /// - [`ProgramError::NotFound`] se o programa não existe.
    /// - [`ProgramError::Forbidden`] se o ator não pode geri-lo.
    /// - [`ProgramError::ParticipantNotFound`] se uma das inscrições não
    ///   pertence ao programa.
    /// - [`ProgramError::PairingRefused`] com o motivo da recusa:
    ///   [`IncompleteSelection`](PairingRefusal::IncompleteSelection),
    ///   [`SameParticipant`](PairingRefusal::SameParticipant),
    ///   [`RoleMismatch`](PairingRefusal::RoleMismatch),
    ///   [`ProgramNotAcceptingPairings`](PairingRefusal::ProgramNotAcceptingPairings),
    ///   [`InactiveParticipant`](PairingRefusal::InactiveParticipant),
    ///   [`AlreadyPaired`](PairingRefusal::AlreadyPaired) ou
    ///   [`MentorCapacityReached`](PairingRefusal::MentorCapacityReached),
    ///   inclusive quando a recusa vem do banco por pareamento concorrente.
    ///
    /// Em erro nenhum vínculo é gravado.
    pub async fn assign(&self, command: AssignPairing) -> Result<MentorshipMatch, ProgramError> {
        self.manageable_program(command.actor, command.program_id)
            .await?;
        let (Some(mentor_id), Some(mentee_id)) = (command.mentor_id, command.mentee_id) else {
            return Err(refused(PairingRefusal::IncompleteSelection));
        };

        let (program, mut transaction) = self
            .matches
            .lock_for_pairing(command.program_id)
            .await?
            .ok_or(ProgramError::NotFound)?;
        let mentor = transaction
            .find_participant(mentor_id)
            .await?
            .ok_or(ProgramError::ParticipantNotFound)?;
        let mentee = transaction
            .find_participant(mentee_id)
            .await?
            .ok_or(ProgramError::ParticipantNotFound)?;
        let active_matches = transaction.active_matches_of_mentee(mentee.id()).await?;

        if let Some(refusal) = diagnose(&program, &mentor, &mentee, &active_matches, command.now) {
            return Err(refused(refusal));
        }
        // Os diagnósticos cobrem todas as regras do vínculo; esta chamada é a
        // autoridade final e só falharia por uma regra nova ainda sem motivo.
        let pairing = MentorshipMatch::assign(
            Uuid::new_v4(),
            &program,
            &mentor,
            &mentee,
            command.actor,
            command.now,
            &active_matches,
        )
        .map_err(|_| ProgramError::InvalidState)?;

        transaction.insert(&pairing).await?;
        transaction.commit().await?;
        Ok(pairing)
    }

    /// Lista os vínculos do programa, com o nome e o curso de cada par.
    ///
    /// # Erros
    ///
    /// [`ProgramError::NotFound`] se o programa não existe e
    /// [`ProgramError::Forbidden`] se o ator não pode geri-lo.
    pub async fn list_pairings(
        &self,
        query: ListPairings,
    ) -> Result<Vec<PairingSummary>, ProgramError> {
        self.manageable_program(query.actor, query.program_id)
            .await?;
        self.matches.list(query.program_id, query.status).await
    }

    /// Lê o programa e confere que o ator pode geri-lo.
    async fn manageable_program(
        &self,
        actor: Uuid,
        program_id: Uuid,
    ) -> Result<MentorshipProgram, ProgramError> {
        let program = self
            .matches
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

fn refused(refusal: PairingRefusal) -> ProgramError {
    ProgramError::PairingRefused(refusal)
}

/// Primeira regra do vínculo que o par viola, ou `None` se ele pode ser formado.
///
/// A ordem vai do que a gestão corrige na seleção (par e papéis) ao estado do
/// programa, da inscrição e dos vínculos vigentes.
fn diagnose(
    program: &MentorshipProgram,
    mentor: &MentorshipParticipant,
    mentee: &MentorshipParticipant,
    active_matches: &[MentorshipMatch],
    now: chrono::DateTime<chrono::Utc>,
) -> Option<PairingRefusal> {
    if mentor.id() == mentee.id() || mentor.user_id() == mentee.user_id() {
        return Some(PairingRefusal::SameParticipant);
    }
    if mentor.role() != MentorshipParticipantRole::Veterano
        || mentee.role() != MentorshipParticipantRole::Calouro
    {
        return Some(PairingRefusal::RoleMismatch);
    }
    if !program.accepts_match(now) {
        return Some(PairingRefusal::ProgramNotAcceptingPairings);
    }
    if !mentor.can_enter_new_match() || !mentee.can_enter_new_match() {
        return Some(PairingRefusal::InactiveParticipant);
    }
    if active_matches
        .iter()
        .any(|m| m.is_active() && m.mentor_id() == mentor.id() && m.mentee_id() == mentee.id())
    {
        return Some(PairingRefusal::AlreadyPaired);
    }
    if !ParticipationPolicy::for_program(program).mentee_has_capacity(mentee.id(), active_matches) {
        return Some(PairingRefusal::MentorCapacityReached);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::mentorship::domain::entities::program::ProgramConfig;
    use crate::modules::mentorship::domain::{
        MatchingStrategy, MentorshipMatchStatus, MentorshipParticipantRole,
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
        matches: Vec<MentorshipMatch>,
        locks: usize,
        commits: usize,
    }

    type Shared = Arc<Mutex<State>>;

    /// Repositório em memória. `insert_error` simula a recusa do banco.
    #[derive(Clone, Default)]
    struct FakeRepository {
        state: Shared,
        insert_error: Arc<Mutex<Option<InsertFailure>>>,
    }

    #[derive(Clone, Copy)]
    enum InsertFailure {
        Refusal(PairingRefusal),
        Storage,
    }

    struct FakeTransaction {
        state: Shared,
        program_id: Uuid,
        insert_error: Option<InsertFailure>,
    }

    #[async_trait::async_trait]
    impl MentorshipMatchRepository for FakeRepository {
        type Transaction = FakeTransaction;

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

        async fn lock_for_pairing(
            &self,
            program_id: Uuid,
        ) -> Result<Option<(MentorshipProgram, FakeTransaction)>, ProgramError> {
            let mut state = self.state.lock().unwrap();
            let Some(program) = state.programs.get(&program_id).cloned() else {
                return Ok(None);
            };
            state.locks += 1;
            Ok(Some((
                program,
                FakeTransaction {
                    state: self.state.clone(),
                    program_id,
                    insert_error: *self.insert_error.lock().unwrap(),
                },
            )))
        }

        async fn list(
            &self,
            program_id: Uuid,
            status: Option<MentorshipMatchStatus>,
        ) -> Result<Vec<PairingSummary>, ProgramError> {
            let state = self.state.lock().unwrap();
            let mut pairings: Vec<_> = state
                .matches
                .iter()
                .filter(|m| m.program_id() == program_id)
                .filter(|m| status.is_none_or(|status| m.status() == status))
                .cloned()
                .collect();
            pairings.sort_by_key(|m| (m.starts_at(), m.id()));
            Ok(pairings
                .into_iter()
                .map(|pairing| PairingSummary {
                    pairing,
                    mentor_display_name: "Padrinho".into(),
                    mentor_course_name: "Ciência da Computação".into(),
                    mentee_display_name: "Afilhado".into(),
                    mentee_course_name: "Medicina".into(),
                })
                .collect())
        }
    }

    #[async_trait::async_trait]
    impl PairingTransaction for FakeTransaction {
        async fn find_participant(
            &mut self,
            participant_id: Uuid,
        ) -> Result<Option<MentorshipParticipant>, ProgramError> {
            Ok(self
                .state
                .lock()
                .unwrap()
                .participants
                .iter()
                .find(|p| p.program_id() == self.program_id && p.id() == participant_id)
                .cloned())
        }

        async fn active_matches_of_mentee(
            &mut self,
            mentee_id: Uuid,
        ) -> Result<Vec<MentorshipMatch>, ProgramError> {
            Ok(self
                .state
                .lock()
                .unwrap()
                .matches
                .iter()
                .filter(|m| m.is_active() && m.mentee_id() == mentee_id)
                .cloned()
                .collect())
        }

        async fn insert(&mut self, pairing: &MentorshipMatch) -> Result<(), ProgramError> {
            match self.insert_error {
                Some(InsertFailure::Refusal(refusal)) => return Err(refused(refusal)),
                Some(InsertFailure::Storage) => {
                    return Err(ProgramError::Storage("falha simulada".into()));
                }
                None => {}
            }
            self.state.lock().unwrap().matches.push(pairing.clone());
            Ok(())
        }

        async fn commit(self) -> Result<(), ProgramError> {
            self.state.lock().unwrap().commits += 1;
            Ok(())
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

    type Service = ManualPairingService<FakeRepository, FakeAuthorization>;

    struct Fixture {
        service: Service,
        repository: FakeRepository,
        manager: Uuid,
    }

    fn fixture() -> Fixture {
        let manager = Uuid::new_v4();
        let repository = FakeRepository::default();
        Fixture {
            service: ManualPairingService::new(
                repository.clone(),
                FakeAuthorization { allowed: manager },
            ),
            repository,
            manager,
        }
    }

    impl Fixture {
        /// Programa aberto, vigente de 1/3 a 1/7 de 2026.
        fn open_program(&self, mentors_per_mentee: i32) -> Uuid {
            let mut program = MentorshipProgram::draft(
                Uuid::new_v4(),
                Uuid::new_v4(),
                self.manager,
                ProgramConfig {
                    name: "Apadrinhamento 2026.1".into(),
                    matching_strategy: MatchingStrategy::Manual,
                    mentors_per_mentee,
                    allow_other_courses: false,
                    starts_at: at(3, 1),
                    ends_at: Some(at(7, 1)),
                },
            )
            .unwrap();
            program.open().unwrap();
            let id = program.id();
            self.state().programs.insert(id, program);
            id
        }

        fn state(&self) -> std::sync::MutexGuard<'_, State> {
            self.repository.state.lock().unwrap()
        }

        fn enroll(&self, program_id: Uuid, role: MentorshipParticipantRole) -> Uuid {
            let program = self.state().programs[&program_id].clone();
            let participant = MentorshipParticipant::enroll(
                Uuid::new_v4(),
                &program,
                Uuid::new_v4(),
                Uuid::new_v4(),
                role,
                false,
                at(4, 1),
                &[],
            )
            .unwrap();
            let id = participant.id();
            self.state().participants.push(participant);
            id
        }

        fn deactivate(&self, participant_id: Uuid) {
            let mut state = self.state();
            let participant = state
                .participants
                .iter_mut()
                .find(|p| p.id() == participant_id)
                .unwrap();
            participant.leave(at(5, 1)).unwrap();
        }

        fn command(&self, program_id: Uuid, mentor: Uuid, mentee: Uuid) -> AssignPairing {
            AssignPairing {
                actor: self.manager,
                program_id,
                mentor_id: Some(mentor),
                mentee_id: Some(mentee),
                now: at(4, 10),
            }
        }

        async fn assign(
            &self,
            program_id: Uuid,
            mentor: Uuid,
            mentee: Uuid,
        ) -> Result<MentorshipMatch, ProgramError> {
            self.service
                .assign(self.command(program_id, mentor, mentee))
                .await
        }

        fn stored_matches(&self) -> usize {
            self.state().matches.len()
        }

        fn list_query(&self, program_id: Uuid) -> ListPairings {
            ListPairings {
                actor: self.manager,
                program_id,
                status: None,
            }
        }
    }

    fn assert_refused<T: std::fmt::Debug>(
        result: Result<T, ProgramError>,
        expected: PairingRefusal,
    ) {
        match result {
            Err(ProgramError::PairingRefused(actual)) => assert_eq!(actual, expected),
            other => panic!("esperava recusa {expected:?}, veio {other:?}"),
        }
    }

    #[tokio::test]
    async fn assign_creates_active_manual_pairing_confirmed_by_the_actor() {
        let f = fixture();
        let program_id = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);

        let pairing = f.assign(program_id, mentor, mentee).await.unwrap();

        assert!(pairing.is_active());
        assert_eq!(pairing.program_id(), program_id);
        assert_eq!(pairing.mentor_id(), mentor);
        assert_eq!(pairing.mentee_id(), mentee);
        assert_eq!(pairing.confirmed_by_id(), f.manager);
        assert_eq!(pairing.starts_at(), at(4, 10));
        assert!(pairing.suggestion_id().is_none());
        assert!(pairing.ends_at().is_none());
        assert_eq!(f.stored_matches(), 1);
        assert_eq!(f.state().commits, 1);
        assert_eq!(f.state().matches[0].id(), pairing.id());
    }

    #[tokio::test]
    async fn program_and_permission_are_checked_before_the_selection() {
        let f = fixture();
        let program_id = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);

        let missing = f.assign(Uuid::new_v4(), mentor, mentee).await;
        assert!(matches!(missing, Err(ProgramError::NotFound)));

        let outsider = AssignPairing {
            actor: Uuid::new_v4(),
            mentor_id: None,
            mentee_id: None,
            ..f.command(program_id, mentor, mentee)
        };
        let forbidden = f.service.assign(outsider).await;
        assert!(matches!(forbidden, Err(ProgramError::Forbidden)));

        let outsider = AssignPairing {
            actor: Uuid::new_v4(),
            ..f.command(program_id, mentor, mentee)
        };
        assert!(matches!(
            f.service.assign(outsider).await,
            Err(ProgramError::Forbidden)
        ));
        assert_eq!(f.stored_matches(), 0);
        assert_eq!(f.state().locks, 0);
    }

    #[tokio::test]
    async fn incomplete_selection_is_refused_without_locking_or_storing() {
        let f = fixture();
        let program_id = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);
        let base = f.command(program_id, mentor, mentee);

        for (mentor_id, mentee_id) in [(None, Some(mentee)), (Some(mentor), None), (None, None)] {
            let result = f
                .service
                .assign(AssignPairing {
                    mentor_id,
                    mentee_id,
                    ..base
                })
                .await;
            assert_refused(result, PairingRefusal::IncompleteSelection);
        }
        assert_eq!(f.stored_matches(), 0);
        assert_eq!(f.state().locks, 0);
    }

    #[tokio::test]
    async fn participants_outside_the_program_are_not_found() {
        let f = fixture();
        let program_id = f.open_program(1);
        let other_program = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);
        let foreign_mentee = f.enroll(other_program, Calouro);
        let foreign_mentor = f.enroll(other_program, Veterano);

        for (mentor_id, mentee_id) in [
            (Uuid::new_v4(), mentee),
            (mentor, Uuid::new_v4()),
            (mentor, foreign_mentee),
            (foreign_mentor, mentee),
        ] {
            let result = f.assign(program_id, mentor_id, mentee_id).await;
            assert!(matches!(result, Err(ProgramError::ParticipantNotFound)));
        }
        assert_eq!(f.stored_matches(), 0);
        assert_eq!(f.state().commits, 0);
    }

    #[tokio::test]
    async fn same_participant_is_refused() {
        let f = fixture();
        let program_id = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);

        assert_refused(
            f.assign(program_id, mentor, mentor).await,
            PairingRefusal::SameParticipant,
        );
        assert_eq!(f.stored_matches(), 0);
    }

    #[tokio::test]
    async fn swapped_or_repeated_roles_are_refused() {
        let f = fixture();
        let program_id = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);
        let other_mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);
        let other_mentee = f.enroll(program_id, Calouro);

        for (mentor_id, mentee_id) in [
            (mentee, mentor),
            (mentor, other_mentor),
            (mentee, other_mentee),
        ] {
            assert_refused(
                f.assign(program_id, mentor_id, mentee_id).await,
                PairingRefusal::RoleMismatch,
            );
        }
        assert_eq!(f.stored_matches(), 0);
    }

    #[tokio::test]
    async fn inactive_participants_are_refused() {
        let f = fixture();
        let program_id = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);
        let departed_mentor = f.enroll(program_id, Veterano);
        let departed_mentee = f.enroll(program_id, Calouro);
        f.deactivate(departed_mentor);
        f.deactivate(departed_mentee);

        for (mentor_id, mentee_id) in [(departed_mentor, mentee), (mentor, departed_mentee)] {
            assert_refused(
                f.assign(program_id, mentor_id, mentee_id).await,
                PairingRefusal::InactiveParticipant,
            );
        }
        assert_eq!(f.stored_matches(), 0);
    }

    #[tokio::test]
    async fn program_that_does_not_accept_pairings_is_refused() {
        let f = fixture();
        let program_id = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);

        let before_start = AssignPairing {
            now: at(2, 1),
            ..f.command(program_id, mentor, mentee)
        };
        assert_refused(
            f.service.assign(before_start).await,
            PairingRefusal::ProgramNotAcceptingPairings,
        );

        let after_end = AssignPairing {
            now: at(8, 1),
            ..f.command(program_id, mentor, mentee)
        };
        assert_refused(
            f.service.assign(after_end).await,
            PairingRefusal::ProgramNotAcceptingPairings,
        );

        f.state()
            .programs
            .get_mut(&program_id)
            .unwrap()
            .close()
            .unwrap();
        assert_refused(
            f.assign(program_id, mentor, mentee).await,
            PairingRefusal::ProgramNotAcceptingPairings,
        );
        assert_eq!(f.stored_matches(), 0);
    }

    #[tokio::test]
    async fn repeated_pair_is_refused_even_with_spare_capacity() {
        let f = fixture();
        let program_id = f.open_program(2);
        let mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);
        f.assign(program_id, mentor, mentee).await.unwrap();

        assert_refused(
            f.assign(program_id, mentor, mentee).await,
            PairingRefusal::AlreadyPaired,
        );
        assert_eq!(f.stored_matches(), 1);
    }

    #[tokio::test]
    async fn mentee_capacity_follows_mentors_per_mentee() {
        let f = fixture();
        let program_id = f.open_program(2);
        let mentor_a = f.enroll(program_id, Veterano);
        let mentor_b = f.enroll(program_id, Veterano);
        let mentor_c = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);
        let other_mentee = f.enroll(program_id, Calouro);

        f.assign(program_id, mentor_a, mentee).await.unwrap();
        f.assign(program_id, mentor_b, mentee).await.unwrap();
        assert_refused(
            f.assign(program_id, mentor_c, mentee).await,
            PairingRefusal::MentorCapacityReached,
        );
        // Não há limite de afilhados por padrinho.
        f.assign(program_id, mentor_a, other_mentee).await.unwrap();
        assert_eq!(f.stored_matches(), 3);
    }

    #[tokio::test]
    async fn ended_pairing_no_longer_counts_toward_capacity_or_uniqueness() {
        let f = fixture();
        let program_id = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);
        f.assign(program_id, mentor, mentee).await.unwrap();
        f.state().matches[0].end(at(5, 1)).unwrap();

        let renewed = f.assign(program_id, mentor, mentee).await.unwrap();

        assert!(renewed.is_active());
        assert_eq!(f.stored_matches(), 2);
    }

    #[tokio::test]
    async fn database_refusal_from_a_concurrent_pairing_is_propagated() {
        let f = fixture();
        let program_id = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);

        for refusal in [
            PairingRefusal::AlreadyPaired,
            PairingRefusal::MentorCapacityReached,
            PairingRefusal::InactiveParticipant,
        ] {
            *f.repository.insert_error.lock().unwrap() = Some(InsertFailure::Refusal(refusal));

            assert_refused(f.assign(program_id, mentor, mentee).await, refusal);
        }
        assert_eq!(f.stored_matches(), 0);
        assert_eq!(f.state().commits, 0);
    }

    #[tokio::test]
    async fn storage_failure_is_propagated_without_storing() {
        let f = fixture();
        let program_id = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);
        *f.repository.insert_error.lock().unwrap() = Some(InsertFailure::Storage);

        let result = f.assign(program_id, mentor, mentee).await;

        assert!(matches!(result, Err(ProgramError::Storage(_))));
        assert_eq!(f.stored_matches(), 0);
        assert_eq!(f.state().commits, 0);
    }

    #[tokio::test]
    async fn list_pairings_requires_an_existing_program_and_permission() {
        let f = fixture();
        let program_id = f.open_program(1);
        let mentor = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);
        f.assign(program_id, mentor, mentee).await.unwrap();

        let missing = f.service.list_pairings(f.list_query(Uuid::new_v4())).await;
        assert!(matches!(missing, Err(ProgramError::NotFound)));

        let outsider = ListPairings {
            actor: Uuid::new_v4(),
            ..f.list_query(program_id)
        };
        let forbidden = f.service.list_pairings(outsider).await;
        assert!(matches!(forbidden, Err(ProgramError::Forbidden)));
    }

    #[tokio::test]
    async fn list_pairings_returns_only_the_program_pairings_filtered_by_status() {
        let f = fixture();
        let program_id = f.open_program(2);
        let other_program = f.open_program(1);
        let mentor_a = f.enroll(program_id, Veterano);
        let mentor_b = f.enroll(program_id, Veterano);
        let mentee = f.enroll(program_id, Calouro);
        let other_mentor = f.enroll(other_program, Veterano);
        let other_mentee = f.enroll(other_program, Calouro);

        let first = f.assign(program_id, mentor_a, mentee).await.unwrap();
        f.assign(program_id, mentor_b, mentee).await.unwrap();
        f.assign(other_program, other_mentor, other_mentee)
            .await
            .unwrap();
        f.state()
            .matches
            .iter_mut()
            .find(|m| m.id() == first.id())
            .unwrap()
            .end(at(5, 1))
            .unwrap();

        let all = f
            .service
            .list_pairings(f.list_query(program_id))
            .await
            .unwrap();
        assert_eq!(all.len(), 2);
        assert!(all.iter().all(|s| s.pairing.program_id() == program_id));

        for (status, expected_mentor) in [
            (MentorshipMatchStatus::Active, mentor_b),
            (MentorshipMatchStatus::Ended, mentor_a),
        ] {
            let filtered = f
                .service
                .list_pairings(ListPairings {
                    status: Some(status),
                    ..f.list_query(program_id)
                })
                .await
                .unwrap();
            assert_eq!(filtered.len(), 1);
            assert_eq!(filtered[0].pairing.mentor_id(), expected_mentor);
            assert_eq!(filtered[0].pairing.status(), status);
        }
    }

    #[tokio::test]
    async fn list_pairings_of_an_empty_program_is_empty() {
        let f = fixture();
        let program_id = f.open_program(1);

        let pairings = f
            .service
            .list_pairings(f.list_query(program_id))
            .await
            .unwrap();

        assert!(pairings.is_empty());
    }
}
