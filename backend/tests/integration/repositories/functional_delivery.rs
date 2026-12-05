//! Percursos de persistência que atravessam PRs com modelos originalmente divergentes.

use std::sync::Arc;

use backend::modules::{
    events::{
        application::{EventApplicationError, EventRepository},
        domain::{
            Event, EventRegistrationPolicy, EventReview, entities::event::ACADEMIC_CENTER_VENUE,
        },
        infrastructure::PostgresEventRepository,
    },
    news::{
        application::{
            commands::{CreateNewsArticleCommand, NewNewsStatus},
            services::NewsApplicationService,
        },
        infrastructure::{PgNewsRepository, StaticRoleNewsAuthorization},
    },
};
use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::support::TestDatabase;

#[tokio::test]
async fn event_registration_consumes_and_releases_the_only_place() {
    let db = TestDatabase::new().await;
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
    assert!(
        repo.find_published_by_ca(ca)
            .await
            .unwrap()
            .is_empty()
    );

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
