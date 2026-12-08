//! Contratos SQL de identidade: um único PostgreSQL descartável com migrations reais.
//!
//! Cada caso usa instituição e UID próprios. Não lê DATABASE_URL nem acessa o banco
//! de desenvolvimento. Execute `cargo test --test integration repositories::identity::` com Docker.

use crate::support::TestDatabase;
use backend::{
    infrastructure::database::PgDatabase,
    modules::identity::{
        application::{
            error::InstitutionRepositoryError,
            ports::{InstitutionRepository, InstitutionalVerificationRepository, UserRepository},
        },
        domain::{CatalogStatus, entities::institutional_verification::InstitutionalVerification},
    },
};
use chrono::{Duration, Utc};
use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

/// Cria cadastro e evidência distintos para um caso, sem credenciais institucionais reais.
async fn fixture(pool: &PgPool, student: bool) -> InstitutionalVerification {
    let id = Uuid::new_v4();
    let tenant = Uuid::new_v4();
    let group = Uuid::new_v4();

    sqlx::query("INSERT INTO institution (id,name,acronym,microsoft_tenant_id,microsoft_student_group_id) VALUES ($1,'Instituição fictícia','IF',$2,$3)")
        .bind(id).bind(tenant).bind(group).execute(pool).await.unwrap();
    // Arredonda para microssegundos, a precisão persistida pelo PostgreSQL.

    let checked_at =
        chrono::DateTime::from_timestamp_micros(Utc::now().timestamp_micros()).unwrap();

    let user_id = PgDatabase::new(pool.clone())
        .provision(&Uuid::new_v4().to_string())
        .await
        .unwrap()
        .id();

    InstitutionalVerification::new(
        user_id,
        Some("Nome institucional".into()),
        student.then(|| "Curso".into()),
        id,
        Uuid::new_v4(),
        tenant,
        group,
        student,
        checked_at,
        checked_at + Duration::hours(24),
    )
    .unwrap()
}

async fn uid(pool: &PgPool, id: Uuid) -> String {
    sqlx::query_scalar("SELECT firebase_uid FROM app_user WHERE id=$1")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Reproduz a evolução das evidências em um schema isolado do banco de testes.
///
/// Usa uma transação de `pool` e `search_path` próprio para reproduzir um banco
/// anterior ao provisionamento, seguido das migrations de complementos, curso e
/// e-mail transitório. Confere a migração das identidades, o rebaixamento de
/// evidências sem curso e a remoção das colunas declaradas, preservando o e-mail
/// escolhido. O rollback descarta o schema e seus dados, reutilizando o PostgreSQL
/// da suíte sem alterar as fixtures dos casos seguintes.
async fn legacy_evidence_migration(pool: &PgPool) {
    let mut tx = pool.begin().await.unwrap();
    let schema = format!("legacy_{}", Uuid::new_v4().simple());

    sqlx::raw_sql(&format!(
        "CREATE SCHEMA {schema}; SET LOCAL search_path TO {schema};"
    ))
    .execute(&mut *tx)
    .await
    .unwrap();

    sqlx::raw_sql(include_str!(
        "../../../migrations/20261019205625_create_institution.sql"
    ))
    .execute(&mut *tx)
    .await
    .unwrap();

    sqlx::raw_sql(include_str!(
        "../../../migrations/20261019211713_create_institutional_verification.sql"
    ))
    .execute(&mut *tx)
    .await
    .unwrap();

    sqlx::raw_sql("INSERT INTO institution (name,microsoft_tenant_id,microsoft_student_group_id) VALUES ('Legada',gen_random_uuid(),gen_random_uuid()); INSERT INTO institutional_verification SELECT 'legacy-uid',gen_random_uuid(),id,microsoft_tenant_id,microsoft_student_group_id,true,now(),now()+interval '1 day' FROM institution;").execute(&mut *tx).await.unwrap();

    let expiry: chrono::DateTime<Utc> =
        sqlx::query_scalar("SELECT expires_at FROM institutional_verification")
            .fetch_one(&mut *tx)
            .await
            .unwrap();

    sqlx::raw_sql(include_str!(
        "../../../migrations/20261019213000_create_academic_center_table.sql"
    ))
    .execute(&mut *tx)
    .await
    .unwrap();

    sqlx::raw_sql(include_str!(
        "../../../migrations/20261111210000_provision_internal_users.sql"
    ))
    .execute(&mut *tx)
    .await
    .unwrap();

    let (uid, status, restored_expiry): (String, String, chrono::DateTime<Utc>) = sqlx::query_as("SELECT u.firebase_uid,u.status::text,v.expires_at FROM institutional_verification v JOIN app_user u ON u.id=v.user_id").fetch_one(&mut *tx).await.unwrap();

    assert_eq!(uid, "legacy-uid");
    assert_eq!(status, "incomplete");
    assert_eq!(expiry, restored_expiry);

    sqlx::raw_sql(include_str!(
        "../../../migrations/20261112160000_add_user_profile_supplements.sql"
    ))
    .execute(&mut *tx)
    .await
    .unwrap();

    for (uid, course) in [
        ("without-course", None),
        ("empty-course", Some("")),
        ("blank-course", Some(" \t\n")),
        ("verified-course", Some("Curso institucional")),
    ] {
        let user_id = Uuid::new_v4();

        sqlx::query(
            "INSERT INTO app_user (id,firebase_uid,course_name) VALUES ($1,$2,'Curso declarado')",
        )
        .bind(user_id)
        .bind(uid)
        .execute(&mut *tx)
        .await
        .unwrap();
        sqlx::query(
            r#"
            INSERT INTO institutional_verification (
                user_id, microsoft_object_id, institution_id, microsoft_tenant_id,
                microsoft_student_group_id, student_membership_confirmed,
                checked_at, expires_at, course_name
            )
            SELECT $1, gen_random_uuid(), id, microsoft_tenant_id,
                microsoft_student_group_id, true, now(), now() + interval '120 days', $2
            FROM institution
            "#,
        )
        .bind(user_id)
        .bind(course)
        .execute(&mut *tx)
        .await
        .unwrap();
    }

    sqlx::raw_sql(include_str!(
        "../../../migrations/20261114120000_require_verified_student_course.sql"
    ))
    .execute(&mut *tx)
    .await
    .unwrap();

    sqlx::query("UPDATE app_user SET institutional_email='declarado@example.test',email='escolhido@example.test'")
        .execute(&mut *tx).await.unwrap();
    sqlx::query("UPDATE institutional_verification SET profile_email='graph@example.test'")
        .execute(&mut *tx)
        .await
        .unwrap();

    sqlx::raw_sql(include_str!(
        "../../../migrations/20261114123000_remove_institutional_email.sql"
    ))
    .execute(&mut *tx)
    .await
    .unwrap();

    let emails: Vec<String> = sqlx::query_scalar("SELECT email FROM app_user")
        .fetch_all(&mut *tx)
        .await
        .unwrap();

    assert!(emails.iter().all(|email| email == "escolhido@example.test"));

    let records: Vec<(String, bool, Option<String>)> = sqlx::query_as(
        r#"
        SELECT u.firebase_uid, v.student_membership_confirmed, v.course_name
        FROM institutional_verification v
        JOIN app_user u ON u.id = v.user_id
        "#,
    )
    .fetch_all(&mut *tx)
    .await
    .unwrap();

    for (uid, confirmed, course) in records {
        assert_eq!(confirmed, uid == "verified-course");
        assert_eq!(
            course.as_deref(),
            (uid == "verified-course").then_some("Curso institucional")
        );
    }

    let removed_column: bool = sqlx::query_scalar(
        r#"
        SELECT EXISTS (
            SELECT 1 FROM information_schema.columns
            WHERE table_schema = $1 AND (
                (table_name = 'app_user' AND column_name IN ('course_name', 'institutional_email'))
                OR (table_name = 'institutional_verification' AND column_name = 'profile_email')
            )
        )
        "#,
    )
    .bind(&schema)
    .fetch_one(&mut *tx)
    .await
    .unwrap();

    assert!(!removed_column);

    tx.rollback().await.unwrap();
}

/// Provisionamento concorrente preserva UID, ID, status e os dados do perfil.
async fn user_provisioning(pool: &PgPool, repo: &PgDatabase) {
    use backend::modules::identity::domain::UserStatus;

    let uid = Uuid::new_v4().to_string();
    let (a, b) = tokio::join!(repo.provision(&uid), repo.provision(&uid));
    let mut user = a.unwrap();

    assert_eq!(user.id(), b.unwrap().id());
    assert_eq!(user.status(), UserStatus::Incomplete);

    assert_eq!(user.favorite_academic_center_id(), None);

    let institution = fixture(pool, true).await.institution_id();
    let favorite: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_center (institution_id, name) VALUES ($1, 'CA de teste') RETURNING id",
    )
    .bind(institution)
    .fetch_one(pool)
    .await
    .unwrap();

    let mut stale_copy = repo.provision(&uid).await.unwrap();

    user.complete_profile(
        Some("Nome declarado".into()),
        " Apelido ".into(),
        3,
        "2024.1".into(),
        Some(favorite),
        Utc::now(),
    )
    .unwrap();

    assert!(
        repo.update_profile(&user, Some(favorite))
            .await
            .unwrap()
            .is_some()
    );
    assert_eq!(repo.provision(&uid).await.unwrap().email(), None);

    sqlx::query("UPDATE app_user SET email = $2 WHERE id = $1")
        .bind(user.id())
        .bind("pessoal@example.test")
        .execute(pool)
        .await
        .unwrap();

    stale_copy
        .complete_profile(
            Some("Nome declarado".into()),
            "Apelido".into(),
            3,
            "2024.1".into(),
            None,
            Utc::now() + Duration::seconds(1),
        )
        .unwrap();

    let updated = repo
        .update_profile(&stale_copy, None)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated.favorite_academic_center_id(), Some(favorite));

    let completed_at: chrono::DateTime<Utc> =
        sqlx::query_scalar("SELECT profile_completed_at FROM app_user WHERE id=$1")
            .bind(user.id())
            .fetch_one(pool)
            .await
            .unwrap();

    assert_eq!(
        completed_at.timestamp_micros(),
        user.profile_completed_at().unwrap().timestamp_micros()
    );

    let restored = repo.provision(&uid).await.unwrap();

    assert_eq!(restored.status(), UserStatus::Active);
    assert_eq!(restored.nickname(), Some("Apelido"));
    assert_eq!(restored.name(), Some("Nome declarado"));
    assert_eq!(restored.email(), Some("pessoal@example.test"));
    assert_eq!(restored.favorite_academic_center_id(), Some(favorite));
    assert_eq!(restored.current_semester(), Some(3));
    assert_eq!(restored.institution_entry_semester(), Some("2024.1"));

    sqlx::query("UPDATE app_user SET status='inactive' WHERE id=$1")
        .bind(user.id())
        .execute(pool)
        .await
        .unwrap();

    assert!(repo.update_profile(&user, None).await.unwrap().is_none());
    assert_eq!(
        repo.provision(&uid).await.unwrap().status(),
        UserStatus::Inactive
    );

    sqlx::query("DELETE FROM academic_center WHERE id = $1")
        .bind(favorite)
        .execute(pool)
        .await
        .unwrap();
    assert_eq!(
        repo.provision(&uid)
            .await
            .unwrap()
            .favorite_academic_center_id(),
        None
    );

    for invalid in [String::new(), "a".repeat(129)] {
        assert!(repo.provision(&invalid).await.is_err());
    }

    let id = Uuid::new_v4();

    assert!(
        sqlx::query("INSERT INTO app_user (id,firebase_uid,status) VALUES ($1,$2,'active')")
            .bind(id)
            .bind(id.to_string())
            .execute(pool)
            .await
            .is_err()
    );
}

/// Busca por tenant distingue ausência, mapeia enum PostgreSQL e preserva cadastro inativo.
async fn institution_lookup(pool: &PgPool, repo: &PgDatabase) {
    let v = fixture(pool, true).await;

    assert!(
        repo.find_by_microsoft_tenant_id(Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );

    let institution = repo
        .find_by_microsoft_tenant_id(v.microsoft_tenant_id())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(institution.id(), v.institution_id());
    assert_eq!(institution.name(), "Instituição fictícia");
    assert_eq!(institution.acronym(), Some("IF"));
    assert_eq!(
        institution.microsoft_student_group_id(),
        v.microsoft_student_group_id()
    );
    assert!(matches!(institution.status(), CatalogStatus::Active));

    sqlx::query("UPDATE institution SET status='inactive', acronym=NULL WHERE id=$1")
        .bind(v.institution_id())
        .execute(pool)
        .await
        .unwrap();

    let institution = repo
        .find_by_microsoft_tenant_id(v.microsoft_tenant_id())
        .await
        .unwrap()
        .unwrap();

    assert!(matches!(institution.status(), CatalogStatus::Inactive));
    assert!(institution.acronym().is_none());
}

/// Usa a oferta da instituição para consultar a grafia de exibição do curso.
async fn course_display_name_lookup(pool: &PgPool, repo: &PgDatabase) {
    let first = fixture(pool, true).await;
    let second = fixture(pool, true).await;

    assert!(repo.save(&first).await.unwrap());
    assert_eq!(
        repo.find_course_display_name(second.institution_id(), "Curso")
            .await
            .unwrap(),
        None
    );

    assert!(repo.save(&second).await.unwrap());
    sqlx::query(
        "UPDATE course SET name = 'Curso de Computação'
         FROM institution_course AS offer
         WHERE course.id = offer.course_id AND offer.institution_id = $1
           AND offer.graph_name = 'Curso'",
    )
    .bind(first.institution_id())
    .execute(pool)
    .await
    .unwrap();

    for (institution, expected) in [
        (first.institution_id(), "Curso de Computação"),
        (second.institution_id(), "Curso"),
    ] {
        assert_eq!(
            repo.find_course_display_name(institution, "Curso")
                .await
                .unwrap()
                .as_deref(),
            Some(expected)
        );
    }
}

/// Evidências vigentes de estudantes e não estudantes preservam todos os identificadores.
async fn evidence_roundtrip(pool: &PgPool, repo: &PgDatabase) {
    for student in [true, false] {
        let v = fixture(pool, student).await;

        assert!(repo.save(&v).await.unwrap());

        let stored = repo
            .find_valid_by_firebase_uid(&uid(pool, v.user_id()).await)
            .await
            .unwrap()
            .expect("ambos os vínculos devem ser reutilizáveis");

        assert_eq!(stored.user_id(), v.user_id());
        assert_eq!(stored.microsoft_object_id(), v.microsoft_object_id());
        assert_eq!(stored.institution_id(), v.institution_id());
        assert_eq!(stored.microsoft_tenant_id(), v.microsoft_tenant_id());
        assert_eq!(
            stored.microsoft_student_group_id(),
            v.microsoft_student_group_id()
        );
        assert_eq!(stored.student_membership_confirmed(), student);
        assert_eq!(stored.checked_at(), v.checked_at());
        assert_eq!(stored.expires_at(), v.expires_at());

        let stored_by_id = repo
            .find_valid_by_user_id(v.user_id())
            .await
            .unwrap()
            .expect("consulta por user_id deve retornar a mesma evidência");
        assert_eq!(stored_by_id.user_id(), v.user_id());
        assert_eq!(stored_by_id.microsoft_object_id(), v.microsoft_object_id());

        assert!(
            repo.find_valid_by_firebase_uid("uid-ausente")
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            repo.find_valid_by_user_id(Uuid::new_v4())
                .await
                .unwrap()
                .is_none()
        );
    }
}

/// A consulta por UID não entrega a evidência de outra pessoa com o mesmo objeto Microsoft.
async fn uid_isolation(pool: &PgPool, repo: &PgDatabase) {
    let v = fixture(pool, true).await;

    repo.save(&v).await.unwrap();

    assert!(
        repo.find_valid_by_firebase_uid(&Uuid::new_v4().to_string())
            .await
            .unwrap()
            .is_none()
    );

    let other_user_id = repo
        .provision(&Uuid::new_v4().to_string())
        .await
        .unwrap()
        .id();

    let other = InstitutionalVerification::reconstitute(
        other_user_id,
        v.profile_name().map(ToString::to_string),
        None,
        v.institution_id(),
        v.microsoft_object_id(),
        v.microsoft_tenant_id(),
        v.microsoft_student_group_id(),
        false,
        v.checked_at(),
        v.expires_at(),
    )
    .unwrap();

    repo.save(&other).await.unwrap();

    assert!(
        repo.find_valid_by_firebase_uid(&uid(pool, v.user_id()).await)
            .await
            .unwrap()
            .unwrap()
            .student_membership_confirmed()
    );
    assert!(
        !repo
            .find_valid_by_firebase_uid(&uid(pool, other.user_id()).await)
            .await
            .unwrap()
            .unwrap()
            .student_membership_confirmed()
    );
}

/// Evidência expirada e alterações de tenant/grupo invalidam a reutilização.
async fn stale_evidence_is_filtered(pool: &PgPool, repo: &PgDatabase) {
    let v = fixture(pool, true).await;
    let checked_at = Utc::now() - Duration::hours(2);
    let expires_at = Utc::now() - Duration::hours(1);

    let expired = InstitutionalVerification::reconstitute(
        v.user_id(),
        v.profile_name().map(ToString::to_string),
        v.course_name().map(ToString::to_string),
        v.institution_id(),
        v.microsoft_object_id(),
        v.microsoft_tenant_id(),
        v.microsoft_student_group_id(),
        v.student_membership_confirmed(),
        checked_at,
        expires_at,
    )
    .unwrap();

    repo.save(&expired).await.unwrap();

    assert!(
        repo.find_valid_by_firebase_uid(&uid(pool, expired.user_id()).await)
            .await
            .unwrap()
            .is_none()
    );

    for column in ["microsoft_tenant_id", "microsoft_student_group_id"] {
        let v = fixture(pool, true).await;

        repo.save(&v).await.unwrap();
        sqlx::query(&format!("UPDATE institution SET {column}=$1 WHERE id=$2"))
            .bind(Uuid::new_v4())
            .bind(v.institution_id())
            .execute(pool)
            .await
            .unwrap();

        assert!(
            repo.find_valid_by_firebase_uid(&uid(pool, v.user_id()).await)
                .await
                .unwrap()
                .is_none()
        );
    }
}

/// Nova resposta substitui todos os dados; escritas anteriores ou empatadas são descartadas.
async fn newer_evidence_wins(pool: &PgPool, repo: &PgDatabase) {
    let old = fixture(pool, true).await;

    repo.save(&old).await.unwrap();

    let latest_checked_at = old.checked_at() + Duration::seconds(1);
    let latest_expires_at = latest_checked_at + Duration::hours(24);
    let latest_inst = fixture(pool, false).await;

    let latest = InstitutionalVerification::reconstitute(
        old.user_id(),
        latest_inst.profile_name().map(ToString::to_string),
        None,
        latest_inst.institution_id(),
        latest_inst.microsoft_object_id(),
        latest_inst.microsoft_tenant_id(),
        latest_inst.microsoft_student_group_id(),
        false,
        latest_checked_at,
        latest_expires_at,
    )
    .unwrap();

    assert!(repo.save(&latest).await.unwrap());
    assert!(!repo.save(&old).await.unwrap());

    let tied = InstitutionalVerification::reconstitute(
        latest.user_id(),
        latest.profile_name().map(ToString::to_string),
        Some("Curso".into()),
        latest.institution_id(),
        latest.microsoft_object_id(),
        latest.microsoft_tenant_id(),
        latest.microsoft_student_group_id(),
        true,
        latest.checked_at(),
        latest.expires_at(),
    )
    .unwrap();

    assert!(!repo.save(&tied).await.unwrap());

    let stored = repo
        .find_valid_by_firebase_uid(&uid(pool, old.user_id()).await)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(stored.institution_id(), latest.institution_id());
    assert_eq!(stored.microsoft_object_id(), latest.microsoft_object_id());
    assert!(!stored.student_membership_confirmed());
    assert_eq!(stored.checked_at(), latest.checked_at());

    let next_checked_at = latest.checked_at() + Duration::seconds(1);
    let next_expires_at = latest.expires_at() + Duration::seconds(1);

    let next = InstitutionalVerification::reconstitute(
        latest.user_id(),
        latest.profile_name().map(ToString::to_string),
        Some("Curso".into()),
        latest.institution_id(),
        latest.microsoft_object_id(),
        latest.microsoft_tenant_id(),
        latest.microsoft_student_group_id(),
        true,
        next_checked_at,
        next_expires_at,
    )
    .unwrap();

    assert!(repo.save(&next).await.unwrap());
    assert!(
        repo.find_valid_by_firebase_uid(&uid(pool, next.user_id()).await)
            .await
            .unwrap()
            .unwrap()
            .student_membership_confirmed()
    );
}

/// UPSERT concorrente preserva o maior checked_at, independentemente da ordem de chegada.
async fn concurrent_writes_preserve_newest(pool: &PgPool, repo: &PgDatabase) {
    let old = fixture(pool, true).await;
    let new = InstitutionalVerification::reconstitute(
        old.user_id(),
        old.profile_name().map(ToString::to_string),
        None,
        old.institution_id(),
        old.microsoft_object_id(),
        old.microsoft_tenant_id(),
        old.microsoft_student_group_id(),
        false,
        old.checked_at() + Duration::seconds(1),
        old.expires_at() + Duration::seconds(1),
    )
    .unwrap();

    let (a, b) = tokio::join!(repo.save(&old), repo.save(&new));

    a.unwrap();

    assert!(b.unwrap());

    let stored = repo
        .find_valid_by_firebase_uid(&uid(pool, old.user_id()).await)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(stored.checked_at(), new.checked_at());
    assert!(!stored.student_membership_confirmed());
}

/// FKs, UID e período inválidos são rejeitados, sem transformar falhas em sucesso.
async fn invalid_evidence_is_rejected(pool: &PgPool, repo: &PgDatabase) {
    let v = fixture(pool, true).await;

    for kind in 0..8 {
        let invalid = match kind {
            0 => InstitutionalVerification::reconstitute(
                v.user_id(),
                v.profile_name().map(ToString::to_string),
                v.course_name().map(ToString::to_string),
                Uuid::new_v4(),
                v.microsoft_object_id(),
                v.microsoft_tenant_id(),
                v.microsoft_student_group_id(),
                v.student_membership_confirmed(),
                v.checked_at(),
                v.expires_at(),
            ),
            1 | 2 => InstitutionalVerification::reconstitute(
                Uuid::new_v4(),
                v.profile_name().map(ToString::to_string),
                v.course_name().map(ToString::to_string),
                v.institution_id(),
                v.microsoft_object_id(),
                v.microsoft_tenant_id(),
                v.microsoft_student_group_id(),
                v.student_membership_confirmed(),
                v.checked_at(),
                v.expires_at(),
            ),
            3 => InstitutionalVerification::reconstitute(
                v.user_id(),
                v.profile_name().map(ToString::to_string),
                v.course_name().map(ToString::to_string),
                v.institution_id(),
                v.microsoft_object_id(),
                v.microsoft_tenant_id(),
                v.microsoft_student_group_id(),
                v.student_membership_confirmed(),
                v.checked_at(),
                v.checked_at(),
            ),
            4 => InstitutionalVerification::reconstitute(
                v.user_id(),
                v.profile_name().map(ToString::to_string),
                None,
                v.institution_id(),
                v.microsoft_object_id(),
                v.microsoft_tenant_id(),
                v.microsoft_student_group_id(),
                true,
                v.checked_at(),
                v.expires_at(),
            ),
            5 => InstitutionalVerification::reconstitute(
                v.user_id(),
                v.profile_name().map(ToString::to_string),
                Some(String::new()),
                v.institution_id(),
                v.microsoft_object_id(),
                v.microsoft_tenant_id(),
                v.microsoft_student_group_id(),
                true,
                v.checked_at(),
                v.expires_at(),
            ),
            6 => InstitutionalVerification::reconstitute(
                v.user_id(),
                v.profile_name().map(ToString::to_string),
                Some(" \t\n".into()),
                v.institution_id(),
                v.microsoft_object_id(),
                v.microsoft_tenant_id(),
                v.microsoft_student_group_id(),
                true,
                v.checked_at(),
                v.expires_at(),
            ),
            _ => InstitutionalVerification::reconstitute(
                v.user_id(),
                v.profile_name().map(ToString::to_string),
                v.course_name().map(ToString::to_string),
                v.institution_id(),
                v.microsoft_object_id(),
                v.microsoft_tenant_id(),
                v.microsoft_student_group_id(),
                false,
                v.checked_at(),
                v.expires_at(),
            ),
        }
        .unwrap();

        assert!(repo.save(&invalid).await.is_err());
    }

    assert!(
        repo.find_valid_by_firebase_uid(&uid(pool, v.user_id()).await)
            .await
            .unwrap()
            .is_none()
    );
}

/// O banco preserva o catálogo e remove a evidência quando a instituição é excluída.
///
/// Uma oferta registrada pela confirmação de estudante impede a exclusão da
/// instituição. Depois de remover a oferta, a evidência é excluída em cascata.
async fn institution_constraints_and_cascade(pool: &PgPool, repo: &PgDatabase) {
    let v = fixture(pool, true).await;

    repo.save(&v).await.unwrap();

    let duplicate = sqlx::query("INSERT INTO institution (name,microsoft_tenant_id,microsoft_student_group_id) VALUES ('Outra',$1,$2)")
        .bind(v.microsoft_tenant_id()).bind(Uuid::new_v4()).execute(pool).await.unwrap_err();

    assert_eq!(
        duplicate.as_database_error().unwrap().code().as_deref(),
        Some("23505")
    );

    for column in ["name", "acronym"] {
        let error = sqlx::query(&format!(
            "UPDATE institution SET {column}='   ' WHERE id=$1"
        ))
        .bind(v.institution_id())
        .execute(pool)
        .await
        .unwrap_err();

        assert_eq!(
            error.as_database_error().unwrap().code().as_deref(),
            Some("23514")
        );
    }

    let offered_course = sqlx::query("DELETE FROM institution WHERE id=$1")
        .bind(v.institution_id())
        .execute(pool)
        .await
        .unwrap_err();

    assert_eq!(
        offered_course.as_database_error().unwrap().constraint(),
        Some("institution_course_institution_id_fkey")
    );

    sqlx::query("DELETE FROM institution_course WHERE institution_id=$1")
        .bind(v.institution_id())
        .execute(pool)
        .await
        .unwrap();

    sqlx::query("DELETE FROM institution WHERE id=$1")
        .bind(v.institution_id())
        .execute(pool)
        .await
        .unwrap();

    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM institutional_verification WHERE user_id=$1")
            .bind(v.user_id())
            .fetch_one(pool)
            .await
            .unwrap();

    assert_eq!(count, 0);
}

/// Falhas de aquisição de conexão preservam os erros técnicos dos contratos.
async fn closed_pool_returns_repository_errors() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://test:test@127.0.0.1:1/test")
        .unwrap();

    pool.close().await;

    let repo = PgDatabase::new(pool);

    assert!(matches!(
        repo.find_by_microsoft_tenant_id(Uuid::new_v4()).await,
        Err(InstitutionRepositoryError::InternalServer)
    ));
    assert!(repo.find_valid_by_firebase_uid("uid").await.is_err());
    assert!(repo.get_by_firebase_uid("uid").await.is_err());
    assert!(repo.provision("uid").await.is_err());

    let now = Utc::now();
    let v = InstitutionalVerification::reconstitute(
        Uuid::new_v4(),
        None,
        None,
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        false,
        now,
        now + Duration::hours(1),
    )
    .unwrap();

    assert!(repo.save(&v).await.is_err());
}

/// Executa nove contratos em um único container; o descarte remove o banco mesmo em panic.
#[tokio::test]
async fn postgresql_identity_contracts() {
    let database = TestDatabase::new().await;
    let pool = database.pool.clone();
    let repo = PgDatabase::new(pool.clone());

    legacy_evidence_migration(&pool).await;
    user_provisioning(&pool, &repo).await;
    institution_lookup(&pool, &repo).await;
    course_display_name_lookup(&pool, &repo).await;
    evidence_roundtrip(&pool, &repo).await;
    uid_isolation(&pool, &repo).await;
    stale_evidence_is_filtered(&pool, &repo).await;
    newer_evidence_wins(&pool, &repo).await;
    concurrent_writes_preserve_newest(&pool, &repo).await;
    invalid_evidence_is_rejected(&pool, &repo).await;
    institution_constraints_and_cascade(&pool, &repo).await;
    closed_pool_returns_repository_errors().await;
    database.close().await;
}
