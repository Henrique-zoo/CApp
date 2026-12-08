//! Percursos de persistência que atravessam PRs com modelos originalmente divergentes.

use std::sync::Arc;

use backend::infrastructure::database::{MIGRATOR, PgDatabase, run_migrations};
use backend::modules::{
    elections::application::services::setup::{self, Configuration, SetupActor, SetupError, Slate},
    events::{
        application::{EventApplicationError, EventRepository},
        domain::{
            Event, EventRegistrationPolicy, EventReview, entities::event::ACADEMIC_CENTER_VENUE,
        },
        infrastructure::PostgresEventRepository,
    },
    mentorship::application::ports::OpenProgramCatalog,
    news::{
        application::{
            commands::{CreateNewsArticleCommand, NewNewsStatus},
            services::NewsApplicationService,
        },
        infrastructure::{PgNewsRepository, StaticRoleNewsAuthorization},
    },
};
use chrono::{Duration, SubsecRound, Utc};
use sqlx::migrate::{Migrate, MigrateError, Migration, MigrationType};
use uuid::Uuid;

use crate::support::TestDatabase;

#[tokio::test]
async fn upgrades_main_with_existing_accounts_and_preserves_the_migration_history() {
    // Versões da main no commit 6f301da, antes da entrega funcional.
    const MAIN_VERSIONS: [i64; 12] = [
        20261019205625,
        20261019211713,
        20261019213000,
        20261028000001,
        20261111210000,
        20261112160000,
        20261114120000,
        20261114123000,
        20261118230500,
        20261119143000,
        20261123130000,
        20261123150000,
    ];
    let original = Migration::new(
        20261111210000,
        "provision internal users".into(),
        MigrationType::Simple,
        include_str!("../../../src/infrastructure/database/provision_internal_users_main.sql")
            .into(),
        false,
    );
    let db = TestDatabase::unmigrated().await;
    let mut conn = db.pool.acquire().await.unwrap();
    conn.ensure_migrations_table().await.unwrap();
    for version in MAIN_VERSIONS {
        let migration = if version == original.version {
            &original
        } else {
            MIGRATOR
                .iter()
                .find(|migration| migration.version == version)
                .unwrap()
        };
        conn.apply(migration).await.unwrap();
    }
    let account = Uuid::new_v4();
    sqlx::query("INSERT INTO app_user (id, firebase_uid) VALUES ($1, 'legacy-account')")
        .bind(account)
        .execute(&mut *conn)
        .await
        .unwrap();
    drop(conn);

    // Duas instâncias podem iniciar simultaneamente com o mesmo banco.
    tokio::try_join!(run_migrations(&db.pool), run_migrations(&db.pool)).unwrap();
    let user = sqlx::query_as::<_, (String, Option<Uuid>)>(
        "SELECT firebase_uid, favorite_academic_center_id FROM app_user WHERE id = $1",
    )
    .bind(account)
    .fetch_one(&db.pool)
    .await
    .unwrap();
    assert_eq!(user, ("legacy-account".into(), None));
    let checksum: String = sqlx::query_scalar(
        "SELECT encode(checksum, 'hex') FROM _sqlx_migrations WHERE version = $1",
    )
    .bind(original.version)
    .fetch_one(&db.pool)
    .await
    .unwrap();
    assert_eq!(
        checksum,
        "f8911ae00f84fec9bd5491541a0a2d89c87bf4ec3e51cbaf1f939c96fadd9743956c2a98e3f4fc17fff57a6934cff4ba"
    );

    sqlx::query("UPDATE _sqlx_migrations SET checksum = $2 WHERE version = $1")
        .bind(original.version)
        .bind(&[0_u8; 48][..])
        .execute(&db.pool)
        .await
        .unwrap();
    assert!(matches!(
        run_migrations(&db.pool).await,
        Err(MigrateError::VersionMismatch(20261111210000))
    ));
    db.close().await;
}

#[tokio::test]
async fn upgrades_integration_with_existing_favorite_and_mandate() {
    // 729adc8 e 49af16f têm as mesmas 31 migrations, anteriores à versão abaixo.
    const FAVORITE_COMPATIBILITY: i64 = 20261207000000;
    let db = TestDatabase::unmigrated().await;
    let mut conn = db.pool.acquire().await.unwrap();
    conn.ensure_migrations_table().await.unwrap();
    for migration in MIGRATOR
        .iter()
        .filter(|migration| migration.version < FAVORITE_COMPATIBILITY)
    {
        conn.apply(migration).await.unwrap();
    }
    sqlx::raw_sql(include_str!("../../cucumber/fixtures/api_bdd.sql"))
        .execute(&mut *conn)
        .await
        .unwrap();
    sqlx::query(
        "WITH management AS (
             INSERT INTO academic_center_management (name) VALUES ('Gestão anterior') RETURNING id
         )
         INSERT INTO academic_center_mandate
             (academic_center_id, management_id, created_by_id, start_date, end_date, status)
         SELECT favorite_academic_center_id, management.id, app_user.id,
                DATE '2023-01-01', DATE '2024-01-01', 'concluded'
         FROM management, app_user WHERE firebase_uid = 'capp-bdd-veterano'",
    )
    .execute(&mut *conn)
    .await
    .unwrap();
    let snapshot = |pool: sqlx::PgPool| async move {
        let favorites: Vec<(Uuid, Uuid)> = sqlx::query_as(
            "SELECT id, favorite_academic_center_id FROM app_user
             WHERE favorite_academic_center_id IS NOT NULL ORDER BY id",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        let mandates: Vec<Uuid> =
            sqlx::query_scalar("SELECT id FROM academic_center_mandate ORDER BY id")
                .fetch_all(&pool)
                .await
                .unwrap();
        (favorites, mandates)
    };
    drop(conn);
    let before = snapshot(db.pool.clone()).await;
    assert!(!before.0.is_empty() && !before.1.is_empty());
    run_migrations(&db.pool).await.unwrap();
    run_migrations(&db.pool).await.unwrap();
    assert_eq!(snapshot(db.pool.clone()).await, before);
    let applied: i64 =
        sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE version = $1 AND success")
            .bind(FAVORITE_COMPATIBILITY)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(applied, 1);
    db.close().await;
}

#[tokio::test]
async fn event_registration_consumes_and_releases_the_only_place() {
    let db = TestDatabase::unmigrated().await;
    run_migrations(&db.pool).await.unwrap();
    sqlx::raw_sql(include_str!("../../cucumber/fixtures/api_bdd.sql"))
        .execute(&db.pool)
        .await
        .unwrap();
    let ca = Uuid::parse_str("018f0000-0000-7000-8000-000000000001").unwrap();
    let first = Uuid::parse_str("018f0000-0000-7000-8000-000000000011").unwrap();
    let second = Uuid::parse_str("018f0000-0000-7000-8000-000000000013").unwrap();
    let start = Utc::now() + Duration::hours(1);
    let event = Event::create_published(
        ca,
        first,
        "Atividade do CA",
        "Descrição da atividade",
        "Auditório",
        start,
        start + Duration::hours(1),
        Some(1),
        EventRegistrationPolicy::unrestricted(),
    )
    .unwrap();
    let repo = PostgresEventRepository::new(db.pool.clone());
    let event = repo.create(&event).await.unwrap();

    let registration = repo
        .register_participant_atomically(event.id(), first, Some(ca))
        .await
        .unwrap();
    assert!(registration.is_active());
    assert!(matches!(
        repo.register_participant_atomically(event.id(), second, Some(ca))
            .await,
        Err(EventApplicationError::EventFull { .. })
    ));
    let cancelled = repo
        .cancel_registration_atomically(event.id(), first, Some(ca))
        .await
        .unwrap();
    assert!(!cancelled.is_active());
    assert!(
        repo.register_participant_atomically(event.id(), second, Some(ca))
            .await
            .unwrap()
            .is_active()
    );
    assert_eq!(
        repo.list_registrations_by_event(event.id())
            .await
            .unwrap()
            .len(),
        2
    );
    db.close().await;
}

#[tokio::test]
async fn edited_news_leaves_the_feed_until_approved_again() {
    let db = TestDatabase::new().await;
    sqlx::raw_sql(include_str!("../../cucumber/fixtures/api_bdd.sql"))
        .execute(&db.pool)
        .await
        .unwrap();
    let ca = Uuid::parse_str("018f0000-0000-7000-8000-000000000001").unwrap();
    let actor = Uuid::parse_str("018f0000-0000-7000-8000-000000000011").unwrap();
    let mut authorization = StaticRoleNewsAuthorization::new();
    authorization.grant_manage(actor, ca);
    let service = NewsApplicationService::new(
        Arc::new(PgNewsRepository::new(db.pool.clone())),
        Arc::new(authorization),
    );
    let article = service
        .create(CreateNewsArticleCommand {
            author_id: actor,
            institution_id: Uuid::new_v4(),
            ca_id: ca,
            title: "Primeira versão".into(),
            body: "Conteúdo".into(),
            destination: NewNewsStatus::Published,
        })
        .await
        .unwrap();
    assert_eq!(
        service.list_published_news_by_ca(ca).await.unwrap().len(),
        1
    );

    service
        .edit(
            article.id,
            actor,
            "Nova versão".into(),
            "Conteúdo revisado".into(),
        )
        .await
        .unwrap();
    assert!(
        service
            .list_published_news_by_ca(ca)
            .await
            .unwrap()
            .is_empty()
    );

    let pending = service.pending_for_review(ca, actor).await.unwrap();
    assert_eq!(pending.len(), 1);
    assert!(
        service
            .review(article.id, actor, article.revision, true)
            .await
            .is_err()
    );

    service
        .review(article.id, actor, pending[0].revision, true)
        .await
        .unwrap();
    let reviewed_revision: i32 =
        sqlx::query_scalar("SELECT reviewed_revision FROM news_review WHERE news_id = $1")
            .bind(article.id)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(reviewed_revision, pending[0].revision);
    assert_eq!(
        service.list_published_news_by_ca(ca).await.unwrap()[0].title,
        "Nova versão"
    );
    db.close().await;
}

#[tokio::test]
async fn academic_center_venue_review_persists_the_decision_and_publishes_once() {
    let db = TestDatabase::new().await;
    sqlx::raw_sql(include_str!("../../cucumber/fixtures/api_bdd.sql"))
        .execute(&db.pool)
        .await
        .unwrap();

    let ca = Uuid::parse_str("018f0000-0000-7000-8000-000000000001").unwrap();
    let actor = Uuid::parse_str("018f0000-0000-7000-8000-000000000011").unwrap();
    let start = Utc::now() + Duration::hours(1);
    let mut event = Event::create_draft(
        ca,
        actor,
        "Assembleia",
        "Reunião da comunidade acadêmica",
        ACADEMIC_CENTER_VENUE,
        start,
        start + Duration::hours(1),
        None,
        EventRegistrationPolicy::unrestricted(),
    )
    .unwrap();
    event.publish_directly().unwrap();
    let repo = PostgresEventRepository::new(db.pool.clone());
    repo.create(&event).await.unwrap();
    assert!(repo.find_published_by_ca(ca).await.unwrap().is_empty());

    let review =
        EventReview::approve(event.id(), actor, event.revision(), None, Utc::now()).unwrap();
    event.apply_review(&review).unwrap();
    assert!(
        repo.record_review(&event, &review)
            .await
            .unwrap()
            .is_published()
    );
    assert!(matches!(
        repo.record_review(&event, &review).await,
        Err(EventApplicationError::ReviewConflict)
    ));
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM event_review WHERE event_id = $1")
        .bind(event.id())
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(count, 1);

    db.close().await;
}

#[tokio::test]
async fn election_setup_is_visible_and_writable_only_within_the_designation() {
    let db = TestDatabase::new().await;
    sqlx::raw_sql(include_str!("../../cucumber/fixtures/api_bdd.sql"))
        .execute(&db.pool)
        .await
        .unwrap();
    let center = Uuid::from_u128(0x018f0000_0000_7000_8000_000000000001);
    let institution = Uuid::from_u128(0x018f0000_0000_7000_8000_000000000000);
    let manager = SetupActor {
        account: Uuid::from_u128(0x018f0000_0000_7000_8000_000000000011),
        institution,
    };
    let commission = SetupActor {
        account: Uuid::from_u128(0x018f0000_0000_7000_8000_000000000012),
        institution,
    };
    let slate = SetupActor {
        account: Uuid::from_u128(0x018f0000_0000_7000_8000_000000000013),
        institution,
    };

    sqlx::query(
        "INSERT INTO institutional_verification (
            user_id, microsoft_object_id, institution_id, microsoft_tenant_id,
            microsoft_student_group_id, student_membership_confirmed, checked_at,
            expires_at, profile_name, course_name
         )
         SELECT u.id, gen_random_uuid(), i.id, i.microsoft_tenant_id,
                i.microsoft_student_group_id, true, now(), now() + interval '1 day',
                u.name, 'Engenharia de Redes'
         FROM app_user u CROSS JOIN institution i WHERE i.id = $1",
    )
    .bind(institution)
    .execute(&db.pool)
    .await
    .unwrap();

    let repo = PgDatabase::new(db.pool.clone());
    let id = Uuid::new_v4();
    setup::designate(&repo, manager, center, id, commission.account)
        .await
        .unwrap();

    let pending = setup::list_pending(&repo, manager, center, true)
        .await
        .unwrap();
    assert_eq!(pending[0].id, id);
    assert!(!pending[0].can_configure);
    assert!(
        setup::list_pending(&repo, commission, center, false)
            .await
            .unwrap()[0]
            .can_configure
    );
    assert!(
        setup::list_pending(&repo, slate, center, false)
            .await
            .unwrap()
            .is_empty()
    );

    let now = Utc::now().trunc_subsecs(0);
    let config = || Configuration {
        starts_at: now + Duration::hours(1),
        ends_at: now + Duration::hours(2),
        slates: vec![Slate {
            name: "Aurora".into(),
            account: slate.account,
        }],
    };
    assert!(matches!(
        setup::configure(&repo, manager, id, config(), now).await,
        Err(SetupError::Forbidden)
    ));

    let (first, second) = tokio::join!(
        setup::configure(&repo, commission, id, config(), now),
        setup::configure(&repo, commission, id, config(), now),
    );
    assert!(matches!(
        (&first, &second),
        (Ok(()), Err(SetupError::Conflict)) | (Err(SetupError::Conflict), Ok(()))
    ));
    assert!(
        setup::list_pending(&repo, commission, center, false)
            .await
            .unwrap()
            .is_empty()
    );

    let authorities: Vec<(String, Uuid)> = sqlx::query_as(
        "SELECT role, account_id FROM election_authority WHERE election_id = $1 ORDER BY role",
    )
    .bind(id)
    .fetch_all(&db.pool)
    .await
    .unwrap();
    assert_eq!(
        authorities,
        vec![
            ("commission".into(), commission.account),
            ("slate".into(), slate.account)
        ]
    );
    db.close().await;
}

#[tokio::test]
async fn mentorship_history_includes_only_past_programs_for_the_requested_center() {
    let db = TestDatabase::new().await;
    sqlx::raw_sql(include_str!("../../cucumber/fixtures/api_bdd.sql"))
        .execute(&db.pool)
        .await
        .unwrap();
    let center = Uuid::from_u128(0x018f0000_0000_7000_8000_000000000001);
    let other_center = Uuid::from_u128(0x018f0000_0000_7000_8000_000000000002);
    let institution = Uuid::from_u128(0x018f0000_0000_7000_8000_000000000000);
    let creator = Uuid::from_u128(0x018f0000_0000_7000_8000_000000000011);
    let now = Utc::now().trunc_subsecs(0);

    sqlx::query(
        "INSERT INTO mentorship_program
             (id, ca_id, created_by_id, name, status, matching_strategy,
              mentors_per_mentee, allow_other_courses, starts_at, ends_at)
         SELECT gen_random_uuid(), ca_id, $3, name, status::mentorship_program_status,
                'manual', 1, false, $4::timestamptz - interval '3 days', ends_at
         FROM (VALUES
             ($1::uuid, 'Programa encerrado', 'closed', NULL),
             ($1, 'Inscrições terminadas', 'open', $4::timestamptz - interval '1 day'),
             ($1, 'Inscrições abertas', 'open', $4::timestamptz + interval '1 day'),
             ($1, 'Rascunho', 'draft', $4::timestamptz - interval '1 day'),
             ($2::uuid, 'Outro CA', 'closed', NULL)
         ) AS programs(ca_id, name, status, ends_at)",
    )
    .bind(center)
    .bind(other_center)
    .bind(creator)
    .bind(now)
    .execute(&db.pool)
    .await
    .unwrap();

    let repo = PgDatabase::new(db.pool.clone());
    let history = repo.past_programs(center, institution, now).await.unwrap();
    assert_eq!(
        history
            .iter()
            .map(|program| program.name())
            .collect::<Vec<_>>(),
        ["Inscrições terminadas", "Programa encerrado"],
    );
    assert!(
        repo.past_programs(center, Uuid::new_v4(), now)
            .await
            .unwrap()
            .is_empty()
    );
    db.close().await;
}
