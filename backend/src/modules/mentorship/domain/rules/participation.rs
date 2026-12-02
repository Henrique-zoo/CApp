//! Política de participação do programa de apadrinhamento (§ 9.4 e § 9.6).
//!
//! Consolida em um só lugar as regras de configuração que decidem quem pode
//! participar e com quem pode ser pareado: limite de padrinhos por calouro,
//! alcance entre cursos e estratégia ativa. O pareamento manual
//! ([`MentorshipMatch::assign`](crate::modules::mentorship::domain::entities::MentorshipMatch::assign))
//! e o filtro de candidatos das estratégias automáticas usam a mesma política,
//! para que a regra não divirja entre os dois caminhos.
//!
//! Padrinho e afilhado não precisam ser do mesmo curso; por isso a política não
//! compara o curso de um com o do outro. O curso só importa na inscrição do
//! veterano ([`ParticipationPolicy::can_enroll_mentor`]).
//!
//! A política é uma fotografia da configuração no instante da criação: não
//! consulta banco, não conhece HTTP e não retroage sobre vínculos já vigentes.

use crate::modules::mentorship::domain::entities::{
    MentorshipMatch, MentorshipParticipant, MentorshipProgram,
};
use crate::modules::mentorship::domain::{MatchingStrategy, MentorshipParticipantRole};
use uuid::Uuid;

/// Regras de participação derivadas da configuração de um [`MentorshipProgram`].
///
/// Criada por [`ParticipationPolicy::for_program`]; é barata de copiar e não
/// acompanha mudanças posteriores no programa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParticipationPolicy {
    program_id: Uuid,
    strategy: MatchingStrategy,
    max_mentors_per_mentee: i32,
    allow_other_courses: bool,
}

impl ParticipationPolicy {
    /// Deriva a política da configuração atual do programa.
    pub fn for_program(program: &MentorshipProgram) -> Self {
        Self {
            program_id: program.id(),
            strategy: program.matching_strategy(),
            max_mentors_per_mentee: program.mentors_per_mentee(),
            allow_other_courses: program.allow_other_courses(),
        }
    }

    /// Programa de origem da política.
    pub fn program_id(&self) -> Uuid {
        self.program_id
    }

    /// Estratégia de matching ativa.
    pub fn strategy(&self) -> MatchingStrategy {
        self.strategy
    }

    /// Máximo de padrinhos vigentes por calouro (sempre positivo).
    pub fn max_mentors_per_mentee(&self) -> i32 {
        self.max_mentors_per_mentee
    }

    /// Se o programa admite veteranos de cursos não representados pelo CA.
    pub fn allows_other_courses(&self) -> bool {
        self.allow_other_courses
    }

    /// Indica se um veterano pode se inscrever como padrinho.
    ///
    /// - `program_courses`: cursos representados pelo CA do programa.
    /// - `mentor_course`: curso do veterano.
    ///
    /// Aceita veterano de curso representado pelo CA (comparação sem distinguir
    /// maiúsculas/minúsculas e ignorando espaços nas pontas). Para outro curso,
    /// só se `allow_other_courses` estiver ligado. Curso vazio nunca conta como
    /// representado.
    pub fn can_enroll_mentor<S: AsRef<str>>(
        &self,
        program_courses: &[S],
        mentor_course: &str,
    ) -> bool {
        let mentor_course = normalize_course(mentor_course);
        let represented = !mentor_course.is_empty()
            && program_courses
                .iter()
                .any(|course| normalize_course(course.as_ref()) == mentor_course);

        represented || self.allow_other_courses
    }

    /// Indica se o par é estruturalmente elegível, sem olhar vínculos existentes.
    ///
    /// Exige participantes distintos (inscrição e usuário), do programa da
    /// política, ativos, com papéis veterano (padrinho) e calouro (afilhado).
    pub fn is_eligible_pair(
        &self,
        mentor: &MentorshipParticipant,
        mentee: &MentorshipParticipant,
    ) -> bool {
        is_eligible_pair(self.program_id, mentor, mentee)
    }

    /// Indica se o calouro ainda pode receber mais um padrinho.
    ///
    /// Conta apenas vínculos vigentes de `mentee_id` em `active_matches`.
    pub fn mentee_has_capacity(&self, mentee_id: Uuid, active_matches: &[MentorshipMatch]) -> bool {
        let active_for_mentee = active_matches
            .iter()
            .filter(|m| m.is_active() && m.mentee_id() == mentee_id)
            .count();
        active_for_mentee < self.max_mentors_per_mentee.max(0) as usize
    }

    /// Indica se o calouro tem mais vínculos vigentes que o limite atual.
    ///
    /// Acontece quando `mentors_per_mentee` é reduzido com vínculos já ativos.
    /// Esses vínculos continuam vigentes; só deixam de caber novos, pois
    /// [`Self::mentee_has_capacity`] passa a recusar.
    pub fn mentee_exceeds_limit(
        &self,
        mentee_id: Uuid,
        active_matches: &[MentorshipMatch],
    ) -> bool {
        let active_for_mentee = active_matches
            .iter()
            .filter(|m| m.is_active() && m.mentee_id() == mentee_id)
            .count();
        active_for_mentee > self.max_mentors_per_mentee.max(0) as usize
    }

    /// Indica se o par pode formar um vínculo novo.
    ///
    /// Combina [`Self::is_eligible_pair`], ausência do mesmo par vigente e
    /// [`Self::mentee_has_capacity`]. Não há limite de afilhados por veterano.
    pub fn can_match(
        &self,
        mentor: &MentorshipParticipant,
        mentee: &MentorshipParticipant,
        active_matches: &[MentorshipMatch],
    ) -> bool {
        if !self.is_eligible_pair(mentor, mentee) {
            return false;
        }
        if active_matches
            .iter()
            .any(|m| m.is_active() && m.mentor_id() == mentor.id() && m.mentee_id() == mentee.id())
        {
            return false;
        }
        self.mentee_has_capacity(mentee.id(), active_matches)
    }

    /// Filtra, entre `mentors`, os candidatos a padrinho de `mentee`.
    ///
    /// É o filtro usado pelas estratégias automáticas antes de pontuar: mantém
    /// a ordem recebida e só devolve quem passaria em [`Self::can_match`]. Se o
    /// calouro não tem capacidade, o resultado é vazio.
    pub fn filter_candidate_mentors<'a>(
        &self,
        mentee: &MentorshipParticipant,
        mentors: &'a [MentorshipParticipant],
        active_matches: &[MentorshipMatch],
    ) -> Vec<&'a MentorshipParticipant> {
        mentors
            .iter()
            .filter(|mentor| self.can_match(mentor, mentee, active_matches))
            .collect()
    }
}

/// Elegibilidade estrutural do par dentro do programa `program_id`.
///
/// Fonte única da regra, usada pela política e pela validação de sugestões
/// (que conhece o programa pela execução, não pelo programa em si).
pub(crate) fn is_eligible_pair(
    program_id: Uuid,
    mentor: &MentorshipParticipant,
    mentee: &MentorshipParticipant,
) -> bool {
    mentor.program_id() == program_id
        && mentee.program_id() == program_id
        && mentor.id() != mentee.id()
        && mentor.user_id() != mentee.user_id()
        && mentor.role() == MentorshipParticipantRole::Veterano
        && mentee.role() == MentorshipParticipantRole::Calouro
        && mentor.can_enter_new_match()
        && mentee.can_enter_new_match()
}

fn normalize_course(course: &str) -> String {
    course.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::mentorship::domain::entities::participant::EnrollmentDetails;
    use crate::modules::mentorship::domain::entities::program::ProgramConfig;
    use chrono::{DateTime, TimeZone, Utc};

    fn at(day: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 4, day, 12, 0, 0).unwrap()
    }

    fn open_program(mentors_per_mentee: i32, allow_other_courses: bool) -> MentorshipProgram {
        let mut program = MentorshipProgram::draft(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            ProgramConfig {
                name: "Apadrinhamento".into(),
                matching_strategy: MatchingStrategy::Manual,
                mentors_per_mentee,
                allow_other_courses,
                starts_at: Utc.with_ymd_and_hms(2026, 3, 1, 12, 0, 0).unwrap(),
                ends_at: None,
            },
        )
        .unwrap();
        program.open().unwrap();
        program
    }

    fn enroll(
        program: &MentorshipProgram,
        role: MentorshipParticipantRole,
    ) -> MentorshipParticipant {
        MentorshipParticipant::enroll(
            Uuid::new_v4(),
            program,
            Uuid::new_v4(),
            Uuid::new_v4(),
            EnrollmentDetails {
                role,
                include_other_courses_in_quiz: false,
                joined_at: at(1),
            },
            &[],
        )
        .unwrap()
    }

    fn assign(
        program: &MentorshipProgram,
        mentor: &MentorshipParticipant,
        mentee: &MentorshipParticipant,
        existing: &[MentorshipMatch],
    ) -> MentorshipMatch {
        MentorshipMatch::assign(
            Uuid::new_v4(),
            program,
            mentor,
            mentee,
            Uuid::new_v4(),
            at(2),
            existing,
        )
        .unwrap()
    }

    #[test]
    fn exposes_program_configuration() {
        let program = open_program(3, true);
        let policy = ParticipationPolicy::for_program(&program);

        assert_eq!(policy.program_id(), program.id());
        assert_eq!(policy.strategy(), MatchingStrategy::Manual);
        assert_eq!(policy.max_mentors_per_mentee(), 3);
        assert!(policy.allows_other_courses());
    }

    #[test]
    fn can_enroll_mentor_accepts_represented_course_and_gates_others() {
        let courses = ["Ciência da Computação", " Engenharia de Software "];
        let restricted = ParticipationPolicy::for_program(&open_program(1, false));
        let open = ParticipationPolicy::for_program(&open_program(1, true));

        assert!(restricted.can_enroll_mentor(&courses, "ciência da computação"));
        assert!(restricted.can_enroll_mentor(&courses, "Engenharia de Software"));
        assert!(!restricted.can_enroll_mentor(&courses, "Medicina"));
        assert!(!restricted.can_enroll_mentor(&courses, ""));
        assert!(!restricted.can_enroll_mentor::<&str>(&[], "Medicina"));

        assert!(open.can_enroll_mentor(&courses, "Medicina"));
        assert!(open.can_enroll_mentor::<&str>(&[], "Medicina"));
    }

    #[test]
    fn capacity_counts_only_active_matches_of_the_mentee() {
        let program = open_program(2, false);
        let policy = ParticipationPolicy::for_program(&program);
        let mentor_a = enroll(&program, MentorshipParticipantRole::Veterano);
        let mentor_b = enroll(&program, MentorshipParticipantRole::Veterano);
        let mentee = enroll(&program, MentorshipParticipantRole::Calouro);
        let other_mentee = enroll(&program, MentorshipParticipantRole::Calouro);

        let mut first = assign(&program, &mentor_a, &mentee, &[]);
        assert!(policy.mentee_has_capacity(mentee.id(), std::slice::from_ref(&first)));

        let second = assign(&program, &mentor_b, &mentee, std::slice::from_ref(&first));
        let both = [first.clone(), second];
        assert!(!policy.mentee_has_capacity(mentee.id(), &both));
        assert!(policy.mentee_has_capacity(other_mentee.id(), &both));

        first.end(at(3)).unwrap();
        assert!(policy.mentee_has_capacity(mentee.id(), &[first, both[1].clone()]));
    }

    #[test]
    fn reduced_limit_keeps_existing_matches_but_blocks_new_ones() {
        let mut program = open_program(2, false);
        let mentor_a = enroll(&program, MentorshipParticipantRole::Veterano);
        let mentor_b = enroll(&program, MentorshipParticipantRole::Veterano);
        let mentor_c = enroll(&program, MentorshipParticipantRole::Veterano);
        let mentee = enroll(&program, MentorshipParticipantRole::Calouro);
        let first = assign(&program, &mentor_a, &mentee, &[]);
        let second = assign(&program, &mentor_b, &mentee, std::slice::from_ref(&first));
        let existing = [first, second];

        let before = ParticipationPolicy::for_program(&program);
        assert!(!before.mentee_exceeds_limit(mentee.id(), &existing));

        let effect = program
            .reconfigure(ProgramConfig {
                name: "Apadrinhamento".into(),
                matching_strategy: MatchingStrategy::Manual,
                mentors_per_mentee: 1,
                allow_other_courses: false,
                starts_at: Utc.with_ymd_and_hms(2026, 3, 1, 12, 0, 0).unwrap(),
                ends_at: None,
            })
            .unwrap();
        assert!(effect.mentors_per_mentee_reduced());

        let after = ParticipationPolicy::for_program(&program);
        assert!(existing.iter().all(|m| m.is_active()));
        assert!(after.mentee_exceeds_limit(mentee.id(), &existing));
        assert!(!after.mentee_has_capacity(mentee.id(), &existing));
        assert!(!after.can_match(&mentor_c, &mentee, &existing));
    }

    #[test]
    fn filter_candidates_applies_roles_capacity_and_existing_pairs() {
        let program = open_program(1, false);
        let other = open_program(1, false);
        let policy = ParticipationPolicy::for_program(&program);
        let mentor_a = enroll(&program, MentorshipParticipantRole::Veterano);
        let mentor_b = enroll(&program, MentorshipParticipantRole::Veterano);
        let foreign = enroll(&other, MentorshipParticipantRole::Veterano);
        let mut inactive = enroll(&program, MentorshipParticipantRole::Veterano);
        inactive.leave(at(2)).unwrap();
        let not_a_mentor = enroll(&program, MentorshipParticipantRole::Calouro);
        let mentee = enroll(&program, MentorshipParticipantRole::Calouro);

        let pool = vec![
            mentor_a.clone(),
            mentor_b.clone(),
            foreign,
            inactive,
            not_a_mentor,
        ];

        let candidates = policy.filter_candidate_mentors(&mentee, &pool, &[]);
        let ids: Vec<_> = candidates.iter().map(|m| m.id()).collect();
        assert_eq!(ids, vec![mentor_a.id(), mentor_b.id()]);

        // Limite 1 atingido: ninguém mais é candidato, nem o próprio padrinho.
        let existing = assign(&program, &mentor_a, &mentee, &[]);
        assert!(
            policy
                .filter_candidate_mentors(&mentee, &pool, std::slice::from_ref(&existing))
                .is_empty()
        );
        assert!(!policy.can_match(&mentor_a, &mentee, std::slice::from_ref(&existing)));
    }

    #[test]
    fn can_match_rejects_existing_pair_even_with_capacity_left() {
        let program = open_program(2, false);
        let policy = ParticipationPolicy::for_program(&program);
        let mentor_a = enroll(&program, MentorshipParticipantRole::Veterano);
        let mentor_b = enroll(&program, MentorshipParticipantRole::Veterano);
        let mentee = enroll(&program, MentorshipParticipantRole::Calouro);
        let existing = assign(&program, &mentor_a, &mentee, &[]);
        let existing = std::slice::from_ref(&existing);

        assert!(!policy.can_match(&mentor_a, &mentee, existing));
        assert!(policy.can_match(&mentor_b, &mentee, existing));
    }
}
