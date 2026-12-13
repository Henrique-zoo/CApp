//! Percursos de persistência que atravessam PRs com modelos originalmente divergentes.

use std::sync::Arc;

use backend::infrastructure::database::{MIGRATOR, PgDatabase, run_migrations};
use backend::modules::{
    elections::{
        application::{
            board::BoardError,
            services::{
                catalog, cycle, preparation,
                setup::{self, Configuration, SetupActor, SetupError},
                slates::{self, SlateError, SlateMember, SlateRegistration},
            },
        },
        crypto_wire::{ServerSigner, tally},
        domain::{
            cryptography::elgamal,
            entities::authority::AuthorityRole,
            identifiers::{AcademicCenterId, AccountId, AuthorityId, ElectionId, SlateId},
        },
        infrastructure::start_election_clock,
    },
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
        slate_registration_ends_at: now + Duration::minutes(30),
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

    sqlx::query(
        "INSERT INTO academic_center_course (academic_center_id, course_name)
         VALUES ($1, 'Engenharia de Redes')",
    )
    .bind(center)
    .execute(&db.pool)
    .await
    .unwrap();
    let role: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_center_role
            (academic_center_id, name, is_standard, is_mandatory, permissions, created_at, updated_at)
         VALUES ($1, 'Presidente', true, true, '{}', now(), now()) RETURNING id",
    )
    .bind(center)
    .fetch_one(&db.pool)
    .await
    .unwrap();

    let election = ElectionId::try_from_uuid(id).unwrap();
    let options = slates::options(&repo, slate, election).await.unwrap();
    assert!(options.can_register);
    assert_eq!(options.roles[0].id, role);
    assert!(options.slates.is_empty());
    assert!(
        !slates::options(&repo, commission, election)
            .await
            .unwrap()
            .can_register
    );

    let draft = |member: Uuid, role_id| SlateRegistration {
        name: "Aurora".into(),
        members: vec![SlateMember {
            role_id,
            account_id: member,
        }],
    };
    assert!(matches!(
        slates::register(&repo, commission, election, draft(commission.account, role)).await,
        Err(SlateError::Ineligible),
    ));
    assert!(matches!(
        slates::register(&repo, slate, election, draft(slate.account, Uuid::new_v4())).await,
        Err(SlateError::Invalid(_)),
    ));
    let (first, second) = tokio::join!(
        slates::register(&repo, slate, election, draft(slate.account, role)),
        slates::register(&repo, slate, election, draft(slate.account, role)),
    );
    assert!(matches!(
        (&first, &second),
        (Ok(_), Err(SlateError::Conflict)) | (Err(SlateError::Conflict), Ok(_))
    ));

    let signer =
        ServerSigner::from_pkcs8_pem(include_str!("../../fixtures/jwt/test-only-rsa-private.pem"))
            .unwrap();
    let commission_id = AccountId::try_from_uuid(commission.account).unwrap();
    assert!(matches!(
        preparation::publish_manifest(&repo, &signer, election, commission_id).await,
        Err(BoardError::SlateRegistrationOpen)
    ));

    sqlx::query(
        "UPDATE election SET slate_registration_ends_at = now() - interval '1 second'
         WHERE election_id = $1",
    )
    .bind(id)
    .execute(&db.pool)
    .await
    .unwrap();
    assert!(matches!(
        slates::register(&repo, manager, election, draft(manager.account, role)).await,
        Err(SlateError::RegistrationClosed),
    ));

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

#[tokio::test]
async fn election_clock_reopens_ties_and_null_results_and_installs_the_winning_slate_once() {
    let db = TestDatabase::new().await;
    sqlx::raw_sql(include_str!("../../cucumber/fixtures/api_bdd.sql"))
        .execute(&db.pool)
        .await
        .unwrap();

    let ids = |suffix: u128| Uuid::from_u128(0x018f0000_0000_7000_8000_000000000000 + suffix);
    let (institution, center, first, commission, second) =
        (ids(0), ids(1), ids(0x11), ids(0x12), ids(0x13));
    sqlx::query(
        "INSERT INTO academic_center_course (academic_center_id, course_name)
         VALUES ($1, 'Engenharia de Redes')",
    )
    .bind(center)
    .execute(&db.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO institutional_verification (
            user_id, microsoft_object_id, institution_id, microsoft_tenant_id,
            microsoft_student_group_id, student_membership_confirmed, checked_at,
            expires_at, profile_name, course_name
         )
         SELECT u.id, gen_random_uuid(), i.id, i.microsoft_tenant_id,
                i.microsoft_student_group_id, true, now(), now() + interval '1 day',
                u.name, CASE WHEN u.id = $2 THEN 'Outro curso' ELSE 'Engenharia de Redes' END
         FROM app_user u CROSS JOIN institution i WHERE i.id = $1",
    )
    .bind(institution)
    .bind(commission)
    .execute(&db.pool)
    .await
    .unwrap();
    let role: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_center_role
         (academic_center_id, name, is_standard, is_mandatory, permissions, created_at, updated_at)
         VALUES ($1, 'Presidente', true, true, '{management:manage_members}', now(), now()) RETURNING id",
    )
    .bind(center)
    .fetch_one(&db.pool)
    .await
    .unwrap();

    let repo = PgDatabase::new(db.pool.clone());
    cycle::set_duration(&repo, center, institution, 18)
        .await
        .unwrap();
    assert_eq!(
        cycle::duration(&repo, center, institution).await.unwrap(),
        Some(18)
    );

    let mut elections = Vec::new();
    for (expected, past) in [
        ("elected", true),
        ("tie", true),
        ("no_valid_votes", true),
        ("voting", false),
    ] {
        let id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO election (election_id, academic_center_id, modality, starts_at, ends_at,
                    registrations_opened_at, takeover_date, mandate_duration_months)
             VALUES ($1, $2, 'identified', date_trunc('second', now()) - interval '2 hours',
                     date_trunc('second', now()) + CASE WHEN $3 THEN interval '-1 hour' ELSE interval '1 hour' END,
                     date_trunc('second', now()) - interval '1 day',
                     (now() AT TIME ZONE 'America/Sao_Paulo')::date + CASE WHEN $3 THEN 0 ELSE 1 END,
                     (SELECT mandate_duration_months FROM academic_center WHERE id = $2))",
        ).bind(id).bind(center).bind(past).execute(&db.pool).await.unwrap();
        sqlx::query(
            "INSERT INTO election_authority (election_id, authority_id, account_id, role)
             VALUES ($1, $1, $2, 'commission')",
        )
        .bind(id)
        .bind(commission)
        .execute(&db.pool)
        .await
        .unwrap();
        let slate_a = Uuid::new_v4();
        let slate_b = Uuid::new_v4();
        for (slate, account, name, position) in [
            (slate_a, first, "Aurora", 1),
            (slate_b, second, "Horizonte", 2),
        ] {
            sqlx::query(
                "INSERT INTO election_authority
                    (election_id, authority_id, account_id, role, slate_id, slate_name, position)
                 VALUES ($1, $2, $3, 'slate', $2, $4, $5)",
            )
            .bind(id)
            .bind(slate)
            .bind(account)
            .bind(name)
            .bind(position)
            .execute(&db.pool)
            .await
            .unwrap();
            sqlx::query(
                "INSERT INTO election_slate_member (election_id, slate_id, role_id, account_id)
                         VALUES ($1, $2, $3, $4)",
            )
            .bind(id)
            .bind(slate)
            .bind(role)
            .bind(account)
            .execute(&db.pool)
            .await
            .unwrap();
        }
        if past {
            sqlx::query("UPDATE election SET status = 'published' WHERE election_id = $1")
                .bind(id)
                .execute(&db.pool)
                .await
                .unwrap();
            for (account, choice) in [
                (first, (expected != "no_valid_votes").then_some(slate_a)),
                (second, (expected == "tie").then_some(slate_b)),
            ] {
                sqlx::query(
                    "INSERT INTO election_identified_vote (election_id, account_id, slate_id)
                             VALUES ($1, $2, $3)",
                )
                .bind(id)
                .bind(account)
                .bind(choice)
                .execute(&db.pool)
                .await
                .unwrap();
            }
        }
        elections.push((id, expected, slate_a));
    }

    let clock = start_election_clock(repo.clone(), None);
    let concurrent_clock = start_election_clock(repo.clone(), None);
    tokio::time::timeout(std::time::Duration::from_secs(8), async {
        loop {
            let outcomes: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM election_outcome WHERE decision <> 'elected' OR mandate_id IS NOT NULL",
            ).fetch_one(&db.pool).await.unwrap();
            if outcomes == 3 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
    }).await.expect("o relógio deve publicar os desfechos e empossar a chapa");

    let elector = SetupActor {
        account: first,
        institution,
    };
    let catalog = catalog::list_elections(
        &repo,
        AcademicCenterId::try_from_uuid(center).unwrap(),
        institution,
        "conta-sem-designacao",
        false,
    )
    .await
    .unwrap();
    for (id, _, _) in &elections {
        assert!(catalog.iter().any(|summary| summary.id.into_uuid() == *id));
    }
    for (id, expected, winning_slate) in elections {
        let details =
            serde_json::to_value(cycle::details(&repo, id, elector, 0).await.unwrap()).unwrap();
        if expected == "voting" {
            assert_eq!(details["opened"], true);
            assert!(details["rows"].as_array().unwrap().is_empty());
            assert!(matches!(
                cycle::vote(
                    &repo,
                    id,
                    SetupActor {
                        account: commission,
                        institution
                    },
                    None
                )
                .await,
                Err(BoardError::NotEligible)
            ));
            assert!(matches!(
                cycle::vote(&repo, id, elector, Some(Uuid::new_v4())).await,
                Err(BoardError::InvalidEvidence(_))
            ));
            cycle::vote(&repo, id, elector, Some(winning_slate))
                .await
                .unwrap();
            assert!(matches!(
                cycle::vote(&repo, id, elector, None).await,
                Err(BoardError::AlreadyParticipated)
            ));
            continue;
        }
        assert_eq!(details["outcome"]["decision"], expected);
        assert_eq!(details["rows"].as_array().unwrap().len(), 2);
        if expected == "elected" {
            assert_eq!(details["outcome"]["slateId"], winning_slate.to_string());
            assert!(details["nextElectionId"].is_null());
            let mandate: Uuid = details["outcome"]["mandateId"]
                .as_str()
                .unwrap()
                .parse()
                .unwrap();
            let installed: bool = sqlx::query_scalar(
                "SELECT EXISTS (
                 SELECT 1 FROM academic_center_mandate m
                 JOIN academic_center_management g ON g.id = m.management_id
                 JOIN academic_center_role_assignment a ON a.management_id = g.id
                 WHERE m.id = $1 AND g.name = 'Aurora' AND a.user_id = $2 AND m.status = 'active'
                 AND m.end_date = (m.start_date + interval '18 months')::date)",
            )
            .bind(mandate)
            .bind(first)
            .fetch_one(&db.pool)
            .await
            .unwrap();
            assert!(installed);
        } else {
            let next: Uuid = details["nextElectionId"].as_str().unwrap().parse().unwrap();
            let successors: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM election e JOIN election_authority a USING (election_id)
                 WHERE previous_election_id = $1 AND e.election_id = $2
                   AND status = 'preparing' AND a.role = 'commission' AND a.account_id = $3
                   AND NOT EXISTS (SELECT 1 FROM election_authority s WHERE s.election_id = e.election_id AND s.role = 'slate')",
            ).bind(id).bind(next).bind(commission).fetch_one(&db.pool).await.unwrap();
            assert_eq!(successors, 1);
        }
    }

    clock.abort();
    concurrent_clock.abort();
    db.close().await;
}

#[tokio::test]
async fn election_clock_publishes_a_confidential_manifest_from_registered_custodians() {
    let db = TestDatabase::new().await;
    sqlx::raw_sql(include_str!("../../cucumber/fixtures/api_bdd.sql"))
        .execute(&db.pool)
        .await
        .unwrap();

    let ids = |suffix: u128| Uuid::from_u128(0x018f0000_0000_7000_8000_000000000000 + suffix);
    let (institution, center, commission, representative) = (ids(0), ids(1), ids(0x12), ids(0x13));
    let id = Uuid::new_v4();
    let slate = Uuid::new_v4();
    let election = ElectionId::try_from_uuid(id).unwrap();
    let repo = PgDatabase::new(db.pool.clone());
    sqlx::query(
        "INSERT INTO election (election_id, academic_center_id, modality, starts_at, ends_at,
                              registrations_opened_at, takeover_date, mandate_duration_months)
         VALUES ($1, $2, 'confidential', date_trunc('second', now()) - interval '1 minute',
                 date_trunc('second', now()) + interval '1 hour',
                 date_trunc('second', now()) - interval '1 hour',
                 (now() AT TIME ZONE 'America/Sao_Paulo')::date + 1, 12)",
    )
    .bind(id)
    .bind(center)
    .execute(&db.pool)
    .await
    .unwrap();

    let keys: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../packages/api-contracts/elections/vectors.json"
    )))
    .unwrap();
    let credential = |authority, role, key: &str| {
        tally::authority_key(
            election,
            AuthorityId::try_from_uuid(authority).unwrap(),
            role,
            keys["keys"][key].as_str().unwrap(),
            &elgamal::generate_authority_key_pair().unwrap(),
        )
        .unwrap()
    };
    sqlx::query(
        "INSERT INTO election_authority
         (election_id, authority_id, account_id, role, credential)
         VALUES ($1, $1, $2, 'commission', $3)",
    )
    .bind(id)
    .bind(commission)
    .bind(credential(id, AuthorityRole::Commission, "authority-1"))
    .execute(&db.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO election_authority
         (election_id, authority_id, account_id, role, credential, slate_id, slate_name, position)
         VALUES ($1, $2, $3, 'slate', $4, $2, 'Aurora', 1)",
    )
    .bind(id)
    .bind(slate)
    .bind(representative)
    .bind(credential(
        slate,
        AuthorityRole::Slate(SlateId::try_from_uuid(slate).unwrap()),
        "authority-2",
    ))
    .execute(&db.pool)
    .await
    .unwrap();

    let signer =
        ServerSigner::from_pkcs8_pem(include_str!("../../fixtures/jwt/test-only-rsa-private.pem"))
            .unwrap();
    let clock = start_election_clock(repo.clone(), Some(Arc::new(signer)));
    let details = tokio::time::timeout(std::time::Duration::from_secs(8), async {
        loop {
            let details = cycle::details(
                &repo,
                id,
                SetupActor {
                    account: representative,
                    institution,
                },
                0,
            )
            .await
            .unwrap();
            if details.opened {
                break details;
            }
            tokio::time::sleep(std::time::Duration::from_millis(40)).await;
        }
    })
    .await
    .expect("o relógio deve publicar o manifesto e abrir a votação confidencial");

    assert_eq!(details.slates[0].id, slate);
    assert_eq!(details.manifest_hash.as_deref().unwrap().len(), 64);
    let options: Vec<Uuid> =
        sqlx::query_scalar("SELECT option_ids FROM election_board WHERE election_id = $1")
            .bind(id)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(options, [slate, Uuid::nil()]);
    clock.abort();
    db.close().await;
}
