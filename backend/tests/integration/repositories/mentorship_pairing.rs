//! Pareamento manual de padrinhos e afilhados (§ 9.2) sobre PostgreSQL real.
//!
//! Valida o repositório de vínculos e o serviço de pareamento ligado aos
//! adaptadores reais: o bloqueio `FOR SHARE` do programa, a gravação e a leitura
//! do vínculo, o par vigente único e o limite de padrinhos por afilhado inclusive
//! sob concorrência (a palavra final é do gatilho `validate_mentorship_match`), a
//! tradução de cada recusa do banco em motivo de pareamento (nunca em falha
//! técnica) e a ordem e os campos da listagem do gestor.

use crate::support::TestDatabase;
use backend::infrastructure::database::PgDatabase;
use backend::modules::mentorship::application::commands::{
    AssignPairing, CloseProgram, CreateProgram, EnrollParticipant, LeaveProgram, OpenProgram,
};
use backend::modules::mentorship::application::error::{PairingRefusal, ProgramError};
use backend::modules::mentorship::application::ports::{
    MentorshipMatchRepository, PairingSummary, PairingTransaction,
};
use backend::modules::mentorship::application::queries::ListPairings;
use backend::modules::mentorship::application::services::{
    ManualPairingService, ParticipantEnrollmentService, ProgramConfigurationService,
};
use backend::modules::mentorship::domain::entities::program::ProgramConfig;
use backend::modules::mentorship::domain::entities::{
    MentorshipMatch, MentorshipParticipant, MentorshipProgram,
};
use backend::modules::mentorship::domain::{
    MatchingStrategy, MentorshipMatchStatus, MentorshipParticipantRole, MentorshipProgramStatus,
};
use backend::modules::mentorship::infrastructure::{
    AcademicCenterMentorshipAuthorization, VerifiedCourseLookup,
};
use chrono::{DateTime, TimeZone, Utc};
use sqlx::PgPool;
use std::time::Duration;
use uuid::Uuid;

use MentorshipParticipantRole::{Calouro, Veterano};

const COMPUTING: &str = "Ciência da Computação";

type Pairing = ManualPairingService<PgDatabase, AcademicCenterMentorshipAuthorization>;
/// Colunas de `mentorship_match` lidas diretamente nas conferências de gravação.
type StoredMatch = (
    Uuid,
    Uuid,
    Uuid,
    Uuid,
    Option<Uuid>,
    Uuid,
    String,
    DateTime<Utc>,
    Option<DateTime<Utc>>,
);
type Enrollment = ParticipantEnrollmentService<
    PgDatabase,
    PgDatabase,
    VerifiedCourseLookup,
    AcademicCenterMentorshipAuthorization,
>;

fn at(month: u32, day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, month, day, 12, 0, 0).unwrap()
}

fn config(mentors_per_mentee: i32) -> ProgramConfig {
    ProgramConfig {
        name: "Apadrinhamento 2026.1".into(),
        matching_strategy: MatchingStrategy::Manual,
        mentors_per_mentee,
        allow_other_courses: true,
        starts_at: at(3, 1),
        ends_at: Some(at(7, 1)),
    }
}

async fn new_user(pool: &PgPool) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO app_user (id, firebase_uid) VALUES ($1, $2)")
        .bind(id)
        .bind(id.to_string())
        .execute(pool)
        .await
        .expect("should insert app user");
    id
}

async fn new_ca(pool: &PgPool, created_by: Uuid) -> Uuid {
    let institution_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO institution (id, name, microsoft_tenant_id, microsoft_student_group_id) \
         VALUES ($1, 'Instituição de pareamento', $2, $3)",
    )
    .bind(institution_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .execute(pool)
    .await
    .expect("should insert institution");

    let ca_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO academic_center (id, institution_id, created_by_id, name) \
         VALUES ($1, $2, $3, 'CA de pareamento')",
    )
    .bind(ca_id)
    .bind(institution_id)
    .bind(created_by)
    .execute(pool)
    .await
    .expect("should insert academic center");
    ca_id
}

/// Usuário com verificação estudantil válida no curso, perante a instituição do CA.
async fn student(pool: &PgPool, ca_id: Uuid, course: &str) -> Uuid {
    let user = new_user(pool).await;
    sqlx::query(
        "INSERT INTO institutional_verification
             (user_id, microsoft_object_id, institution_id, microsoft_tenant_id,
              microsoft_student_group_id, student_membership_confirmed, course_name,
              checked_at, expires_at)
         SELECT $1, $1, i.id, i.microsoft_tenant_id, i.microsoft_student_group_id,
                true, $3, now() - interval '2 hours', now() + interval '1 hour'
         FROM academic_center c JOIN institution i ON i.id = c.institution_id
         WHERE c.id = $2",
    )
    .bind(user)
    .bind(ca_id)
    .bind(course)
    .execute(pool)
    .await
    .expect("should insert institutional verification");
    user
}

async fn count_matches(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM mentorship_match")
        .fetch_one(pool)
        .await
        .unwrap()
}

fn pairing_service(database: &PgDatabase) -> Pairing {
    ManualPairingService::new(
        database.clone(),
        AcademicCenterMentorshipAuthorization::new(database.clone()),
    )
}

fn enrollment_service(database: &PgDatabase) -> Enrollment {
    ParticipantEnrollmentService::new(
        database.clone(),
        database.clone(),
        VerifiedCourseLookup::new(database.clone()),
        AcademicCenterMentorshipAuthorization::new(database.clone()),
    )
}

fn configuration(
    database: &PgDatabase,
) -> ProgramConfigurationService<PgDatabase, AcademicCenterMentorshipAuthorization> {
    ProgramConfigurationService::new(
        database.clone(),
        AcademicCenterMentorshipAuthorization::new(database.clone()),
    )
}

/// Cenário comum: gestor, CA e programa aberto com o limite de padrinhos informado.
struct World {
    pool: PgPool,
    database: PgDatabase,
    owner: Uuid,
    ca_id: Uuid,
    program: MentorshipProgram,
}

impl World {
    async fn new(pool: &PgPool, mentors_per_mentee: i32) -> Self {
        let database = PgDatabase::new(pool.clone());
        let owner = new_user(pool).await;
        let ca_id = new_ca(pool, owner).await;
        let program = Self::open_program(&database, owner, ca_id, mentors_per_mentee).await;
        Self {
            pool: pool.clone(),
            database,
            owner,
            ca_id,
            program,
        }
    }

    async fn open_program(
        database: &PgDatabase,
        owner: Uuid,
        ca_id: Uuid,
        mentors_per_mentee: i32,
    ) -> MentorshipProgram {
        let service = configuration(database);
        let program = service
            .create(CreateProgram {
                actor: owner,
                ca_id,
                config: config(mentors_per_mentee),
            })
            .await
            .unwrap();
        service
            .open(OpenProgram {
                actor: owner,
                program_id: program.id(),
            })
            .await
            .unwrap()
    }

    fn program_id(&self) -> Uuid {
        self.program.id()
    }

    /// Inscrição ativa de um estudante novo, feita pelo serviço de inscrição.
    async fn enroll(
        &self,
        program_id: Uuid,
        role: MentorshipParticipantRole,
    ) -> MentorshipParticipant {
        let user = student(&self.pool, self.ca_id, COMPUTING).await;
        self.enroll_user(program_id, user, role).await
    }

    async fn enroll_user(
        &self,
        program_id: Uuid,
        user: Uuid,
        role: MentorshipParticipantRole,
    ) -> MentorshipParticipant {
        enrollment_service(&self.database)
            .enroll(EnrollParticipant {
                actor: user,
                program_id,
                role,
                now: at(4, 1),
            })
            .await
            .unwrap()
    }

    async fn mentor(&self) -> MentorshipParticipant {
        self.enroll(self.program_id(), Veterano).await
    }

    async fn mentee(&self) -> MentorshipParticipant {
        self.enroll(self.program_id(), Calouro).await
    }

    async fn leave(&self, participant: &MentorshipParticipant) {
        enrollment_service(&self.database)
            .leave(LeaveProgram {
                actor: participant.user_id(),
                program_id: participant.program_id(),
                now: at(5, 1),
            })
            .await
            .unwrap();
    }

    fn command(&self, mentor: Uuid, mentee: Uuid) -> AssignPairing {
        AssignPairing {
            actor: self.owner,
            program_id: self.program_id(),
            mentor_id: Some(mentor),
            mentee_id: Some(mentee),
            now: at(4, 10),
        }
    }

    async fn assign(&self, mentor: Uuid, mentee: Uuid) -> Result<MentorshipMatch, ProgramError> {
        pairing_service(&self.database)
            .assign(self.command(mentor, mentee))
            .await
    }

    async fn list(&self, status: Option<MentorshipMatchStatus>) -> Vec<PairingSummary> {
        pairing_service(&self.database)
            .list_pairings(ListPairings {
                actor: self.owner,
                program_id: self.program_id(),
                status,
            })
            .await
            .unwrap()
    }

    /// Encerra o vínculo direto no banco, como o caso de uso futuro o fará.
    async fn end_in_database(&self, pairing: &MentorshipMatch) {
        sqlx::query("UPDATE mentorship_match SET status = 'ended', ends_at = $2 WHERE id = $1")
            .bind(pairing.id())
            .bind(at(5, 1))
            .execute(&self.pool)
            .await
            .unwrap();
    }

    /// Vínculo de domínio válido para os dois participantes, sem passar pelo serviço.
    fn domain_match(
        &self,
        program: &MentorshipProgram,
        mentor: &MentorshipParticipant,
        mentee: &MentorshipParticipant,
    ) -> MentorshipMatch {
        MentorshipMatch::assign(
            Uuid::new_v4(),
            program,
            mentor,
            mentee,
            self.owner,
            at(4, 10),
            &[],
        )
        .unwrap()
    }
}

#[track_caller]
fn assert_refused<T: std::fmt::Debug>(result: Result<T, ProgramError>, expected: PairingRefusal) {
    match result {
        Err(ProgramError::PairingRefused(actual)) => assert_eq!(actual, expected),
        other => panic!("esperava recusa {expected:?}, veio {other:?}"),
    }
}

/// Grava o vínculo numa transação própria, como o serviço faz.
async fn insert_alone(
    database: &PgDatabase,
    program_id: Uuid,
    pairing: &MentorshipMatch,
) -> Result<(), ProgramError> {
    let (_, mut transaction) = database
        .lock_for_pairing(program_id)
        .await
        .unwrap()
        .unwrap();
    transaction.insert(pairing).await?;
    transaction.commit().await
}

// --- Bloqueio e transação de pareamento ------------------------------------------

#[tokio::test]
async fn should_share_the_program_lock_between_pairings_but_block_closing() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 2).await;
    let program_id = world.program_id();

    assert!(
        world
            .database
            .lock_for_pairing(Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        world
            .database
            .find_program(Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );

    let (seen, first) = world
        .database
        .lock_for_pairing(program_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(seen.id(), program_id);
    assert_eq!(seen.status(), MentorshipProgramStatus::Open);

    // Pareamentos não se serializam: o segundo bloqueio compartilhado não espera.
    let (_, second) = tokio::time::timeout(
        Duration::from_secs(5),
        world.database.lock_for_pairing(program_id),
    )
    .await
    .expect("shared locks should not block each other")
    .unwrap()
    .unwrap();

    // O encerramento (`FOR UPDATE`) espera os dois pareamentos terminarem.
    let closing = tokio::spawn({
        let database = world.database.clone();
        let owner = world.owner;
        async move {
            configuration(&database)
                .close(CloseProgram {
                    actor: owner,
                    program_id,
                })
                .await
        }
    });
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(
        !closing.is_finished(),
        "o encerramento deve esperar os pareamentos em curso"
    );

    drop(first);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(
        !closing.is_finished(),
        "o encerramento deve esperar também o segundo pareamento"
    );
    second.commit().await.unwrap();

    tokio::time::timeout(Duration::from_secs(5), closing)
        .await
        .expect("closing should proceed once pairings finish")
        .unwrap()
        .unwrap();

    db.close().await;
}

#[tokio::test]
async fn should_insert_commit_and_read_a_pairing() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 2).await;
    let mentor = world.mentor().await;
    let mentee = world.mentee().await;
    let (program, mut transaction) = world
        .database
        .lock_for_pairing(world.program_id())
        .await
        .unwrap()
        .unwrap();

    // A transação só enxerga participantes do programa bloqueado.
    let other_program = World::open_program(&world.database, world.owner, world.ca_id, 2).await;
    let foreign = world.enroll(other_program.id(), Calouro).await;
    assert!(
        transaction
            .find_participant(foreign.id())
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        transaction
            .find_participant(Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
    let read_mentor = transaction
        .find_participant(mentor.id())
        .await
        .unwrap()
        .unwrap();
    let read_mentee = transaction
        .find_participant(mentee.id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read_mentor.id(), mentor.id());
    assert_eq!(read_mentee.role(), Calouro);
    assert!(
        transaction
            .active_matches_of_mentee(mentee.id())
            .await
            .unwrap()
            .is_empty()
    );

    let pairing = world.domain_match(&program, &read_mentor, &read_mentee);
    transaction.insert(&pairing).await.unwrap();
    // Antes do commit nada é visível a outras conexões.
    assert_eq!(count_matches(&db.pool).await, 0);
    transaction.commit().await.unwrap();

    let (id, program_id, mentor_id, mentee_id, suggestion, confirmed_by, status, starts, ends): StoredMatch = sqlx::query_as(
        "SELECT id, program_id, mentor_id, mentee_id, suggestion_id, confirmed_by_id,
                status::text, starts_at, ends_at
         FROM mentorship_match",
    )
    .fetch_one(&db.pool)
    .await
    .unwrap();
    assert_eq!(id, pairing.id());
    assert_eq!(program_id, world.program_id());
    assert_eq!(mentor_id, mentor.id());
    assert_eq!(mentee_id, mentee.id());
    assert_eq!(suggestion, None);
    assert_eq!(confirmed_by, world.owner);
    assert_eq!(status, "active");
    assert_eq!(starts, at(4, 10));
    assert_eq!(ends, None);

    // A leitura do afilhado devolve o vínculo vigente.
    let (_, mut reader) = world
        .database
        .lock_for_pairing(world.program_id())
        .await
        .unwrap()
        .unwrap();
    let active = reader.active_matches_of_mentee(mentee.id()).await.unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].id(), pairing.id());
    assert_eq!(active[0].mentor_id(), mentor.id());
    assert_eq!(active[0].confirmed_by_id(), world.owner);
    assert_eq!(active[0].starts_at(), at(4, 10));
    assert!(active[0].is_active());
    assert!(
        reader
            .active_matches_of_mentee(mentor.id())
            .await
            .unwrap()
            .is_empty()
    );

    db.close().await;
}

#[tokio::test]
async fn should_discard_an_uncommitted_pairing_and_release_the_lock() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 1).await;
    let mentor = world.mentor().await;
    let mentee = world.mentee().await;
    let (program, mut transaction) = world
        .database
        .lock_for_pairing(world.program_id())
        .await
        .unwrap()
        .unwrap();
    let pairing = world.domain_match(&program, &mentor, &mentee);
    transaction.insert(&pairing).await.unwrap();

    drop(transaction);

    assert_eq!(count_matches(&db.pool).await, 0);
    // O bloqueio foi liberado: o programa pode ser encerrado e a vaga continua livre.
    configuration(&world.database)
        .close(CloseProgram {
            actor: world.owner,
            program_id: world.program_id(),
        })
        .await
        .unwrap();

    db.close().await;
}

// --- Regras que o banco impõe ----------------------------------------------------

#[tokio::test]
async fn should_refuse_a_repeated_active_pair_but_allow_it_after_the_pairing_ended() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 2).await;
    let mentor = world.mentor().await;
    let mentee = world.mentee().await;
    let program = world.program.clone();

    let first = world.domain_match(&program, &mentor, &mentee);
    insert_alone(&world.database, world.program_id(), &first)
        .await
        .unwrap();

    // O serviço já o diagnostica...
    assert_refused(
        world.assign(mentor.id(), mentee.id()).await,
        PairingRefusal::AlreadyPaired,
    );
    // ...e o banco mantém a regra mesmo quando o serviço é contornado.
    let duplicate = world.domain_match(&program, &mentor, &mentee);
    assert_refused(
        insert_alone(&world.database, world.program_id(), &duplicate).await,
        PairingRefusal::AlreadyPaired,
    );
    assert_eq!(count_matches(&db.pool).await, 1);

    // O par encerrado libera a unicidade vigente e o histórico permanece.
    world.end_in_database(&first).await;
    let renewed = world.assign(mentor.id(), mentee.id()).await.unwrap();
    assert!(renewed.is_active());
    assert_ne!(renewed.id(), first.id());
    assert_eq!(count_matches(&db.pool).await, 2);

    db.close().await;
}

#[tokio::test]
async fn should_refuse_the_last_mentor_slot_to_one_of_two_confirmations_in_flight() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 1).await;
    let mentor_a = world.mentor().await;
    let mentor_b = world.mentor().await;
    let mentee = world.mentee().await;

    let (program, mut first) = world
        .database
        .lock_for_pairing(world.program_id())
        .await
        .unwrap()
        .unwrap();
    let (_, mut second) = world
        .database
        .lock_for_pairing(world.program_id())
        .await
        .unwrap()
        .unwrap();
    // Ambas passam pelas conferências do serviço: nenhuma enxerga a outra.
    assert!(
        first
            .active_matches_of_mentee(mentee.id())
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        second
            .active_matches_of_mentee(mentee.id())
            .await
            .unwrap()
            .is_empty()
    );
    let winner = world.domain_match(&program, &mentor_a, &mentee);
    let loser = world.domain_match(&program, &mentor_b, &mentee);

    first.insert(&winner).await.unwrap();
    // O gatilho trava o afilhado: a segunda confirmação espera a primeira.
    let racing = tokio::spawn(async move {
        let result = second.insert(&loser).await;
        (result, second)
    });
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(
        !racing.is_finished(),
        "a segunda confirmação deve esperar a primeira"
    );
    first.commit().await.unwrap();

    let (result, second) = tokio::time::timeout(Duration::from_secs(5), racing)
        .await
        .expect("the second confirmation should proceed once the first commits")
        .unwrap();
    assert_refused(result, PairingRefusal::MentorCapacityReached);
    drop(second);

    let stored: Vec<Uuid> = sqlx::query_scalar("SELECT mentor_id FROM mentorship_match")
        .fetch_all(&db.pool)
        .await
        .unwrap();
    assert_eq!(stored, vec![mentor_a.id()]);

    db.close().await;
}

#[tokio::test]
async fn should_accept_exactly_one_of_two_concurrent_pairings_for_the_last_slot() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 1).await;
    let mentor_a = world.mentor().await;
    let mentor_b = world.mentor().await;
    let mentee = world.mentee().await;

    let (a, b) = tokio::join!(
        world.assign(mentor_a.id(), mentee.id()),
        world.assign(mentor_b.id(), mentee.id()),
    );

    let outcomes = [a, b];
    assert_eq!(outcomes.iter().filter(|result| result.is_ok()).count(), 1);
    assert!(outcomes.iter().any(|result| matches!(
        result,
        Err(ProgramError::PairingRefused(
            PairingRefusal::MentorCapacityReached
        ))
    )));
    assert_eq!(count_matches(&db.pool).await, 1);

    db.close().await;
}

#[tokio::test]
async fn should_accept_exactly_one_of_two_concurrent_confirmations_of_the_same_pair() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 2).await;
    let mentor = world.mentor().await;
    let mentee = world.mentee().await;

    let (a, b) = tokio::join!(
        world.assign(mentor.id(), mentee.id()),
        world.assign(mentor.id(), mentee.id()),
    );

    let outcomes = [a, b];
    assert_eq!(outcomes.iter().filter(|result| result.is_ok()).count(), 1);
    assert!(outcomes.iter().any(|result| matches!(
        result,
        Err(ProgramError::PairingRefused(PairingRefusal::AlreadyPaired))
    )));
    assert_eq!(count_matches(&db.pool).await, 1);

    db.close().await;
}

#[tokio::test]
async fn should_refuse_a_participant_who_left_after_the_checks_with_the_trigger() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 2).await;
    let mentor = world.mentor().await;
    let mentee = world.mentee().await;
    let departing = world.mentor().await;

    let (program, mut transaction) = world
        .database
        .lock_for_pairing(world.program_id())
        .await
        .unwrap()
        .unwrap();
    let stale_mentee = transaction
        .find_participant(mentee.id())
        .await
        .unwrap()
        .unwrap();
    let stale_mentor = transaction
        .find_participant(departing.id())
        .await
        .unwrap()
        .unwrap();
    let pairing = world.domain_match(&program, &stale_mentor, &stale_mentee);

    // A saída não conflita com o bloqueio compartilhado do programa e acontece
    // depois de o serviço ler a inscrição como ativa.
    world.leave(&departing).await;

    assert_refused(
        transaction.insert(&pairing).await,
        PairingRefusal::InactiveParticipant,
    );
    drop(transaction);
    assert_eq!(count_matches(&db.pool).await, 0);

    // Quem permaneceu continua pareável.
    world.assign(mentor.id(), mentee.id()).await.unwrap();

    db.close().await;
}

#[tokio::test]
async fn should_refuse_a_program_closed_after_the_checks_with_the_trigger() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 2).await;
    let mentor = world.mentor().await;
    let mentee = world.mentee().await;
    let program = world.program.clone();
    let pairing = world.domain_match(&program, &mentor, &mentee);

    configuration(&world.database)
        .close(CloseProgram {
            actor: world.owner,
            program_id: world.program_id(),
        })
        .await
        .unwrap();

    assert_refused(
        insert_alone(&world.database, world.program_id(), &pairing).await,
        PairingRefusal::ProgramNotAcceptingPairings,
    );
    assert_eq!(count_matches(&db.pool).await, 0);

    db.close().await;
}

// --- Serviço sobre os adaptadores PostgreSQL --------------------------------------

#[tokio::test]
async fn should_pair_through_postgres_adapters_and_refuse_each_rule() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 2).await;
    let mentor_a = world.mentor().await;
    let mentor_b = world.mentor().await;
    let mentor_c = world.mentor().await;
    let mentee = world.mentee().await;
    let other_mentee = world.mentee().await;
    let departed_mentor = world.mentor().await;
    let departed_mentee = world.mentee().await;
    world.leave(&departed_mentor).await;
    world.leave(&departed_mentee).await;

    let pairing = world.assign(mentor_a.id(), mentee.id()).await.unwrap();
    assert!(pairing.is_active());
    assert_eq!(pairing.program_id(), world.program_id());
    assert_eq!(pairing.confirmed_by_id(), world.owner);
    assert_eq!(pairing.starts_at(), at(4, 10));
    assert!(pairing.suggestion_id().is_none());
    assert!(pairing.ends_at().is_none());
    assert_eq!(count_matches(&db.pool).await, 1);

    // Seleção incompleta, antes de qualquer leitura do banco.
    for (mentor_id, mentee_id) in [
        (None, None),
        (Some(mentor_b.id()), None),
        (None, Some(mentee.id())),
    ] {
        let result = pairing_service(&world.database)
            .assign(AssignPairing {
                mentor_id,
                mentee_id,
                ..world.command(mentor_b.id(), mentee.id())
            })
            .await;
        assert_refused(result, PairingRefusal::IncompleteSelection);
    }
    for (mentor_id, mentee_id, refusal) in [
        (
            mentor_b.id(),
            mentor_b.id(),
            PairingRefusal::SameParticipant,
        ),
        (mentee.id(), other_mentee.id(), PairingRefusal::RoleMismatch),
        (mentor_b.id(), mentor_c.id(), PairingRefusal::RoleMismatch),
        (mentee.id(), mentor_b.id(), PairingRefusal::RoleMismatch),
        (
            departed_mentor.id(),
            other_mentee.id(),
            PairingRefusal::InactiveParticipant,
        ),
        (
            mentor_b.id(),
            departed_mentee.id(),
            PairingRefusal::InactiveParticipant,
        ),
        (mentor_a.id(), mentee.id(), PairingRefusal::AlreadyPaired),
    ] {
        assert_refused(world.assign(mentor_id, mentee_id).await, refusal);
    }

    // Mesmo mentor em outro afilhado: não há limite de afilhados por padrinho.
    world
        .assign(mentor_a.id(), other_mentee.id())
        .await
        .unwrap();
    world.assign(mentor_b.id(), mentee.id()).await.unwrap();
    assert_refused(
        world.assign(mentor_c.id(), mentee.id()).await,
        PairingRefusal::MentorCapacityReached,
    );

    // Inscrição de outro programa ou inexistente não é do programa.
    let other_program = World::open_program(&world.database, world.owner, world.ca_id, 2).await;
    let foreign = world.enroll(other_program.id(), Calouro).await;
    for (mentor_id, mentee_id) in [
        (Uuid::new_v4(), mentee.id()),
        (mentor_c.id(), Uuid::new_v4()),
        (mentor_c.id(), foreign.id()),
    ] {
        let result = world.assign(mentor_id, mentee_id).await;
        assert!(
            matches!(result, Err(ProgramError::ParticipantNotFound)),
            "{result:?}"
        );
    }
    assert_eq!(count_matches(&db.pool).await, 3);

    // Fora da vigência e programa encerrado são recusas de estado do programa.
    let before_start = pairing_service(&world.database)
        .assign(AssignPairing {
            now: at(2, 1),
            ..world.command(mentor_c.id(), other_mentee.id())
        })
        .await;
    assert_refused(before_start, PairingRefusal::ProgramNotAcceptingPairings);
    configuration(&world.database)
        .close(CloseProgram {
            actor: world.owner,
            program_id: world.program_id(),
        })
        .await
        .unwrap();
    assert_refused(
        world.assign(mentor_c.id(), other_mentee.id()).await,
        PairingRefusal::ProgramNotAcceptingPairings,
    );
    assert_eq!(count_matches(&db.pool).await, 3);

    db.close().await;
}

#[tokio::test]
async fn should_manage_pairings_only_with_permission() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 2).await;
    let mentor = world.mentor().await;
    let mentee = world.mentee().await;
    let participant_user = mentee.user_id();
    // Gere outro CA, mas não este.
    let rival = new_user(&db.pool).await;
    new_ca(&db.pool, rival).await;
    let service = pairing_service(&world.database);

    for actor in [participant_user, rival, Uuid::new_v4()] {
        // Sem permissão a recusa vem antes da validação da seleção.
        for (mentor_id, mentee_id) in [(Some(mentor.id()), Some(mentee.id())), (None, None)] {
            let result = service
                .assign(AssignPairing {
                    actor,
                    mentor_id,
                    mentee_id,
                    ..world.command(mentor.id(), mentee.id())
                })
                .await;
            assert!(matches!(result, Err(ProgramError::Forbidden)), "{result:?}");
        }
        let listed = service
            .list_pairings(ListPairings {
                actor,
                program_id: world.program_id(),
                status: None,
            })
            .await;
        assert!(matches!(listed, Err(ProgramError::Forbidden)), "{listed:?}");
    }
    assert_eq!(count_matches(&db.pool).await, 0);

    let unknown = service
        .assign(AssignPairing {
            program_id: Uuid::new_v4(),
            ..world.command(mentor.id(), mentee.id())
        })
        .await;
    assert!(
        matches!(unknown, Err(ProgramError::NotFound)),
        "{unknown:?}"
    );
    let unknown_list = service
        .list_pairings(ListPairings {
            actor: world.owner,
            program_id: Uuid::new_v4(),
            status: None,
        })
        .await;
    assert!(matches!(unknown_list, Err(ProgramError::NotFound)));

    db.close().await;
}

// --- Listagem ---------------------------------------------------------------------

#[tokio::test]
async fn should_list_pairings_with_names_courses_order_and_filters() {
    let db = TestDatabase::new().await;
    let world = World::new(&db.pool, 2).await;
    let other_program = World::open_program(&world.database, world.owner, world.ca_id, 1).await;

    let mentor_users = [
        student(&db.pool, world.ca_id, COMPUTING).await,
        student(&db.pool, world.ca_id, "Direito").await,
        student(&db.pool, world.ca_id, "Engenharia").await,
    ];
    let mentee_users = [
        student(&db.pool, world.ca_id, "Medicina").await,
        student(&db.pool, world.ca_id, "Enfermagem").await,
    ];
    for (user, name, nickname) in [
        (mentor_users[0], Some("Nome Completo"), Some("Apelido")),
        (mentor_users[1], Some("João Lima"), Some("   ")),
        (mentor_users[2], None, None),
        (mentee_users[0], Some("Maria Souza"), None),
        (mentee_users[1], Some("Ana Reis"), Some("Aninha")),
    ] {
        sqlx::query("UPDATE app_user SET name = $2, nickname = $3 WHERE id = $1")
            .bind(user)
            .bind(name)
            .bind(nickname)
            .execute(&db.pool)
            .await
            .unwrap();
    }
    let program_id = world.program_id();
    let mentor_a = world
        .enroll_user(program_id, mentor_users[0], Veterano)
        .await;
    let mentor_b = world
        .enroll_user(program_id, mentor_users[1], Veterano)
        .await;
    let mentor_c = world
        .enroll_user(program_id, mentor_users[2], Veterano)
        .await;
    let mentee_a = world
        .enroll_user(program_id, mentee_users[0], Calouro)
        .await;
    let mentee_b = world
        .enroll_user(program_id, mentee_users[1], Calouro)
        .await;

    // Vínculo de outro programa não aparece na listagem deste.
    let foreign_mentor = world.enroll(other_program.id(), Veterano).await;
    let foreign_mentee = world.enroll(other_program.id(), Calouro).await;
    pairing_service(&world.database)
        .assign(AssignPairing {
            program_id: other_program.id(),
            ..world.command(foreign_mentor.id(), foreign_mentee.id())
        })
        .await
        .unwrap();

    let service = pairing_service(&world.database);
    let first = service
        .assign(AssignPairing {
            now: at(4, 10),
            ..world.command(mentor_a.id(), mentee_a.id())
        })
        .await
        .unwrap();
    let second = service
        .assign(AssignPairing {
            now: at(4, 12),
            ..world.command(mentor_b.id(), mentee_b.id())
        })
        .await
        .unwrap();
    let third = service
        .assign(AssignPairing {
            now: at(4, 11),
            ..world.command(mentor_c.id(), mentee_a.id())
        })
        .await
        .unwrap();
    world.end_in_database(&first).await;

    let all = world.list(None).await;
    let rows: Vec<_> = all
        .iter()
        .map(|row| {
            (
                row.pairing.id(),
                row.mentor_display_name.as_str(),
                row.mentor_course_name.as_str(),
                row.mentee_display_name.as_str(),
                row.mentee_course_name.as_str(),
            )
        })
        .collect();
    // Ordem de início; apelido, depois nome, depois texto vazio.
    assert_eq!(
        rows,
        vec![
            (first.id(), "Apelido", COMPUTING, "Maria Souza", "Medicina"),
            (third.id(), "", "Engenharia", "Maria Souza", "Medicina"),
            (second.id(), "João Lima", "Direito", "Aninha", "Enfermagem"),
        ]
    );
    assert!(all.iter().all(|row| row.pairing.program_id() == program_id));
    assert_eq!(all[0].pairing.confirmed_by_id(), world.owner);
    assert_eq!(all[0].pairing.mentor_id(), mentor_a.id());
    assert_eq!(all[0].pairing.mentee_id(), mentee_a.id());
    assert_eq!(all[0].pairing.status(), MentorshipMatchStatus::Ended);
    assert_eq!(all[0].pairing.ends_at(), Some(at(5, 1)));
    assert_eq!(all[1].pairing.status(), MentorshipMatchStatus::Active);
    assert_eq!(all[1].pairing.ends_at(), None);

    let ids = |summaries: Vec<PairingSummary>| {
        summaries
            .into_iter()
            .map(|row| row.pairing.id())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ids(world.list(Some(MentorshipMatchStatus::Active)).await),
        vec![third.id(), second.id()]
    );
    assert_eq!(
        ids(world.list(Some(MentorshipMatchStatus::Ended)).await),
        vec![first.id()]
    );

    let empty = world.database.list(Uuid::new_v4(), None).await.unwrap();
    assert!(empty.is_empty());

    db.close().await;
}
