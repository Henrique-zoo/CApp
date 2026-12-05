//! Inscrição de participantes (§ 9.1) sobre PostgreSQL real.
//!
//! Valida o repositório de participantes, o catálogo de programas abertos e a
//! materialização de `academic_enrollment` pela porta `ParticipantCourseLookup`,
//! além do serviço de inscrição ligado aos adaptadores reais: o bloqueio
//! `FOR SHARE` do programa, a unicidade `(programa, usuário)` inclusive sob
//! concorrência, a saída idempotente por estado e a listagem do gestor.

use crate::support::TestDatabase;
use backend::infrastructure::database::PgDatabase;
use backend::modules::mentorship::application::commands::{
    CloseProgram, ConfigureProgram, CreateProgram, EnrollParticipant, LeaveProgram, OpenProgram,
    RemoveParticipant,
};
use backend::modules::mentorship::application::error::{NotEligibleReason, ProgramError};
use backend::modules::mentorship::application::ports::{
    EnrollmentTransaction, MentorshipParticipantRepository, OpenProgramCatalog,
    ParticipantCourseLookup, ParticipantFilter, ParticipantSummary,
};
use backend::modules::mentorship::application::queries::{
    GetOwnParticipation, ListOpenPrograms, ListParticipants,
};
use backend::modules::mentorship::application::services::{
    ParticipantEnrollmentService, ProgramConfigurationService,
};
use backend::modules::mentorship::domain::entities::program::ProgramConfig;
use backend::modules::mentorship::domain::entities::{MentorshipParticipant, MentorshipProgram};
use backend::modules::mentorship::domain::{
    MatchingStrategy, MentorshipParticipantRole, MentorshipParticipantStatus,
    MentorshipProgramStatus,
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

type Service = ParticipantEnrollmentService<
    PgDatabase,
    PgDatabase,
    VerifiedCourseLookup,
    AcademicCenterMentorshipAuthorization,
>;

fn at(month: u32, day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, month, day, 12, 0, 0).unwrap()
}

fn config(allow_other_courses: bool) -> ProgramConfig {
    ProgramConfig {
        name: "Apadrinhamento 2026.1".into(),
        matching_strategy: MatchingStrategy::Manual,
        mentors_per_mentee: 2,
        allow_other_courses,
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

/// CA criado por `created_by` e os cursos que ele representa.
async fn new_ca(pool: &PgPool, created_by: Uuid, courses: &[&str]) -> Uuid {
    let institution_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO institution (id, name, microsoft_tenant_id, microsoft_student_group_id) \
         VALUES ($1, 'Instituição de inscrição', $2, $3)",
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
         VALUES ($1, $2, $3, 'CA de inscrição')",
    )
    .bind(ca_id)
    .bind(institution_id)
    .bind(created_by)
    .execute(pool)
    .await
    .expect("should insert academic center");

    for course in courses {
        sqlx::query(
            "INSERT INTO academic_center_course (academic_center_id, course_name) VALUES ($1, $2)",
        )
        .bind(ca_id)
        .bind(course)
        .execute(pool)
        .await
        .expect("should insert academic center course");
    }
    ca_id
}

/// Verificação institucional do usuário na instituição do CA.
async fn verify(pool: &PgPool, user: Uuid, ca_id: Uuid, course: Option<&str>, expires_in: &str) {
    sqlx::query(
        "INSERT INTO institutional_verification
             (user_id, microsoft_object_id, institution_id, microsoft_tenant_id,
              microsoft_student_group_id, student_membership_confirmed, course_name,
              checked_at, expires_at)
         SELECT $1, $1, i.id, i.microsoft_tenant_id, i.microsoft_student_group_id,
                $3::text IS NOT NULL, $3, now() - interval '2 hours', now() + $4::interval
         FROM academic_center c JOIN institution i ON i.id = c.institution_id
         WHERE c.id = $2",
    )
    .bind(user)
    .bind(ca_id)
    .bind(course)
    .bind(expires_in)
    .execute(pool)
    .await
    .expect("should insert institutional verification");
}

/// Usuário com verificação estudantil válida no curso informado.
async fn student(pool: &PgPool, ca_id: Uuid, course: &str) -> Uuid {
    let user = new_user(pool).await;
    verify(pool, user, ca_id, Some(course), "1 hour").await;
    user
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
        .fetch_one(pool)
        .await
        .unwrap()
}

fn service(database: &PgDatabase) -> Service {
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

/// Programa criado e aberto pelo gestor do CA, com o alcance multicurso informado.
async fn open_program(
    database: &PgDatabase,
    owner: Uuid,
    ca_id: Uuid,
    config: ProgramConfig,
) -> MentorshipProgram {
    let service = configuration(database);
    let program = service
        .create(CreateProgram {
            actor: owner,
            ca_id,
            config,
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

async fn enroll(
    service: &Service,
    actor: Uuid,
    program_id: Uuid,
    role: MentorshipParticipantRole,
    now: DateTime<Utc>,
) -> Result<MentorshipParticipant, ProgramError> {
    service
        .enroll(EnrollParticipant {
            actor,
            program_id,
            role,
            now,
        })
        .await
}

/// Cenário comum: gestor, CA que representa Ciência da Computação e programa aberto.
struct World {
    owner: Uuid,
    ca_id: Uuid,
    program: MentorshipProgram,
}

impl World {
    async fn new(pool: &PgPool, database: &PgDatabase, allow_other_courses: bool) -> Self {
        let owner = new_user(pool).await;
        let ca_id = new_ca(pool, owner, &[COMPUTING]).await;
        let program = open_program(database, owner, ca_id, config(allow_other_courses)).await;
        Self {
            owner,
            ca_id,
            program,
        }
    }
}

/// Inscrição de domínio com vínculo real, pronta para ser gravada pelo repositório.
async fn build_participant(
    pool: &PgPool,
    database: &PgDatabase,
    world: &World,
    role: MentorshipParticipantRole,
) -> MentorshipParticipant {
    let user = student(pool, world.ca_id, COMPUTING).await;
    let lookup = VerifiedCourseLookup::new(database.clone());
    let enrollment_id = lookup
        .ensure_enrollment(world.ca_id, user)
        .await
        .unwrap()
        .expect("verified student should have an enrollment");
    MentorshipParticipant::enroll(
        Uuid::new_v4(),
        &world.program,
        user,
        enrollment_id,
        role,
        false,
        at(4, 1),
        &[],
    )
    .unwrap()
}

/// Grava a inscrição pelo repositório, na transação de inscrição.
async fn persist(database: &PgDatabase, participant: &MentorshipParticipant) {
    let (_, mut transaction) = database
        .lock_for_enrollment(participant.program_id())
        .await
        .unwrap()
        .unwrap();
    transaction.insert(participant).await.unwrap();
    transaction.commit().await.unwrap();
}

// --- ensure_enrollment ----------------------------------------------------------

#[tokio::test]
async fn should_upsert_the_academic_enrollment_from_the_current_verification() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let lookup = VerifiedCourseLookup::new(database.clone());
    let owner = new_user(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner, &[COMPUTING]).await;
    let user = new_user(&db.pool).await;
    sqlx::query("UPDATE app_user SET institution_entry_semester = '2025.2' WHERE id = $1")
        .bind(user)
        .execute(&db.pool)
        .await
        .unwrap();
    verify(&db.pool, user, ca_id, Some("  Medicina "), "1 hour").await;

    let first = lookup
        .ensure_enrollment(ca_id, user)
        .await
        .unwrap()
        .unwrap();

    let (institution_id, course, semester, source, verified_at): (
        Uuid,
        String,
        Option<String>,
        String,
        DateTime<Utc>,
    ) = sqlx::query_as(
        "SELECT institution_id, course_name, entry_semester, source, last_verified_at
         FROM academic_enrollment WHERE id = $1 AND user_id = $2",
    )
    .bind(first)
    .bind(user)
    .fetch_one(&db.pool)
    .await
    .unwrap();
    let expected_institution: Uuid =
        sqlx::query_scalar("SELECT institution_id FROM academic_center WHERE id = $1")
            .bind(ca_id)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(institution_id, expected_institution);
    assert_eq!(course, "Medicina");
    assert_eq!(semester.as_deref(), Some("2025.2"));
    assert_eq!(source, "institutional_verification");

    // Idempotente: o mesmo vínculo, com a verificação mais recente e o semestre atual.
    sqlx::query("UPDATE app_user SET institution_entry_semester = '2026.1' WHERE id = $1")
        .bind(user)
        .execute(&db.pool)
        .await
        .unwrap();
    let second = lookup
        .ensure_enrollment(ca_id, user)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(second, first);
    assert_eq!(count(&db.pool, "academic_enrollment").await, 1);
    let (semester, refreshed_at): (Option<String>, DateTime<Utc>) = sqlx::query_as(
        "SELECT entry_semester, last_verified_at FROM academic_enrollment WHERE id = $1",
    )
    .bind(first)
    .fetch_one(&db.pool)
    .await
    .unwrap();
    assert_eq!(semester.as_deref(), Some("2026.1"));
    assert!(refreshed_at > verified_at);

    // Outro curso comprovado é outro vínculo; o anterior permanece.
    sqlx::query("UPDATE institutional_verification SET course_name = 'Direito' WHERE user_id = $1")
        .bind(user)
        .execute(&db.pool)
        .await
        .unwrap();
    let third = lookup
        .ensure_enrollment(ca_id, user)
        .await
        .unwrap()
        .unwrap();
    assert_ne!(third, first);
    assert_eq!(count(&db.pool, "academic_enrollment").await, 2);

    db.close().await;
}

#[tokio::test]
async fn should_not_create_an_enrollment_without_valid_student_evidence() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let lookup = VerifiedCourseLookup::new(database.clone());
    let owner = new_user(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner, &[COMPUTING]).await;
    let other_ca = new_ca(&db.pool, owner, &[]).await;

    let unverified = new_user(&db.pool).await;
    let limited = new_user(&db.pool).await;
    verify(&db.pool, limited, ca_id, None, "1 hour").await;
    let expired = new_user(&db.pool).await;
    verify(&db.pool, expired, ca_id, Some(COMPUTING), "-1 minute").await;
    let inactive = student(&db.pool, ca_id, COMPUTING).await;
    sqlx::query("UPDATE app_user SET status = 'inactive' WHERE id = $1")
        .bind(inactive)
        .execute(&db.pool)
        .await
        .unwrap();
    let stale = student(&db.pool, ca_id, COMPUTING).await;
    sqlx::query(
        "UPDATE institutional_verification SET microsoft_student_group_id = $2 WHERE user_id = $1",
    )
    .bind(stale)
    .bind(Uuid::new_v4())
    .execute(&db.pool)
    .await
    .unwrap();
    let elsewhere = student(&db.pool, ca_id, COMPUTING).await;

    for user in [unverified, limited, expired, inactive, stale] {
        assert!(
            lookup
                .ensure_enrollment(ca_id, user)
                .await
                .unwrap()
                .is_none()
        );
    }
    // A verificação vale para a instituição do CA, não para a de outro CA.
    assert!(
        lookup
            .ensure_enrollment(other_ca, elsewhere)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        lookup
            .ensure_enrollment(Uuid::new_v4(), elsewhere)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        lookup
            .ensure_enrollment(ca_id, Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(count(&db.pool, "academic_enrollment").await, 0);

    db.close().await;
}

// --- Bloqueio e transação de inscrição -------------------------------------------

#[tokio::test]
async fn should_share_the_program_lock_between_enrollments_but_block_reconfiguration() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let world = World::new(&db.pool, &database, true).await;
    let program_id = world.program.id();

    assert!(
        database
            .lock_for_enrollment(Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );

    let (seen, first) = database
        .lock_for_enrollment(program_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(seen.id(), program_id);
    assert_eq!(seen.status(), MentorshipProgramStatus::Open);

    // Inscrições não se serializam: o segundo bloqueio compartilhado não espera.
    let (_, second) = tokio::time::timeout(
        Duration::from_secs(5),
        database.lock_for_enrollment(program_id),
    )
    .await
    .expect("shared locks should not block each other")
    .unwrap()
    .unwrap();

    // A reconfiguração (`FOR UPDATE`) espera as duas inscrições terminarem.
    let reconfiguring = tokio::spawn({
        let database = database.clone();
        let owner = world.owner;
        async move {
            configuration(&database)
                .configure(ConfigureProgram {
                    actor: owner,
                    program_id,
                    config: config(false),
                })
                .await
        }
    });
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(
        !reconfiguring.is_finished(),
        "a reconfiguração deve esperar as inscrições em curso"
    );

    drop(first);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(
        !reconfiguring.is_finished(),
        "a reconfiguração deve esperar também a segunda inscrição"
    );
    second.commit().await.unwrap();

    tokio::time::timeout(Duration::from_secs(5), reconfiguring)
        .await
        .expect("reconfiguration should proceed once enrollments finish")
        .unwrap()
        .unwrap();

    db.close().await;
}

#[tokio::test]
async fn should_insert_commit_and_read_an_enrollment() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let world = World::new(&db.pool, &database, true).await;
    let participant = build_participant(&db.pool, &database, &world, Veterano).await;

    let (_, mut transaction) = database
        .lock_for_enrollment(world.program.id())
        .await
        .unwrap()
        .unwrap();
    assert!(
        transaction
            .existing_for_user(participant.user_id())
            .await
            .unwrap()
            .is_none()
    );
    transaction.insert(&participant).await.unwrap();
    // Dentro da transação a inscrição já é visível; fora dela, ainda não.
    assert!(
        transaction
            .existing_for_user(participant.user_id())
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        database
            .find_by_user(world.program.id(), participant.user_id())
            .await
            .unwrap()
            .is_none()
    );
    transaction.commit().await.unwrap();

    let by_id = database
        .find(world.program.id(), participant.id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(by_id.id(), participant.id());
    assert_eq!(by_id.program_id(), world.program.id());
    assert_eq!(by_id.user_id(), participant.user_id());
    assert_eq!(by_id.enrollment_id(), participant.enrollment_id());
    assert_eq!(by_id.role(), Veterano);
    assert_eq!(by_id.status(), MentorshipParticipantStatus::Active);
    assert!(!by_id.include_other_courses_in_quiz());
    assert_eq!(by_id.joined_at(), at(4, 1));
    assert_eq!(by_id.left_at(), None);

    let by_user = database
        .find_by_user(world.program.id(), participant.user_id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(by_user.id(), participant.id());

    // A inscrição pertence a um programa: outro programa, usuário ou id não a encontra.
    let other_program = open_program(&database, world.owner, world.ca_id, config(true)).await;
    assert!(
        database
            .find(other_program.id(), participant.id())
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        database
            .find_by_user(other_program.id(), participant.user_id())
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        database
            .find(world.program.id(), Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        database
            .find_by_user(world.program.id(), Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );

    let program = database
        .find_program(world.program.id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(program.id(), world.program.id());
    assert!(
        database
            .find_program(Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );

    db.close().await;
}

#[tokio::test]
async fn should_discard_an_uncommitted_enrollment_and_release_the_lock() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let world = World::new(&db.pool, &database, true).await;
    let participant = build_participant(&db.pool, &database, &world, Calouro).await;

    let (_, mut transaction) = database
        .lock_for_enrollment(world.program.id())
        .await
        .unwrap()
        .unwrap();
    transaction.insert(&participant).await.unwrap();
    drop(transaction);

    assert_eq!(count(&db.pool, "mentorship_participant").await, 0);
    // Se o bloqueio não tivesse sido liberado, a reconfiguração ficaria pendurada.
    tokio::time::timeout(
        Duration::from_secs(5),
        configuration(&database).configure(ConfigureProgram {
            actor: world.owner,
            program_id: world.program.id(),
            config: config(false),
        }),
    )
    .await
    .expect("lock should be released after discarding the transaction")
    .unwrap();

    db.close().await;
}

#[tokio::test]
async fn should_report_a_duplicate_user_as_already_enrolled_even_after_leaving() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let world = World::new(&db.pool, &database, true).await;
    let participant = build_participant(&db.pool, &database, &world, Veterano).await;
    persist(&database, &participant).await;

    // Mesmo usuário com outro papel e outro identificador.
    let again = MentorshipParticipant::enroll(
        Uuid::new_v4(),
        &world.program,
        participant.user_id(),
        participant.enrollment_id(),
        Calouro,
        false,
        at(4, 2),
        &[],
    )
    .unwrap();
    let (_, mut transaction) = database
        .lock_for_enrollment(world.program.id())
        .await
        .unwrap()
        .unwrap();
    assert!(
        transaction
            .existing_for_user(participant.user_id())
            .await
            .unwrap()
            .is_some()
    );
    assert!(matches!(
        transaction.insert(&again).await,
        Err(ProgramError::AlreadyEnrolled)
    ));
    drop(transaction);

    // Sair não libera a vaga: a inscrição inativa continua bloqueando uma nova.
    let mut left = participant.clone();
    left.leave(at(5, 1)).unwrap();
    database.save_leave(&left).await.unwrap();
    let (_, mut transaction) = database
        .lock_for_enrollment(world.program.id())
        .await
        .unwrap()
        .unwrap();
    let existing = transaction
        .existing_for_user(participant.user_id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(existing.status(), MentorshipParticipantStatus::Inactive);
    assert!(matches!(
        transaction.insert(&again).await,
        Err(ProgramError::AlreadyEnrolled)
    ));
    drop(transaction);
    assert_eq!(count(&db.pool, "mentorship_participant").await, 1);

    db.close().await;
}

#[tokio::test]
async fn should_not_delete_an_enrollment_referenced_by_a_participant() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let world = World::new(&db.pool, &database, true).await;
    let participant = build_participant(&db.pool, &database, &world, Calouro).await;
    persist(&database, &participant).await;

    let result = sqlx::query("DELETE FROM academic_enrollment WHERE id = $1")
        .bind(participant.enrollment_id())
        .execute(&db.pool)
        .await;

    let error = result.expect_err("a FK deveria impedir a remoção do vínculo");
    assert_eq!(
        error.as_database_error().unwrap().code().as_deref(),
        Some("23503")
    );

    db.close().await;
}

// --- Saída -----------------------------------------------------------------------

#[tokio::test]
async fn should_persist_a_leave_once_and_keep_the_identity() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let world = World::new(&db.pool, &database, true).await;
    let participant = build_participant(&db.pool, &database, &world, Veterano).await;
    persist(&database, &participant).await;

    let mut leaving = participant.clone();
    leaving.leave(at(5, 1)).unwrap();
    database.save_leave(&leaving).await.unwrap();

    let stored = database
        .find(world.program.id(), participant.id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.status(), MentorshipParticipantStatus::Inactive);
    assert_eq!(stored.left_at(), Some(at(5, 1)));
    assert_eq!(stored.role(), Veterano);
    assert_eq!(stored.user_id(), participant.user_id());
    assert_eq!(stored.enrollment_id(), participant.enrollment_id());
    assert_eq!(stored.joined_at(), at(4, 1));

    // Saída concorrente: a inscrição gravada já estava inativa e nada muda.
    let mut late = participant.clone();
    late.leave(at(6, 1)).unwrap();
    assert!(matches!(
        database.save_leave(&late).await,
        Err(ProgramError::InvalidParticipant)
    ));
    let unchanged = database
        .find(world.program.id(), participant.id())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(unchanged.left_at(), Some(at(5, 1)));

    // Inscrição que não existe no programa.
    let mut ghost = MentorshipParticipant::enroll(
        Uuid::new_v4(),
        &world.program,
        Uuid::new_v4(),
        Uuid::new_v4(),
        Calouro,
        false,
        at(4, 1),
        &[],
    )
    .unwrap();
    ghost.leave(at(5, 1)).unwrap();
    assert!(matches!(
        database.save_leave(&ghost).await,
        Err(ProgramError::ParticipantNotFound)
    ));

    db.close().await;
}

// --- Listagem do gestor ----------------------------------------------------------

#[tokio::test]
async fn should_list_participants_with_display_name_course_and_filters() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let service = service(&database);
    let world = World::new(&db.pool, &database, true).await;
    let program_id = world.program.id();
    let other_program = open_program(&database, world.owner, world.ca_id, config(true)).await;

    let nicknamed = student(&db.pool, world.ca_id, COMPUTING).await;
    let named = student(&db.pool, world.ca_id, "Medicina").await;
    let blank_nickname = student(&db.pool, world.ca_id, "Direito").await;
    let anonymous = student(&db.pool, world.ca_id, COMPUTING).await;
    for (user, name, nickname) in [
        (nicknamed, Some("Nome Completo"), Some("Apelido")),
        (named, Some("Maria Souza"), None),
        (blank_nickname, Some("João Lima"), Some("   ")),
        (anonymous, None, None),
    ] {
        sqlx::query("UPDATE app_user SET name = $2, nickname = $3 WHERE id = $1")
            .bind(user)
            .bind(name)
            .bind(nickname)
            .execute(&db.pool)
            .await
            .unwrap();
    }

    let first = enroll(&service, nicknamed, program_id, Veterano, at(4, 1))
        .await
        .unwrap();
    let second = enroll(&service, named, program_id, Calouro, at(4, 2))
        .await
        .unwrap();
    let third = enroll(&service, blank_nickname, program_id, Calouro, at(4, 3))
        .await
        .unwrap();
    let fourth = enroll(&service, anonymous, program_id, Veterano, at(4, 4))
        .await
        .unwrap();
    enroll(&service, nicknamed, other_program.id(), Calouro, at(4, 1))
        .await
        .unwrap();
    service
        .leave(LeaveProgram {
            actor: blank_nickname,
            program_id,
            now: at(5, 1),
        })
        .await
        .unwrap();

    let all = database
        .list(program_id, ParticipantFilter::default())
        .await
        .unwrap();
    let rows: Vec<_> = all
        .iter()
        .map(|row| {
            (
                row.participant.id(),
                row.display_name.as_str(),
                row.course_name.as_str(),
            )
        })
        .collect();
    // Ordem de entrada; apelido, depois nome, depois texto vazio.
    assert_eq!(
        rows,
        vec![
            (first.id(), "Apelido", COMPUTING),
            (second.id(), "Maria Souza", "Medicina"),
            (third.id(), "João Lima", "Direito"),
            (fourth.id(), "", COMPUTING),
        ]
    );

    let ids = |summaries: Vec<ParticipantSummary>| {
        summaries
            .into_iter()
            .map(|row| row.participant.id())
            .collect::<Vec<_>>()
    };
    let veterans = database
        .list(
            program_id,
            ParticipantFilter {
                role: Some(Veterano),
                status: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(ids(veterans), vec![first.id(), fourth.id()]);

    let inactive = database
        .list(
            program_id,
            ParticipantFilter {
                role: None,
                status: Some(MentorshipParticipantStatus::Inactive),
            },
        )
        .await
        .unwrap();
    assert_eq!(ids(inactive), vec![third.id()]);

    let active_mentees = database
        .list(
            program_id,
            ParticipantFilter {
                role: Some(Calouro),
                status: Some(MentorshipParticipantStatus::Active),
            },
        )
        .await
        .unwrap();
    assert_eq!(ids(active_mentees), vec![second.id()]);

    assert!(
        database
            .list(Uuid::new_v4(), ParticipantFilter::default())
            .await
            .unwrap()
            .is_empty()
    );

    db.close().await;
}

// --- Programas abertos -----------------------------------------------------------

#[tokio::test]
async fn should_list_only_open_programs_of_the_ca_in_a_stable_order() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let owner = new_user(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner, &[COMPUTING]).await;
    let other_ca = new_ca(&db.pool, owner, &[COMPUTING]).await;
    let configuration = configuration(&database);

    let later = open_program(
        &database,
        owner,
        ca_id,
        ProgramConfig {
            starts_at: at(4, 1),
            ..config(true)
        },
    )
    .await;
    let earlier = open_program(&database, owner, ca_id, config(false)).await;
    let closed = open_program(&database, owner, ca_id, config(true)).await;
    configuration
        .close(CloseProgram {
            actor: owner,
            program_id: closed.id(),
        })
        .await
        .unwrap();
    configuration
        .create(CreateProgram {
            actor: owner,
            ca_id,
            config: config(true),
        })
        .await
        .unwrap();
    open_program(&database, owner, other_ca, config(true)).await;

    let programs = database.open_programs(ca_id).await.unwrap();

    let ids: Vec<_> = programs.iter().map(|program| program.id()).collect();
    assert_eq!(ids, vec![earlier.id(), later.id()]);
    assert!(programs.iter().all(
        |program| program.status() == MentorshipProgramStatus::Open && program.ca_id() == ca_id
    ));
    assert!(
        database
            .open_programs(Uuid::new_v4())
            .await
            .unwrap()
            .is_empty()
    );

    db.close().await;
}

// --- Serviço sobre os adaptadores PostgreSQL --------------------------------------

#[tokio::test]
async fn should_enroll_and_leave_through_postgres_adapters() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let service = service(&database);
    let world = World::new(&db.pool, &database, false).await;
    let program_id = world.program.id();

    let mentee = student(&db.pool, world.ca_id, "Medicina").await;
    let represented = student(&db.pool, world.ca_id, "ciência da computação").await;
    let outsider = student(&db.pool, world.ca_id, "Direito").await;
    let unverified = new_user(&db.pool).await;

    // Calouro de qualquer curso; veterano só dos cursos do CA neste programa.
    let calouro = enroll(&service, mentee, program_id, Calouro, at(4, 1))
        .await
        .unwrap();
    assert_eq!(calouro.status(), MentorshipParticipantStatus::Active);
    assert!(!calouro.include_other_courses_in_quiz());
    let veterano = enroll(&service, represented, program_id, Veterano, at(4, 1))
        .await
        .unwrap();
    assert_eq!(veterano.role(), Veterano);

    assert!(matches!(
        enroll(&service, outsider, program_id, Veterano, at(4, 1)).await,
        Err(ProgramError::NotEligible(
            NotEligibleReason::CourseNotAllowed
        ))
    ));
    assert!(matches!(
        enroll(&service, unverified, program_id, Calouro, at(4, 1)).await,
        Err(ProgramError::NotEligible(
            NotEligibleReason::NotVerifiedStudent
        ))
    ));
    assert!(matches!(
        enroll(&service, mentee, program_id, Calouro, at(4, 1)).await,
        Err(ProgramError::AlreadyEnrolled)
    ));
    assert!(matches!(
        enroll(&service, mentee, Uuid::new_v4(), Calouro, at(4, 1)).await,
        Err(ProgramError::NotFound)
    ));
    // Fora da vigência do programa.
    assert!(matches!(
        enroll(&service, outsider, program_id, Calouro, at(8, 1)).await,
        Err(ProgramError::EnrollmentClosed)
    ));
    assert_eq!(count(&db.pool, "mentorship_participant").await, 2);

    // A mesma matrícula serve a todos os programas do usuário.
    let second_program = open_program(&database, world.owner, world.ca_id, config(true)).await;
    let again = enroll(&service, mentee, second_program.id(), Calouro, at(4, 1))
        .await
        .unwrap();
    assert_eq!(again.enrollment_id(), calouro.enrollment_id());
    let as_outsider = enroll(&service, outsider, second_program.id(), Veterano, at(4, 1))
        .await
        .unwrap();
    assert_eq!(as_outsider.role(), Veterano);

    let own = service
        .get_own_participation(GetOwnParticipation {
            actor: mentee,
            program_id,
        })
        .await
        .unwrap();
    assert_eq!(own.id(), calouro.id());
    assert!(matches!(
        service
            .get_own_participation(GetOwnParticipation {
                actor: unverified,
                program_id,
            })
            .await,
        Err(ProgramError::ParticipantNotFound)
    ));

    let left = service
        .leave(LeaveProgram {
            actor: mentee,
            program_id,
            now: at(5, 1),
        })
        .await
        .unwrap();
    assert_eq!(left.status(), MentorshipParticipantStatus::Inactive);
    assert_eq!(left.left_at(), Some(at(5, 1)));
    assert!(matches!(
        service
            .leave(LeaveProgram {
                actor: mentee,
                program_id,
                now: at(5, 2),
            })
            .await,
        Err(ProgramError::InvalidParticipant)
    ));
    // A saída não devolve a vaga: não há nova inscrição no mesmo programa.
    assert!(matches!(
        enroll(&service, mentee, program_id, Calouro, at(5, 3)).await,
        Err(ProgramError::AlreadyEnrolled)
    ));

    db.close().await;
}

#[tokio::test]
async fn should_manage_participants_only_with_permission() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let service = service(&database);
    let world = World::new(&db.pool, &database, true).await;
    let program_id = world.program.id();
    let stranger = new_user(&db.pool).await;
    let member = student(&db.pool, world.ca_id, COMPUTING).await;
    let participant = enroll(&service, member, program_id, Calouro, at(4, 1))
        .await
        .unwrap();

    let list = |actor| ListParticipants {
        actor,
        program_id,
        role: None,
        status: None,
    };
    assert!(matches!(
        service.list_participants(list(stranger)).await,
        Err(ProgramError::Forbidden)
    ));
    assert!(matches!(
        service
            .list_participants(ListParticipants {
                program_id: Uuid::new_v4(),
                ..list(world.owner)
            })
            .await,
        Err(ProgramError::NotFound)
    ));
    let listed = service.list_participants(list(world.owner)).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].participant.id(), participant.id());

    let remove = |actor, participant_id| RemoveParticipant {
        actor,
        program_id,
        participant_id,
        now: at(5, 1),
    };
    assert!(matches!(
        service.remove(remove(stranger, participant.id())).await,
        Err(ProgramError::Forbidden)
    ));
    assert!(matches!(
        service.remove(remove(world.owner, Uuid::new_v4())).await,
        Err(ProgramError::ParticipantNotFound)
    ));
    let removed = service
        .remove(remove(world.owner, participant.id()))
        .await
        .unwrap();
    assert_eq!(removed.status(), MentorshipParticipantStatus::Inactive);
    assert_eq!(removed.left_at(), Some(at(5, 1)));
    assert!(matches!(
        service.remove(remove(world.owner, participant.id())).await,
        Err(ProgramError::InvalidParticipant)
    ));

    db.close().await;
}

#[tokio::test]
async fn should_list_open_programs_only_for_verified_students() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let service = service(&database);
    let world = World::new(&db.pool, &database, true).await;
    let draft = configuration(&database)
        .create(CreateProgram {
            actor: world.owner,
            ca_id: world.ca_id,
            config: config(true),
        })
        .await
        .unwrap();
    let member = student(&db.pool, world.ca_id, "Medicina").await;
    let stranger = new_user(&db.pool).await;
    let query = |actor, now| ListOpenPrograms {
        actor,
        ca_id: world.ca_id,
        now,
    };

    let programs = service
        .list_open_programs(query(member, at(4, 1)))
        .await
        .unwrap();
    assert_eq!(programs.len(), 1);
    assert_eq!(programs[0].id(), world.program.id());
    assert_ne!(programs[0].id(), draft.id());

    // Fora da vigência nenhum programa aceita inscrição.
    assert!(
        service
            .list_open_programs(query(member, at(8, 1)))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        service.list_open_programs(query(stranger, at(4, 1))).await,
        Err(ProgramError::NotEligible(
            NotEligibleReason::NotVerifiedStudent
        ))
    ));

    db.close().await;
}

#[tokio::test]
async fn should_accept_exactly_one_of_two_concurrent_enrollments_of_the_same_user() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let service = service(&database);
    let world = World::new(&db.pool, &database, true).await;
    let member = student(&db.pool, world.ca_id, COMPUTING).await;
    let program_id = world.program.id();

    let (a, b) = tokio::join!(
        enroll(&service, member, program_id, Calouro, at(4, 1)),
        enroll(&service, member, program_id, Veterano, at(4, 1)),
    );

    let outcomes = [a, b];
    assert_eq!(outcomes.iter().filter(|result| result.is_ok()).count(), 1);
    assert!(
        outcomes
            .iter()
            .any(|result| matches!(result, Err(ProgramError::AlreadyEnrolled)))
    );
    assert_eq!(count(&db.pool, "mentorship_participant").await, 1);

    db.close().await;
}
