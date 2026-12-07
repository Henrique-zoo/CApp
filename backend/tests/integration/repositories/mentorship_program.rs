//! Repositório PostgreSQL do programa de apadrinhamento e autorização pela gestão do CA.
//!
//! Valida o mapeamento contra o esquema real, o bloqueio `FOR UPDATE` que
//! serializa alterações concorrentes, o descarte de transação sem gravar e a
//! autorização pelos cargos da gestão, além do serviço
//! de configuração ligado aos adaptadores PostgreSQL.

use crate::support::TestDatabase;
use backend::infrastructure::database::PgDatabase;
use backend::modules::mentorship::application::commands::{
    CloseProgram, ConfigureProgram, CreateProgram, OpenProgram,
};
use backend::modules::mentorship::application::error::ProgramError;
use backend::modules::mentorship::application::ports::{
    MentorshipAuthorization, MentorshipProgramRepository, ParticipantCourseLookup,
    ProgramTransaction,
};
use backend::modules::mentorship::application::queries::GetProgramConfiguration;
use backend::modules::mentorship::application::services::program_configuration::ProgramConfigurationService;
use backend::modules::mentorship::domain::entities::MentorshipProgram;
use backend::modules::mentorship::domain::entities::program::ProgramConfig;
use backend::modules::mentorship::domain::rules::ParticipationPolicy;
use backend::modules::mentorship::domain::{MatchingStrategy, MentorshipProgramStatus};
use backend::modules::mentorship::infrastructure::{
    AcademicCenterMentorshipAuthorization, VerifiedCourseLookup,
};
use chrono::{DateTime, TimeZone, Utc};
use sqlx::PgPool;
use std::time::Duration;
use uuid::Uuid;

fn at(year: i32, month: u32, day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(year, month, day, 12, 0, 0).unwrap()
}

fn config() -> ProgramConfig {
    ProgramConfig {
        name: "Apadrinhamento 2026.1".into(),
        matching_strategy: MatchingStrategy::Manual,
        mentors_per_mentee: 2,
        allow_other_courses: true,
        starts_at: at(2026, 3, 1),
        ends_at: Some(at(2026, 7, 1)),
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

/// CA criado por `created_by` (ou sem criador, quando `None`).
async fn new_ca(pool: &PgPool, created_by: Option<Uuid>) -> Uuid {
    let institution_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO institution (id, name, microsoft_tenant_id, microsoft_student_group_id) \
         VALUES ($1, 'Instituição de apadrinhamento', $2, $3)",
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
         VALUES ($1, $2, $3, 'CA de teste')",
    )
    .bind(ca_id)
    .bind(institution_id)
    .bind(created_by)
    .execute(pool)
    .await
    .expect("should insert academic center");
    ca_id
}

fn draft(ca_id: Uuid, created_by: Uuid) -> MentorshipProgram {
    MentorshipProgram::draft(Uuid::new_v4(), ca_id, created_by, config()).unwrap()
}

#[tokio::test]
async fn should_insert_and_find_a_program_with_every_field() {
    let db = TestDatabase::new().await;
    let repository = PgDatabase::new(db.pool.clone());
    let creator = new_user(&db.pool).await;
    let ca_id = new_ca(&db.pool, Some(creator)).await;
    let program = draft(ca_id, creator);

    repository.insert(&program).await.unwrap();
    let found = repository.find(program.id()).await.unwrap().unwrap();

    assert_eq!(found.id(), program.id());
    assert_eq!(found.ca_id(), ca_id);
    assert_eq!(found.created_by_id(), creator);
    assert_eq!(found.name(), "Apadrinhamento 2026.1");
    assert_eq!(found.status(), MentorshipProgramStatus::Draft);
    assert_eq!(found.matching_strategy(), MatchingStrategy::Manual);
    assert_eq!(found.mentors_per_mentee(), 2);
    assert!(found.allow_other_courses());
    assert_eq!(found.starts_at(), at(2026, 3, 1));
    assert_eq!(found.ends_at(), Some(at(2026, 7, 1)));

    assert!(repository.find(Uuid::new_v4()).await.unwrap().is_none());
    assert!(repository.lock(Uuid::new_v4()).await.unwrap().is_none());

    db.close().await;
}

#[tokio::test]
async fn should_report_not_found_when_inserting_for_an_unknown_ca() {
    let db = TestDatabase::new().await;
    let repository = PgDatabase::new(db.pool.clone());
    let creator = new_user(&db.pool).await;

    let result = repository.insert(&draft(Uuid::new_v4(), creator)).await;

    assert!(matches!(result, Err(ProgramError::NotFound)));

    db.close().await;
}

#[tokio::test]
async fn should_save_under_lock_and_keep_identity_columns() {
    let db = TestDatabase::new().await;
    let repository = PgDatabase::new(db.pool.clone());
    let creator = new_user(&db.pool).await;
    let ca_id = new_ca(&db.pool, Some(creator)).await;
    let program = draft(ca_id, creator);
    repository.insert(&program).await.unwrap();

    let (mut locked, transaction) = repository.lock(program.id()).await.unwrap().unwrap();
    locked
        .reconfigure(ProgramConfig {
            name: "Novo nome".into(),
            mentors_per_mentee: 1,
            allow_other_courses: false,
            ends_at: None,
            ..config()
        })
        .unwrap();
    locked.open().unwrap();
    transaction.save(&locked).await.unwrap();

    let found = repository.find(program.id()).await.unwrap().unwrap();
    assert_eq!(found.name(), "Novo nome");
    assert_eq!(found.status(), MentorshipProgramStatus::Open);
    assert_eq!(found.mentors_per_mentee(), 1);
    assert!(!found.allow_other_courses());
    assert_eq!(found.ends_at(), None);
    assert_eq!(found.ca_id(), ca_id);
    assert_eq!(found.created_by_id(), creator);

    db.close().await;
}

#[tokio::test]
async fn should_discard_unsaved_transaction_and_release_the_lock() {
    let db = TestDatabase::new().await;
    let repository = PgDatabase::new(db.pool.clone());
    let creator = new_user(&db.pool).await;
    let ca_id = new_ca(&db.pool, Some(creator)).await;
    let program = draft(ca_id, creator);
    repository.insert(&program).await.unwrap();

    let (mut locked, transaction) = repository.lock(program.id()).await.unwrap().unwrap();
    locked.open().unwrap();
    drop(transaction);

    let found = repository.find(program.id()).await.unwrap().unwrap();
    assert_eq!(found.status(), MentorshipProgramStatus::Draft);
    // Se o bloqueio não tivesse sido liberado, esta leitura ficaria pendurada.
    let relocked = tokio::time::timeout(Duration::from_secs(5), repository.lock(program.id()))
        .await
        .expect("lock should be released after discarding the transaction")
        .unwrap();
    assert!(relocked.is_some());
    drop(relocked);

    db.close().await;
}

#[tokio::test]
async fn should_serialize_concurrent_locks_on_the_same_program() {
    let db = TestDatabase::new().await;
    let repository = PgDatabase::new(db.pool.clone());
    let creator = new_user(&db.pool).await;
    let ca_id = new_ca(&db.pool, Some(creator)).await;
    let program = draft(ca_id, creator);
    repository.insert(&program).await.unwrap();

    let (mut first, first_transaction) = repository.lock(program.id()).await.unwrap().unwrap();

    let waiting = tokio::spawn({
        let repository = repository.clone();
        let id = program.id();
        async move {
            let (seen, transaction) = repository.lock(id).await.unwrap().unwrap();
            drop(transaction);
            seen
        }
    });
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(
        !waiting.is_finished(),
        "a segunda leitura sob bloqueio deve esperar a primeira transação"
    );

    first.open().unwrap();
    first_transaction.save(&first).await.unwrap();

    // Sem a trava, a segunda leitura teria visto o rascunho.
    let seen = tokio::time::timeout(Duration::from_secs(5), waiting)
        .await
        .expect("second lock should proceed once the first commits")
        .unwrap();
    assert_eq!(seen.status(), MentorshipProgramStatus::Open);

    db.close().await;
}

#[tokio::test]
async fn should_apply_exactly_one_of_two_concurrent_openings() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let creator = new_user(&db.pool).await;
    let ca_id = new_ca(&db.pool, Some(creator)).await;
    let service = ProgramConfigurationService::new(
        database.clone(),
        AcademicCenterMentorshipAuthorization::new(database.clone()),
    );
    let program = service
        .create(CreateProgram {
            actor: creator,
            ca_id,
            config: config(),
        })
        .await
        .unwrap();

    let command = OpenProgram {
        actor: creator,
        program_id: program.id(),
    };
    let (a, b) = tokio::join!(service.open(command), service.open(command));

    let outcomes = [a, b];
    assert_eq!(outcomes.iter().filter(|r| r.is_ok()).count(), 1);
    assert!(
        outcomes
            .iter()
            .any(|r| matches!(r, Err(ProgramError::InvalidState)))
    );

    db.close().await;
}

#[tokio::test]
async fn should_follow_the_active_management_instead_of_program_or_center_ownership() {
    let db = TestDatabase::new().await;
    let authorization =
        AcademicCenterMentorshipAuthorization::new(PgDatabase::new(db.pool.clone()));
    let ca_owner = new_user(&db.pool).await;
    let program_creator = new_user(&db.pool).await;
    let manager = new_user(&db.pool).await;
    let ca_id = new_ca(&db.pool, Some(ca_owner)).await;
    let program = draft(ca_id, program_creator);

    sqlx::query(
        "WITH management AS (
            INSERT INTO academic_center_management DEFAULT VALUES RETURNING id
         ), mandate AS (
            INSERT INTO academic_center_mandate
                (academic_center_id, management_id, created_by_id, start_date, end_date)
            SELECT $1, id, $2, CURRENT_DATE, CURRENT_DATE + 365 FROM management
            RETURNING management_id
         ), role AS (
            INSERT INTO academic_center_role
                (academic_center_id, name, is_standard, is_mandatory, permissions, created_at, updated_at)
            VALUES ($1, 'Presidência', true, true, ARRAY['mentorship:manage'], now(), now())
            RETURNING id
         )
         INSERT INTO academic_center_role_assignment
             (id, management_id, user_id, academic_center_id, role_id, member_name, role_name, is_active, assigned_at)
         SELECT gen_random_uuid(), mandate.management_id, $3, $1, role.id,
                'Gestora', 'Presidência', true, now()
         FROM mandate, role",
    )
    .bind(ca_id)
    .bind(ca_owner)
    .bind(manager)
    .execute(&db.pool)
    .await
    .unwrap();

    assert!(
        authorization
            .can_create_program(manager, ca_id)
            .await
            .unwrap()
    );
    assert!(
        authorization
            .can_manage_program(manager, &program)
            .await
            .unwrap()
    );
    assert!(
        !authorization
            .can_manage_program(ca_owner, &program)
            .await
            .unwrap()
    );
    assert!(
        !authorization
            .can_manage_program(program_creator, &program)
            .await
            .unwrap()
    );

    sqlx::query(
        "UPDATE academic_center_role_assignment
         SET is_active = false, revoked_at = now()
         WHERE academic_center_id = $1 AND user_id = $2",
    )
    .bind(ca_id)
    .bind(manager)
    .execute(&db.pool)
    .await
    .unwrap();
    assert!(
        !authorization
            .can_manage_program(manager, &program)
            .await
            .unwrap()
    );

    db.close().await;
}

#[tokio::test]
async fn should_run_configuration_lifecycle_through_postgres_adapters() {
    let db = TestDatabase::new().await;
    let database = PgDatabase::new(db.pool.clone());
    let ca_owner = new_user(&db.pool).await;
    let stranger = new_user(&db.pool).await;
    let ca_id = new_ca(&db.pool, Some(ca_owner)).await;
    let service = ProgramConfigurationService::new(
        database.clone(),
        AcademicCenterMentorshipAuthorization::new(database.clone()),
    );

    let forbidden = service
        .create(CreateProgram {
            actor: stranger,
            ca_id,
            config: config(),
        })
        .await;
    assert!(matches!(forbidden, Err(ProgramError::Forbidden)));

    let unknown_ca = service
        .create(CreateProgram {
            actor: ca_owner,
            ca_id: Uuid::new_v4(),
            config: config(),
        })
        .await;
    assert!(matches!(unknown_ca, Err(ProgramError::Forbidden)));

    let program = service
        .create(CreateProgram {
            actor: ca_owner,
            ca_id,
            config: config(),
        })
        .await
        .unwrap();

    let configured = service
        .configure(ConfigureProgram {
            actor: ca_owner,
            program_id: program.id(),
            config: ProgramConfig {
                mentors_per_mentee: 1,
                ..config()
            },
        })
        .await
        .unwrap();
    assert!(configured.effect.mentors_per_mentee_reduced());

    let denied = service
        .get_configuration(GetProgramConfiguration {
            actor: stranger,
            program_id: program.id(),
        })
        .await;
    assert!(matches!(denied, Err(ProgramError::Forbidden)));

    service
        .open(OpenProgram {
            actor: ca_owner,
            program_id: program.id(),
        })
        .await
        .unwrap();
    service
        .close(CloseProgram {
            actor: ca_owner,
            program_id: program.id(),
        })
        .await
        .unwrap();

    let read = service
        .get_configuration(GetProgramConfiguration {
            actor: ca_owner,
            program_id: program.id(),
        })
        .await
        .unwrap();
    assert_eq!(read.status(), MentorshipProgramStatus::Closed);
    assert_eq!(read.mentors_per_mentee(), 1);

    db.close().await;
}

/// CA (e sua instituição) com os cursos representados informados.
async fn ca_with_courses(pool: &PgPool, courses: &[&str]) -> Uuid {
    let ca_id = new_ca(pool, None).await;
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

#[tokio::test]
async fn should_resolve_courses_from_verification_and_center_courses() {
    let db = TestDatabase::new().await;
    let lookup = VerifiedCourseLookup::new(PgDatabase::new(db.pool.clone()));
    let ca_id = ca_with_courses(
        &db.pool,
        &["Engenharia de Software", "Ciência da Computação"],
    )
    .await;
    let other_ca = ca_with_courses(&db.pool, &[]).await;

    let represented = lookup.represented_courses(ca_id).await.unwrap();
    assert_eq!(
        represented,
        vec!["Ciência da Computação", "Engenharia de Software"]
    );
    assert!(
        lookup
            .represented_courses(other_ca)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        lookup
            .represented_courses(Uuid::new_v4())
            .await
            .unwrap()
            .is_empty()
    );

    let veteran = new_user(&db.pool).await;
    verify(&db.pool, veteran, ca_id, Some("  Medicina "), "1 hour").await;
    assert_eq!(
        lookup
            .verified_course(ca_id, veteran)
            .await
            .unwrap()
            .as_deref(),
        Some("Medicina")
    );

    // Verificação é da instituição do CA: outro CA (outra instituição) não a aceita.
    assert!(
        lookup
            .verified_course(other_ca, veteran)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        lookup
            .verified_course(Uuid::new_v4(), veteran)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        lookup
            .verified_course(ca_id, Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );

    db.close().await;
}

#[tokio::test]
async fn should_not_report_a_course_without_valid_student_evidence() {
    let db = TestDatabase::new().await;
    let lookup = VerifiedCourseLookup::new(PgDatabase::new(db.pool.clone()));
    let ca_id = ca_with_courses(&db.pool, &["Ciência da Computação"]).await;

    let limited = new_user(&db.pool).await;
    verify(&db.pool, limited, ca_id, None, "1 hour").await;
    assert!(
        lookup
            .verified_course(ca_id, limited)
            .await
            .unwrap()
            .is_none()
    );

    let expired = new_user(&db.pool).await;
    verify(
        &db.pool,
        expired,
        ca_id,
        Some("Ciência da Computação"),
        "-1 minute",
    )
    .await;
    assert!(
        lookup
            .verified_course(ca_id, expired)
            .await
            .unwrap()
            .is_none()
    );

    let inactive = new_user(&db.pool).await;
    verify(
        &db.pool,
        inactive,
        ca_id,
        Some("Ciência da Computação"),
        "1 hour",
    )
    .await;
    sqlx::query("UPDATE app_user SET status = 'inactive' WHERE id = $1")
        .bind(inactive)
        .execute(&db.pool)
        .await
        .unwrap();
    assert!(
        lookup
            .verified_course(ca_id, inactive)
            .await
            .unwrap()
            .is_none()
    );

    // Grupo estudantil divergente da instituição invalida a evidência.
    let stale = new_user(&db.pool).await;
    verify(
        &db.pool,
        stale,
        ca_id,
        Some("Ciência da Computação"),
        "1 hour",
    )
    .await;
    sqlx::query(
        "UPDATE institutional_verification SET microsoft_tenant_id = $2 WHERE user_id = $1",
    )
    .bind(stale)
    .bind(Uuid::new_v4())
    .execute(&db.pool)
    .await
    .unwrap();
    assert!(
        lookup
            .verified_course(ca_id, stale)
            .await
            .unwrap()
            .is_none()
    );

    db.close().await;
}

#[tokio::test]
async fn should_gate_mentor_enrollment_by_course_and_program_configuration() {
    let db = TestDatabase::new().await;
    let lookup = VerifiedCourseLookup::new(PgDatabase::new(db.pool.clone()));
    let ca_id = ca_with_courses(&db.pool, &["Ciência da Computação"]).await;
    let creator = new_user(&db.pool).await;

    let represented = new_user(&db.pool).await;
    verify(
        &db.pool,
        represented,
        ca_id,
        Some("ciência da computação"),
        "1 hour",
    )
    .await;
    let outsider = new_user(&db.pool).await;
    verify(&db.pool, outsider, ca_id, Some("Medicina"), "1 hour").await;
    let limited = new_user(&db.pool).await;
    verify(&db.pool, limited, ca_id, None, "1 hour").await;

    let restricted = ParticipationPolicy::for_program(
        &MentorshipProgram::draft(
            Uuid::new_v4(),
            ca_id,
            creator,
            ProgramConfig {
                allow_other_courses: false,
                ..config()
            },
        )
        .unwrap(),
    );
    let open = ParticipationPolicy::for_program(&draft(ca_id, creator));
    assert!(open.allows_other_courses());

    assert!(
        lookup
            .can_enroll_mentor(&restricted, ca_id, represented)
            .await
            .unwrap()
    );
    assert!(
        !lookup
            .can_enroll_mentor(&restricted, ca_id, outsider)
            .await
            .unwrap()
    );
    assert!(
        lookup
            .can_enroll_mentor(&open, ca_id, outsider)
            .await
            .unwrap()
    );
    assert!(
        !lookup
            .can_enroll_mentor(&open, ca_id, limited)
            .await
            .unwrap()
    );

    db.close().await;
}
