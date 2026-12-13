//! Integração do router e extractor com PostgreSQL real e provedores HTTP locais.
//! Uma única instância PostgreSQL atende todos os fluxos deste teste.
//! Execute `cargo test --test integration --features test-support http::identity::`.

use crate::support::TestDatabase;
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use backend::{
    api::state::AppState,
    config::HttpConfig,
    infrastructure::database::PgDatabase,
    modules::{
        ca::domain::{entities::Permission, ids::RoleTemplateId},
        identity::application::ports::UserRepository,
    },
    test_support,
};
use chrono::Utc;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const PROJECT: &str = "http-identity-tests";

const KEY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/jwt/test-only-rsa-private.pem"
));

const JWKS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/jwt/jwks.json"
));

/// Gera token local RS256 com identidade Microsoft vinculada, sem Firebase real.
fn token(uid: &str, object: Uuid) -> String {
    token_with_provider(uid, object, "microsoft.com", "institucional@example.test")
}

fn token_with_provider(uid: &str, object: Uuid, provider: &str, email: &str) -> String {
    let now = Utc::now().timestamp();
    let mut header = Header::new(Algorithm::RS256);

    header.kid = Some("test-kid".into());

    encode(&header,&json!({"sub":uid,"aud":PROJECT,"iss":format!("https://securetoken.google.com/{PROJECT}"),"iat":now-60,"auth_time":now-120,"exp":now+3600,"email":email,"firebase":{"sign_in_provider":provider,"identities":{"microsoft.com":[object]}}}),&EncodingKey::from_rsa_pem(KEY.as_bytes()).unwrap()).unwrap()
}

/// Envia uma requisição em memória e interpreta seu corpo, sem servidor HTTP do backend.
async fn request(
    app: &Router,
    path: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let http_method = match (path, body.is_some()) {
        ("/users/me/profile", true) => "PUT",
        (_, true) => "POST",
        (_, false) => "GET",
    };
    request_with_method(app, http_method, path, token, body).await
}

async fn request_with_method(
    app: &Router,
    http_method: &str,
    path: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let builder = Request::builder()
        .method(http_method)
        .uri(path)
        .header("authorization", format!("Bearer {token}"));
    let req = if let Some(body) = body {
        builder
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    } else {
        builder.body(Body::empty()).unwrap()
    };
    let response = app.clone().oneshot(req).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();

    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// Configura a sequência Graph para um usuário e exige token e grupo corretos.
async fn graph_mocks(graph: &MockServer, tenant: Uuid, group: Uuid, object: Uuid, student: bool) {
    graph_mocks_with_course(
        graph,
        tenant,
        group,
        object,
        student,
        Some(json!("Curso")),
        "graph@example.test",
    )
    .await;
}

/// Permite distinguir curso ausente de nulo e de texto vazio no Graph real simulado.
///
/// Registra no servidor `graph` uma resposta para organização, grupo e perfil,
/// cada qual esperada uma vez. `tenant`, `group` e `object` permitem confrontar os
/// identificadores com a instituição/token preparados pelo teste. `student` altera
/// somente a confirmação do grupo; não força a classificação de vínculo no backend.
///
/// `course: None` omite `jobTitle`; `Some(Value::Null)` devolve nulo explicitamente;
/// outros valores são enviados sem normalização para exercitar o cliente real.
/// `mail` é o endereço desta consulta, permitindo verificar que uma sincronização
/// posterior não substitui o e-mail interno. O helper monta expectativas HTTP,
/// sem gravar evidência ou simular a decisão de acesso que está sob teste.
async fn graph_mocks_with_course(
    graph: &MockServer,
    tenant: Uuid,
    group: Uuid,
    object: Uuid,
    student: bool,
    course: Option<Value>,
    mail: &str,
) {
    Mock::given(method("GET"))
        .and(path("/v1.0/organization"))
        .and(header("authorization", "Bearer graph-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value":[{"id":tenant}]})))
        .expect(1)
        .mount(graph)
        .await;

    Mock::given(method("POST"))
        .and(path("/v1.0/me/checkMemberGroups"))
        .and(header("authorization", "Bearer graph-token"))
        .and(body_json(json!({"groupIds":[group]})))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"value":if student {vec![group]} else {vec![]}})),
        )
        .expect(1)
        .mount(graph)
        .await;

    let mut body = json!({"id": object, "displayName": "Pessoa", "mail": mail});

    if let Some(course) = course {
        body["jobTitle"] = course;
    }

    Mock::given(method("GET"))
        .and(path("/v1.0/me"))
        .and(header("authorization", "Bearer graph-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(1)
        .mount(graph)
        .await;
}

/// Exercita verificação, persistência, reutilização e rejeições através do router real.
///
/// Estudantes e não estudantes recebem 200; identidade divergente, tenant desconhecido,
/// falha Graph, evidência ausente/expirada e falha SQL produzem os erros públicos corretos.
/// A rota protegida usa o extractor real e deve reutilizar o JWKS e dispensar Graph.
#[tokio::test]
async fn institutional_http_flows_with_real_database() {
    let database = TestDatabase::new().await;
    let pool = database.pool.clone();
    let jwks = MockServer::start().await;
    let graph = MockServer::start().await;

    Mock::given(path("/keys"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("cache-control", "max-age=300")
                .set_body_raw(JWKS, "application/json"),
        )
        .expect(1)
        .mount(&jwks)
        .await;

    let http_config = HttpConfig::default_for_test();
    let http = http_config.build_client().unwrap();
    let state = AppState::new(
        PgDatabase::new(pool.clone()),
        test_support::local_identity_clients_with_config(
            PROJECT.into(),
            http,
            format!("{}/keys", jwks.uri()),
            format!("{}/v1.0", graph.uri()),
            http_config.clone(),
        )
        .unwrap(),
    );
    let app = test_support::identity_router()
        .merge(backend::modules::ca::api::router())
        .merge(backend::modules::elections::api::protected_json_routes())
        .with_state(state);
    let tenant = Uuid::new_v4();
    let group = Uuid::new_v4();
    let institution = Uuid::new_v4();
    let object = Uuid::new_v4();

    sqlx::query("INSERT INTO institution (id,name,microsoft_tenant_id,microsoft_student_group_id) VALUES ($1,'Instituição HTTP',$2,$3)")
        .bind(institution).bind(tenant).bind(group).execute(&pool).await.unwrap();

    let other_institution = Uuid::new_v4();
    sqlx::query("INSERT INTO institution (id,name,microsoft_tenant_id,microsoft_student_group_id) VALUES ($1,'Outra instituição',$2,$3)")
        .bind(other_institution).bind(Uuid::new_v4()).bind(Uuid::new_v4()).execute(&pool).await.unwrap();

    let mut centers = Vec::new();
    for (institution_id, status) in [
        (institution, "active"),
        (institution, "archived"),
        (other_institution, "active"),
    ] {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO academic_center (institution_id,name,status) VALUES ($1,'CA de teste',$2) RETURNING id",
        )
        .bind(institution_id)
        .bind(status)
        .fetch_one(&pool)
        .await
        .unwrap();
        centers.push(id);
    }

    sqlx::query(
        "INSERT INTO academic_center_course (academic_center_id, course_name) VALUES ($1, 'Curso')",
    )
    .bind(centers[0])
    .execute(&pool)
    .await
    .unwrap();

    for (group_member, course) in [
        (true, Some(json!("Curso"))),
        (false, Some(json!("Professor"))),
        (true, None),
        (true, Some(Value::Null)),
        (true, Some(json!(""))),
        (true, Some(json!(" \t\n"))),
    ] {
        let student = group_member
            && course
                .as_ref()
                .and_then(Value::as_str)
                .is_some_and(|course| !course.trim().is_empty());
        let uid = Uuid::new_v4().to_string();
        let jwt = token(&uid, object);
        let (status, body) = request(&app, "/protected", &jwt, None).await;

        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["error"]["code"], "institutional_verification_required");

        let (status, body) = request(&app, "/auth/session", &jwt, None).await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"]["code"], "account_not_provisioned");
        assert!(graph.received_requests().await.unwrap().is_empty());

        graph_mocks_with_course(
            &graph,
            tenant,
            group,
            object,
            group_member,
            course.clone(),
            "graph@example.test",
        )
        .await;

        let (status, body) = request(
            &app,
            "/auth/institutional/verify",
            &jwt,
            Some(json!({"microsoftAccessToken":"graph-token"})),
        )
        .await;

        assert_eq!(status, StatusCode::OK, "{body}");

        let provisioned_user_id = Uuid::parse_str(body["user"]["id"].as_str().unwrap()).unwrap();

        assert_eq!(body["user"]["status"], "incomplete");
        assert_eq!(body["suggestedEmail"], "graph@example.test");
        assert!(body["verification"]["profile"].get("email").is_none());
        assert!(body["user"].get("institutionalEmail").is_none());
        assert!(body["user"]["nickname"].is_null());
        assert_eq!(
            body["verification"]["profile"]["affiliation"]["type"],
            if student { "student" } else { "nonStudent" }
        );

        if student {
            let (status, catalog) =
                request(&app, "/academic-centers?search=teste", &jwt, None).await;
            assert_eq!(status, StatusCode::OK, "{catalog}");
            assert_eq!(
                catalog,
                json!([{
                    "id": centers[0],
                    "name": "CA de teste",
                    "acronym": null,
                    "representsCourse": true,
                }])
            );

            let (status, favorite) = request(
                &app,
                &format!("/academic-centers/{}", centers[0]),
                &jwt,
                None,
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(favorite["id"], json!(centers[0]));

            for unavailable in &centers[1..] {
                assert_eq!(
                    request(
                        &app,
                        &format!("/academic-centers/{unavailable}"),
                        &jwt,
                        None
                    )
                    .await
                    .0,
                    StatusCode::NOT_FOUND
                );
            }

            let election = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO election (election_id, academic_center_id, starts_at, ends_at)
                 VALUES ($1, $2, now(), now() + interval '1 day')",
            )
            .bind(election)
            .bind(centers[0])
            .execute(&pool)
            .await
            .unwrap();

            let path = format!("/academic-centers/{}/elections", centers[0]);
            let (status, hidden) = request(&app, &path, &jwt, None).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(hidden, json!([]));

            sqlx::query(
                "INSERT INTO election_authority (election_id, authority_id, account_id, role)
                 VALUES ($1, gen_random_uuid(), $2, 'commission')",
            )
            .bind(election)
            .bind(provisioned_user_id)
            .execute(&pool)
            .await
            .unwrap();

            let (_, assigned) = request(&app, &path, &jwt, None).await;
            assert_eq!(assigned[0]["id"], json!(election));
            assert_eq!(assigned[0]["status"], "preparing");
            let (_, other_center) = request(
                &app,
                &format!("/academic-centers/{}/elections", centers[2]),
                &jwt,
                None,
            )
            .await;
            assert_eq!(other_center, json!([]));

            assert_eq!(
                body["verification"]["profile"]["affiliation"]["courseName"],
                "Curso"
            );
        } else {
            assert!(
                body["verification"]["profile"]["affiliation"]
                    .get("courseName")
                    .is_none()
            );
        }

        let stored:bool=sqlx::query_scalar("SELECT student_membership_confirmed FROM institutional_verification WHERE user_id=(SELECT id FROM app_user WHERE firebase_uid=$1)").bind(&uid).fetch_one(&pool).await.unwrap();

        assert_eq!(stored, student);

        graph.verify().await;
        graph.reset().await;

        let (status, body) = request(&app, "/protected", &jwt, None).await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"uid":uid,"institution":institution}));
        assert!(graph.received_requests().await.unwrap().is_empty());

        let (status, session) = request(&app, "/auth/session", &jwt, None).await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(session["user"]["id"], provisioned_user_id.to_string());
        assert_eq!(session["user"]["status"], "incomplete");
        assert!(session.get("suggestedEmail").is_none());
        assert!(session["verification"]["profile"].get("email").is_none());
        assert_eq!(
            session["verification"]["profile"]["microsoftObjectId"],
            object.to_string()
        );

        assert_eq!(
            session["verification"]["profile"]["affiliation"]["type"],
            if student { "student" } else { "nonStudent" }
        );

        if student {
            // Uma sincronização sem curso revoga a confirmação anterior, mantendo a conta.
            graph_mocks_with_course(
                &graph,
                tenant,
                group,
                object,
                true,
                Some(Value::Null),
                "graph@example.test",
            )
            .await;

            let (status, limited) = request(
                &app,
                "/auth/institutional/verify",
                &jwt,
                Some(json!({"microsoftAccessToken": "graph-token"})),
            )
            .await;

            assert_eq!(status, StatusCode::OK, "{limited}");
            assert_eq!(limited["user"]["id"], session["user"]["id"]);
            assert_eq!(
                limited["verification"]["profile"]["affiliation"]["type"],
                "nonStudent"
            );

            graph.verify().await;
            graph.reset().await;

            let (_, restored) = request(&app, "/auth/session", &jwt, None).await;

            assert_eq!(
                restored["verification"]["profile"]["affiliation"]["type"],
                "nonStudent"
            );
        }

        let profile = json!({
            "nickname": " Apelido ",
            "currentSemester": 4,
            "institutionEntrySemester": "2023.2",
            "favoriteAcademicCenterId": centers[0],
        });

        if student {
            for invalid in [Uuid::nil(), Uuid::new_v4(), centers[1], centers[2]] {
                let mut invalid_profile = profile.clone();
                invalid_profile["favoriteAcademicCenterId"] = json!(invalid);

                let (status, error) =
                    request(&app, "/users/me/profile", &jwt, Some(invalid_profile)).await;
                assert_eq!(status, StatusCode::BAD_REQUEST);
                assert_eq!(error["error"]["code"], "invalid_profile");
            }

            let (_, unchanged) = request(&app, "/auth/session", &jwt, None).await;
            assert_eq!(unchanged["user"]["status"], "incomplete");
            assert_eq!(unchanged["user"]["favoriteAcademicCenterId"], Value::Null);
        }

        let password_token =
            token_with_provider(&uid, object, "password", "escolhido@example.test");
        let mut invalid = profile.clone();

        invalid["currentSemester"] = json!(0);

        assert_eq!(
            request(&app, "/users/me/profile", &jwt, Some(invalid))
                .await
                .0,
            StatusCode::BAD_REQUEST
        );

        let mut spoofed = profile.clone();

        spoofed["email"] = json!("falso@example.test");

        assert_eq!(
            request(&app, "/users/me/profile", &jwt, Some(spoofed))
                .await
                .0,
            StatusCode::BAD_REQUEST
        );

        let mut profile_without_favorite = profile.clone();
        profile_without_favorite
            .as_object_mut()
            .unwrap()
            .remove("favoriteAcademicCenterId");

        if student {
            sqlx::query("UPDATE academic_center SET status = 'archived' WHERE id = $1")
                .bind(centers[0])
                .execute(&pool)
                .await
                .unwrap();
            let (status, catalog) = request(&app, "/academic-centers", &jwt, None).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(catalog, json!([]));

            let (status, first_user) = request(
                &app,
                "/users/me/profile",
                &jwt,
                Some(profile_without_favorite.clone()),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{first_user}");
            assert_eq!(first_user["status"], "active");
            assert_eq!(first_user["favoriteAcademicCenterId"], Value::Null);

            sqlx::query("UPDATE academic_center SET status = 'active' WHERE id = $1")
                .bind(centers[0])
                .execute(&pool)
                .await
                .unwrap();

            let second: Uuid = sqlx::query_scalar(
                "INSERT INTO academic_center (institution_id, name, status)
                 VALUES ($1, 'CA de teste suplementar', 'active') RETURNING id",
            )
            .bind(institution)
            .fetch_one(&pool)
            .await
            .unwrap();

            for (query, expected_ids) in [
                ("search=teste&limit=1", vec![centers[0]]),
                ("search=teste&limit=1&page=2", vec![second]),
                ("search=teste&limit=1&page=3", vec![]),
            ] {
                let (status, page) =
                    request(&app, &format!("/academic-centers?{query}"), &jwt, None).await;
                assert_eq!(status, StatusCode::OK, "{page}");
                let ids = page
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|center| center["id"].clone())
                    .collect::<Vec<_>>();
                assert_eq!(json!(ids), json!(expected_ids));
            }

            let (status, error) = request(&app, "/academic-centers?page=0", &jwt, None).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(error["error"]["code"], "invalid_page");
        }

        let (status, completed) =
            request(&app, "/users/me/profile", &jwt, Some(profile.clone())).await;

        assert_eq!(status, StatusCode::OK, "{completed}");
        assert_eq!(completed["status"], "active");
        assert_eq!(completed["favoriteAcademicCenterId"], json!(centers[0]));
        assert_eq!(completed["nickname"], "Apelido");
        assert!(completed["email"].is_null());
        assert_eq!(completed["currentSemester"], 4);
        assert_eq!(completed["institutionEntrySemester"], "2023.2");
        assert_eq!(completed["id"], session["user"]["id"]);

        let (status, unchanged) = request(
            &app,
            "/users/me/profile",
            &jwt,
            Some(profile_without_favorite),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(unchanged["favoriteAcademicCenterId"], json!(centers[0]));

        graph_mocks_with_course(
            &graph,
            tenant,
            group,
            object,
            group_member,
            course,
            "novo-graph@example.test",
        )
        .await;
        let (status, refreshed) = request(
            &app,
            "/auth/institutional/verify",
            &jwt,
            Some(json!({"microsoftAccessToken": "graph-token"})),
        )
        .await;

        assert_eq!(status, StatusCode::OK, "{refreshed}");
        assert!(refreshed.get("suggestedEmail").is_none());
        assert!(refreshed["user"]["email"].is_null());
        assert!(refreshed["verification"]["profile"].get("email").is_none());

        graph.verify().await;
        graph.reset().await;

        // O backend também protege os dados do Graph, mesmo sem a interface.

        for (key, value) in [("name", "Outro nome"), ("courseName", "Outro curso")] {
            let mut overwrite = profile.clone();

            overwrite[key] = json!(value);

            assert_eq!(
                request(&app, "/users/me/profile", &password_token, Some(overwrite))
                    .await
                    .0,
                StatusCode::BAD_REQUEST
            );
        }

        // Nem um endereço declarado nem null são aceitos no perfil institucional.
        for email in [json!("outro@example.test"), Value::Null] {
            let mut overwrite = profile.clone();
            overwrite["institutionalEmail"] = email;

            assert_eq!(
                request(&app, "/users/me/profile", &password_token, Some(overwrite))
                    .await
                    .0,
                StatusCode::BAD_REQUEST
            );
        }

        // Complementos são persistidos em app_user; a evidência continua nula.

        sqlx::query("UPDATE institutional_verification SET profile_name=NULL,course_name=NULL,student_membership_confirmed=FALSE WHERE user_id=(SELECT id FROM app_user WHERE firebase_uid=$1)")
            .bind(&uid).execute(&pool).await.unwrap();

        let mut supplement = profile.clone();

        supplement["name"] = json!(" Nome declarado ");

        for course in [json!("Curso declarado"), Value::Null] {
            let mut declared = supplement.clone();
            declared["courseName"] = course;

            assert_eq!(
                request(&app, "/users/me/profile", &password_token, Some(declared))
                    .await
                    .0,
                StatusCode::BAD_REQUEST
            );
        }

        let (status, supplemented) =
            request(&app, "/users/me/profile", &password_token, Some(supplement)).await;

        assert_eq!(status, StatusCode::OK, "{supplemented}");
        assert_eq!(supplemented["name"], "Nome declarado");

        let (_, restored) = request(&app, "/auth/session", &password_token, None).await;

        assert_eq!(restored["user"]["name"], "Nome declarado");
        assert_eq!(
            restored["user"]["favoriteAcademicCenterId"],
            json!(centers[0])
        );
        assert!(restored["user"].get("institutionalEmail").is_none());
        assert!(restored["verification"]["profile"]["name"].is_null());
        assert!(restored["verification"]["profile"].get("email").is_none());
        assert!(restored.get("suggestedEmail").is_none());

        assert!(restored["user"].get("courseName").is_none());
        assert_eq!(
            restored["verification"]["profile"]["affiliation"]["type"],
            "nonStudent"
        );
        assert!(
            restored["verification"]["profile"]["affiliation"]
                .get("courseName")
                .is_none()
        );

        assert_eq!(
            request(&app, "/auth/session", &password_token, None)
                .await
                .1["user"]["status"],
            "active"
        );
        assert!(graph.received_requests().await.unwrap().is_empty());

        sqlx::query("UPDATE institutional_verification SET checked_at=now()-interval '2 hours', expires_at=now()-interval '1 hour' WHERE user_id=(SELECT id FROM app_user WHERE firebase_uid=$1)").bind(&uid).execute(&pool).await.unwrap();

        assert_eq!(
            request(&app, "/protected", &jwt, None).await.0,
            StatusCode::FORBIDDEN
        );

        let (status, session) = request(&app, "/auth/session", &password_token, None).await;

        assert_eq!(status, StatusCode::OK);
        assert!(session["verification"].is_null());
        assert_eq!(session["user"]["status"], "active");

        sqlx::query("UPDATE app_user SET status='inactive' WHERE firebase_uid=$1")
            .bind(&uid)
            .execute(&pool)
            .await
            .unwrap();

        assert_eq!(
            request(&app, "/auth/session", &password_token, None)
                .await
                .0,
            StatusCode::FORBIDDEN
        );

        graph_mocks(&graph, tenant, group, object, student).await;

        let (status, inactive) = request(
            &app,
            "/auth/institutional/verify",
            &jwt,
            Some(json!({"microsoftAccessToken":"graph-token"})),
        )
        .await;

        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(inactive["error"]["code"], "account_inactive");

        let state: String =
            sqlx::query_scalar("SELECT status::text FROM app_user WHERE firebase_uid=$1")
                .bind(&uid)
                .fetch_one(&pool)
                .await
                .unwrap();

        assert_eq!(state, "inactive");

        graph.verify().await;
        graph.reset().await;
    }

    let uid = "mismatched-user";
    let jwt = token(uid, object);

    graph_mocks(&graph, tenant, group, Uuid::new_v4(), true).await;

    let (status, body) = request(
        &app,
        "/auth/institutional/verify",
        &jwt,
        Some(json!({"microsoftAccessToken":"graph-token"})),
    )
    .await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "identity_mismatch");

    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM institutional_verification WHERE user_id=(SELECT id FROM app_user WHERE firebase_uid=$1)")
            .bind(uid)
            .fetch_one(&pool)
            .await
            .unwrap();

    assert_eq!(count, 0);

    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM app_user WHERE firebase_uid=$1")
        .bind(uid)
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(users, 0);

    graph.verify().await;
    graph.reset().await;
    Mock::given(path("/v1.0/organization"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"value":[{"id":Uuid::new_v4()}]})),
        )
        .expect(1)
        .mount(&graph)
        .await;

    let (status, body) = request(
        &app,
        "/auth/institutional/verify",
        &jwt,
        Some(json!({"microsoftAccessToken":"graph-token"})),
    )
    .await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"]["code"], "unknown_institution");

    graph.verify().await;
    graph.reset().await;
    Mock::given(path("/v1.0/organization"))
        .respond_with(ResponseTemplate::new(503))
        .expect(1 + u64::from(http_config.max_retries))
        .mount(&graph)
        .await;

    let (status, body) = request(
        &app,
        "/auth/institutional/verify",
        &jwt,
        Some(json!({"microsoftAccessToken":"graph-token"})),
    )
    .await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"]["code"], "authentication_provider_unavailable");

    graph.verify().await;
    graph.reset().await;

    pool.close().await;

    let (status, body) = request(&app, "/protected", &jwt, None).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body["error"]["code"], "internal_server_error");
    assert_eq!(body["error"]["message"], "Erro interno do servidor");

    database.close().await;
}

/// O cadastro cria cópias locais dos cargos padrão e permite compor a gestão
/// com cargos personalizados. O autor pode ficar fora da gestão. Uma falha
/// ao gravar um integrante desfaz a criação e a autoria não autoriza homologar.
#[tokio::test]
async fn academic_center_creation_persists_the_initial_management() {
    let database = TestDatabase::new().await;
    let pool = &database.pool;
    let jwks = MockServer::start().await;
    let graph = MockServer::start().await;

    Mock::given(path("/keys"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("cache-control", "max-age=300")
                .set_body_raw(JWKS, "application/json"),
        )
        .expect(1)
        .mount(&jwks)
        .await;

    let http_config = HttpConfig::default_for_test();
    let repository = PgDatabase::new(pool.clone());
    let state = AppState::new(
        repository.clone(),
        test_support::local_identity_clients_with_config(
            PROJECT.into(),
            http_config.build_client().unwrap(),
            format!("{}/keys", jwks.uri()),
            format!("{}/v1.0", graph.uri()),
            http_config,
        )
        .unwrap(),
    );
    let news_authorization = state.news_authorization.clone();
    let authorization = state.authorization.clone();
    let app = backend::test_support::academic_center_router()
        .merge(backend::modules::news::api::news_routes())
        .merge(backend::modules::events::api::router())
        .merge(backend::modules::elections::api::protected_json_routes())
        .merge(backend::modules::governance::api::router())
        .with_state(state);

    let (tenant, group, institution, object) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    sqlx::query(
        "INSERT INTO institution (id, name, microsoft_tenant_id, microsoft_student_group_id)
         VALUES ($1, 'Instituição HTTP', $2, $3)",
    )
    .bind(institution)
    .bind(tenant)
    .bind(group)
    .execute(pool)
    .await
    .unwrap();

    graph_mocks(&graph, tenant, group, object, true).await;
    let jwt = token("academic-center-creator", object);
    let (status, provisioned) = request(
        &app,
        "/auth/institutional/verify",
        &jwt,
        Some(json!({"microsoftAccessToken": "graph-token"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{provisioned}");
    let creator = Uuid::parse_str(provisioned["user"]["id"].as_str().unwrap()).unwrap();
    let president = repository
        .provision("academic-center-president")
        .await
        .unwrap()
        .id();
    let president_object = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO institutional_verification (
            user_id, microsoft_object_id, institution_id, microsoft_tenant_id,
            microsoft_student_group_id, student_membership_confirmed, checked_at,
            expires_at, profile_name
        )
        SELECT $2, $3, institution_id, microsoft_tenant_id,
               microsoft_student_group_id, FALSE, checked_at, expires_at, profile_name
        FROM institutional_verification WHERE user_id = $1",
    )
    .bind(creator)
    .bind(president)
    .bind(president_object)
    .execute(pool)
    .await
    .unwrap();
    let president_jwt = token("academic-center-president", president_object);

    let director = repository
        .provision("academic-center-director")
        .await
        .unwrap()
        .id();
    let director_object = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO institutional_verification (
            user_id, microsoft_object_id, institution_id, microsoft_tenant_id,
            microsoft_student_group_id, student_membership_confirmed, checked_at,
            expires_at, profile_name
        )
        SELECT $2, $3, institution_id, microsoft_tenant_id,
               microsoft_student_group_id, FALSE, checked_at, expires_at, profile_name
        FROM institutional_verification WHERE user_id = $1",
    )
    .bind(creator)
    .bind(director)
    .bind(director_object)
    .execute(pool)
    .await
    .unwrap();
    let director_jwt = token("academic-center-director", director_object);

    let (status, options) = request(&app, "/academic-centers/creation-options", &jwt, None).await;
    assert_eq!(status, StatusCode::OK, "{options}");
    assert_eq!(options["courses"].as_array().unwrap().len(), 1);
    assert_eq!(options["courses"][0]["name"], "Curso");
    let course_id = Uuid::parse_str(options["courses"][0]["id"].as_str().unwrap()).unwrap();
    assert_eq!(options["templates"].as_array().unwrap().len(), 3);
    assert!(
        options["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["id"] == "approve_news")
    );

    for (token, nickname) in [
        (&jwt, "Criador HTTP"),
        (&president_jwt, "Presidente HTTP"),
        (&director_jwt, "Diretor HTTP"),
    ] {
        let (status, profile) = request(
            &app,
            "/users/me/profile",
            token,
            Some(json!({
                "nickname": nickname,
                "currentSemester": 4,
                "institutionEntrySemester": "2025.1"
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{profile}");
    }

    let (status, members) = request(
        &app,
        "/academic-centers/creation-members?search=presidente",
        &jwt,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{members}");
    assert_eq!(
        members,
        json!([{"id": president, "nickname": "Presidente HTTP"}])
    );

    let president_template = Uuid::from(RoleTemplateId::PRESIDENT);
    let registration = json!({
        "name": "Centro Acadêmico HTTP",
        "courseIds": [course_id, course_id],
        "initialMandate": {
            "startDate": "2025-01-01",
            "endDate": "2099-12-31"
        },
        "initialManagement": {"name": "Gestão Inicial HTTP", "roles": [
            {
                "definition": {"kind": "template", "templateId": president_template},
                "userIds": [president]
            },
            {
                "definition": {
                    "kind": "custom",
                    "name": "Diretor de Comunicação",
                    "permissions": ["approve_news"],
                    "maxMembers": 2
                },
                "userIds": [president, director]
            }
        ]}
    });

    let mut unknown_member = registration.clone();
    unknown_member["initialManagement"]["roles"][1]["userIds"] = json!([Uuid::new_v4()]);
    let (status, body) = request(&app, "/academic-centers", &jwt, Some(unknown_member)).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["error"]["code"], "initial_member_not_found");

    let other_institution = Uuid::new_v4();
    let other_tenant = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO institution (id, name, microsoft_tenant_id, microsoft_student_group_id)
         VALUES ($1, 'Outra instituição HTTP', $2, $3)",
    )
    .bind(other_institution)
    .bind(other_tenant)
    .bind(group)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE institutional_verification
         SET institution_id = $1, microsoft_tenant_id = $2 WHERE user_id = $3",
    )
    .bind(other_institution)
    .bind(other_tenant)
    .bind(director)
    .execute(pool)
    .await
    .unwrap();
    let (status, members) = request(
        &app,
        "/academic-centers/creation-members?search=diretor",
        &jwt,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{members}");
    assert_eq!(members, json!([]));
    let (status, body) = request(&app, "/academic-centers", &jwt, Some(registration.clone())).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["error"]["code"], "initial_member_not_found");
    sqlx::query(
        "UPDATE institutional_verification
         SET institution_id = $1, microsoft_tenant_id = $2 WHERE user_id = $3",
    )
    .bind(institution)
    .bind(tenant)
    .bind(director)
    .execute(pool)
    .await
    .unwrap();

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM academic_center")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(
        count, 0,
        "a falha ao vincular integrante deve desfazer o CA"
    );
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM academic_center_management")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(count, 0, "uma gestão sem mandato não deve ser persistida");

    let mut invalid_mandate = registration.clone();
    invalid_mandate["initialMandate"]["endDate"] = json!("2025-01-01");
    let (status, body) = request(&app, "/academic-centers", &jwt, Some(invalid_mandate)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "invalid_initial_mandate");

    let mut without_president = registration.clone();
    without_president["initialManagement"]["roles"][0]["userIds"] = json!([]);
    let (status, body) = request(&app, "/academic-centers", &jwt, Some(without_president)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "invalid_initial_management");

    let mut invalid_permissions = registration.clone();
    invalid_permissions["initialManagement"]["roles"][1]["definition"]["permissions"] =
        json!(["administer_platform"]);
    let (status, body) = request(&app, "/academic-centers", &jwt, Some(invalid_permissions)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "invalid_initial_management");

    for template in [
        RoleTemplateId::PRESIDENT,
        RoleTemplateId::VICE_PRESIDENT,
        RoleTemplateId::TREASURER,
    ] {
        let mut over_capacity = registration.clone();
        over_capacity["initialManagement"]["roles"].as_array_mut().unwrap().push(json!({
            "definition": {"kind": "template", "templateId": Uuid::from(template)},
            "userIds": if template == RoleTemplateId::PRESIDENT { vec![director] } else { vec![president, director] }
        }));
        let (status, error) = request(&app, "/academic-centers", &jwt, Some(over_capacity)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
        assert_eq!(error["error"]["code"], "invalid_initial_management");
    }
    for capacity in [0, 1] {
        let mut over_capacity = registration.clone();
        over_capacity["initialManagement"]["roles"][1]["definition"]["maxMembers"] =
            json!(capacity);
        let (status, error) = request(&app, "/academic-centers", &jwt, Some(over_capacity)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
        assert_eq!(error["error"]["code"], "invalid_initial_management");
    }

    let mut unavailable_course = registration.clone();
    unavailable_course["courseIds"] = json!([course_id, Uuid::new_v4()]);
    let (status, body) = request(&app, "/academic-centers", &jwt, Some(unavailable_course)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "courses_not_offered_by_institution");

    let (status, body) = request(&app, "/academic-centers", &jwt, Some(registration.clone())).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let center = Uuid::parse_str(body["id"].as_str().unwrap()).unwrap();
    let (status, mandate) = request(
        &app,
        &format!("/academic-centers/{center}/mandates/current"),
        &jwt,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{mandate}");
    assert_eq!(mandate["title"], "Gestão Inicial HTTP");
    assert_eq!(mandate["startDate"], "2025-01-01");
    assert_eq!(mandate["endDate"], "2099-12-31");
    let stored_name: String = sqlx::query_scalar(
        "SELECT g.name FROM academic_center_management g
         JOIN academic_center_mandate m ON m.management_id = g.id WHERE m.academic_center_id = $1",
    )
    .bind(center)
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(stored_name, "Gestão Inicial HTTP");
    assert!(
        mandate["members"].as_array().unwrap().iter().any(|member| {
            member["name"] == "Presidente HTTP" && member["role"] == "Presidente"
        })
    );
    let author: Uuid =
        sqlx::query_scalar("SELECT created_by_id FROM academic_center WHERE id = $1")
            .bind(center)
            .fetch_one(pool)
            .await
            .unwrap();
    assert_eq!(author, creator);
    assert!(
        authorization
            .list_active_roles(creator, center)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        !news_authorization
            .can_publish_news(creator, center)
            .await
            .unwrap()
    );
    assert!(
        news_authorization
            .can_publish_news(president, center)
            .await
            .unwrap()
    );

    let roles = authorization
        .list_active_roles(president, center)
        .await
        .unwrap();
    assert_eq!(roles.len(), 2);
    assert!(roles.iter().any(|role| {
        role.name == "Presidente" && role.is_mandatory && Uuid::from(role.id) != president_template
    }));
    assert!(
        roles
            .iter()
            .any(|role| role.name == "Diretor de Comunicação")
    );
    assert!(
        authorization
            .has_permission(director, center, &Permission::ApproveNews)
            .await
            .unwrap()
    );
    assert!(
        !authorization
            .has_permission(director, center, &Permission::ManageMembers)
            .await
            .unwrap()
    );
    let standard_roles: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM academic_center_role WHERE academic_center_id = $1 AND is_standard",
    )
    .bind(center)
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(standard_roles, 3);
    let linked_courses: Vec<String> = sqlx::query_scalar(
        "SELECT course_name FROM academic_center_course WHERE academic_center_id = $1",
    )
    .bind(center)
    .fetch_all(pool)
    .await
    .unwrap();
    assert_eq!(linked_courses, ["Curso"]);

    let (status, refused) = request(
        &app,
        "/news",
        &jwt,
        Some(json!({
            "ca_id": center,
            "title": "Assembleia",
            "body": "Tentativa de publicação direta sem permissão.",
            "publish_directly": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM news_article")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(count, 0);

    let (status, proposed) = request(
        &app,
        "/news",
        &jwt,
        Some(json!({
            "ca_id": center,
            "title": "Assembleia",
            "body": "Pauta da próxima assembleia.",
            "submit_for_review": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{proposed}");
    assert_eq!(proposed["status"], "pending_review");
    assert_eq!(proposed["author_id"], json!(creator));
    assert!(proposed["published_at"].is_null());

    let (status, published) = request(
        &app,
        "/news",
        &president_jwt,
        Some(json!({
            "ca_id": center,
            "title": "Assembleia homologada",
            "body": "Convocação oficial.",
            "publish_directly": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{published}");
    assert_eq!(published["status"], "published");
    assert!(published["published_at"].is_string());

    let mut target_registration = registration;
    target_registration["name"] = json!("Centro Acadêmico Destinatário");
    target_registration["acronym"] = json!("CAD");
    let (status, target) =
        request(&app, "/academic-centers", &jwt, Some(target_registration)).await;
    assert_eq!(status, StatusCode::CREATED, "{target}");
    let target = target["id"].as_str().unwrap();
    let finance_path = format!("/academic-centers/{center}/financial-entries");
    let entry = Uuid::new_v4();
    let document = crate::materials_fixtures::pdf(None);
    let boundary = "capp-financial-entry";
    let metadata = json!({
        "id": entry, "kind": "expense", "description": "Compra de papel",
        "amountCents": 35050
    });
    let mut multipart = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"metadata\"\r\n\r\n{metadata}\r\n\
         --{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"nota.pdf\"\r\n\
         Content-Type: application/pdf\r\n\r\n",
    )
    .into_bytes();
    multipart.extend_from_slice(&document);
    multipart.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    for (jwt, expected) in [
        (&jwt, StatusCode::FORBIDDEN),
        (&president_jwt, StatusCode::CREATED),
        (&president_jwt, StatusCode::CONFLICT),
    ] {
        let response = app
            .clone()
            .oneshot(
                Request::post(&finance_path)
                    .header("authorization", format!("Bearer {jwt}"))
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(multipart.clone()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), 65536).await.unwrap();
        assert_eq!(status, expected, "{}", String::from_utf8_lossy(&body));
    }
    let (_, finance) = request(&app, &finance_path, &jwt, None).await;
    assert_eq!(finance.as_array().unwrap().len(), 1);
    assert_eq!(finance[0]["amountCents"], 35050);
    let target_finance = format!("/academic-centers/{target}/financial-entries");
    let (_, finance) = request(&app, &target_finance, &jwt, None).await;
    assert_eq!(finance, json!([]));
    let response = app
        .clone()
        .oneshot(
            Request::get(format!("{finance_path}/{entry}/document"))
                .header("authorization", format!("Bearer {jwt}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "application/pdf");
    assert_eq!(
        to_bytes(response.into_body(), 65536)
            .await
            .unwrap()
            .as_ref(),
        &document
    );
    let share_path = format!("/news/{}/shares", published["id"].as_str().unwrap());
    let sharing = json!({"target_ca_id": target, "revision": published["revision"]});
    let (status, _) = request(&app, &share_path, &jwt, Some(sharing.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, body) = request(&app, &share_path, &president_jwt, Some(sharing)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let target_feed = format!("/news?ca_id={target}");
    let (_, feed) = request(&app, &target_feed, &jwt, None).await;
    assert_eq!(feed, json!([]));
    let pending_path = format!("/academic-centers/{target}/news-shares");
    let (status, pending) = request(&app, &pending_path, &president_jwt, None).await;
    assert_eq!(status, StatusCode::OK, "{pending}");
    let share = &pending[0];
    assert_eq!(share["title"], published["title"]);
    let decision = format!("{pending_path}/{}", share["id"].as_str().unwrap());
    let (status, body) = request(
        &app,
        &decision,
        &president_jwt,
        Some(json!({"revision": share["revision"], "approved": true})),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let (_, feed) = request(&app, &target_feed, &jwt, None).await;
    assert_eq!(feed[0]["id"], published["id"]);
    assert_eq!(feed[0]["ca_id"], json!(center));

    let event = json!({
        "academic_center_id": center,
        "author_id": president,
        "title": "Proposta de assembleia",
        "description": "Encontro proposto por estudante.",
        "location": "Auditório",
        "starts_at": "2098-06-01T10:00:00Z",
        "ends_at": "2098-06-01T12:00:00Z",
        "submit_for_review": true
    });
    let (status, proposal) = request(&app, "/api/v1/events", &jwt, Some(event.clone())).await;
    assert_eq!(status, StatusCode::CREATED, "{proposal}");
    assert_eq!(proposal["status"], "pending_review");
    assert_eq!(proposal["author_id"], json!(creator));
    let detail = format!(
        "/api/v1/events/{}?ca_id={center}",
        proposal["id"].as_str().unwrap()
    );
    let (status, _) = request(&app, &detail, &jwt, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let review = format!("/api/v1/events/{}/review", proposal["id"].as_str().unwrap());
    let decision = json!({"revision": proposal["revision"], "approved": true});
    let (status, _) = request(&app, &review, &jwt, Some(decision.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, reviewed) = request(&app, &review, &president_jwt, Some(decision)).await;
    assert_eq!(status, StatusCode::OK, "{reviewed}");
    assert_eq!(reviewed["status"], "published");
    let mut invalid_event = event;
    invalid_event["publish_directly"] = json!(true);
    let (status, _) = request(&app, "/api/v1/events", &jwt, Some(invalid_event)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let election_id = Uuid::new_v4();
    let election_path = format!("/academic-centers/{center}/elections");
    let designation = json!({
        "id": election_id,
        "commissionAccountId": director
    });
    let (status, denied) = request(&app, &election_path, &jwt, Some(designation.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{denied}");
    let mut invalid_designation = designation.clone();
    invalid_designation["commissionAccountId"] = json!(Uuid::new_v4());
    let (status, _) = request(
        &app,
        &election_path,
        &president_jwt,
        Some(invalid_designation),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, saved) = request(
        &app,
        &election_path,
        &president_jwt,
        Some(designation.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{saved}");
    let (status, _) = request(&app, &election_path, &president_jwt, Some(designation)).await;
    assert_eq!(status, StatusCode::CONFLICT);

    let setup_path = format!("/elections/{election_id}/setup");
    let setup = json!({
        "startsAt": "2098-06-01T10:00:00Z",
        "endsAt": "2098-06-01T17:00:00Z",
        "slateRegistrationEndsAt": "2098-05-31T10:00:00Z"
    });
    let (status, denied) = request_with_method(
        &app,
        "PUT",
        &setup_path,
        &president_jwt,
        Some(setup.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{denied}");
    let mut invalid_setup = setup.clone();
    invalid_setup["slateRegistrationEndsAt"] = setup["startsAt"].clone();
    let (status, _) =
        request_with_method(&app, "PUT", &setup_path, &director_jwt, Some(invalid_setup)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, saved) =
        request_with_method(&app, "PUT", &setup_path, &director_jwt, Some(setup)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{saved}");
    let (_, catalog) = request(&app, &election_path, &president_jwt, None).await;
    assert_eq!(catalog[0]["id"], json!(election_id));
    assert_eq!(catalog[0]["status"], "preparing");
    let president_role = roles.iter().find(|role| role.is_mandatory).unwrap().id;
    let slates_path = format!("/elections/{election_id}/slates");
    let (status, options) = request(&app, &slates_path, &jwt, None).await;
    assert_eq!(status, StatusCode::OK, "{options}");
    assert_eq!(options["canRegister"], true);
    assert_eq!(options["slates"], json!([]));
    let (_, catalog) = request(&app, &election_path, &jwt, None).await;
    assert_eq!(catalog[0]["id"], json!(election_id));

    let candidate = json!({
        "name": "Aurora",
        "members": [{"roleId": president_role, "accountId": creator}]
    });
    let (status, saved) = request(&app, &slates_path, &jwt, Some(candidate.clone())).await;
    assert_eq!(status, StatusCode::CREATED, "{saved}");
    let (status, duplicate) = request(&app, &slates_path, &jwt, Some(candidate)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{duplicate}");
    let (_, options) = request(&app, &slates_path, &jwt, None).await;
    assert_eq!(options["canRegister"], false);
    assert_eq!(options["slates"][0]["name"], "Aurora");
    assert_eq!(options["slates"][0]["representative"], true);
    let authorities: Vec<(String, Uuid)> = sqlx::query_as(
        "SELECT role, account_id FROM election_authority WHERE election_id = $1 ORDER BY role",
    )
    .bind(election_id)
    .fetch_all(pool)
    .await
    .unwrap();
    assert_eq!(
        authorities,
        [("commission".into(), director), ("slate".into(), creator)]
    );

    let management_options = format!("/academic-centers/{center}/mandates/management-options");
    let (status, options) = request(&app, &management_options, &president_jwt, None).await;
    assert_eq!(status, StatusCode::OK, "{options}");
    assert_eq!(options["canManage"], true);
    assert_eq!(options["canTransition"], true);
    assert!(
        options["roles"]
            .as_array()
            .unwrap()
            .iter()
            .any(|role| { role["id"] == json!(president_role) && role["required"] == true })
    );
    let (status, options) = request(&app, &management_options, &jwt, None).await;
    assert_eq!(status, StatusCode::OK, "{options}");
    assert_eq!(
        options,
        json!({"canManage": false, "canTransition": false, "roles": []})
    );
    let role_path = format!("/academic-centers/{center}/roles");
    let role = json!({"name": "Comunicação", "maxMembers": 2, "permissions": ["news:share"]});
    let (status, _) = request(&app, &role_path, &jwt, Some(role.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, body) = request(&app, &role_path, &president_jwt, Some(role.clone())).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let (status, body) = request(&app, &role_path, &president_jwt, Some(role)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    let (_, options) = request(&app, &management_options, &president_jwt, None).await;
    let new_role = options["roles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|role| role["name"] == "Comunicação")
        .unwrap();
    assert_eq!(new_role["maxMembers"], 2);
    assert_eq!(new_role["custom"], true);
    let occupied_role: Uuid = roles
        .iter()
        .find(|role| role.name == "Diretor de Comunicação")
        .unwrap()
        .id
        .into();
    for (capacity, expected) in [(1, StatusCode::CONFLICT), (3, StatusCode::NO_CONTENT)] {
        let response = app
            .clone()
            .oneshot(
                Request::patch(format!("{role_path}/{occupied_role}"))
                    .header("authorization", format!("Bearer {president_jwt}"))
                    .header("content-type", "application/json")
                    .body(Body::from(json!({"maxMembers": capacity}).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), expected);
    }
    let (_, updated_options) = request(&app, &management_options, &president_jwt, None).await;
    assert!(
        updated_options["roles"]
            .as_array()
            .unwrap()
            .iter()
            .any(|role| { role["id"] == json!(occupied_role) && role["maxMembers"] == 3 })
    );
    for (id, expected) in [
        (Uuid::from(president_role).to_string(), StatusCode::CONFLICT),
        (
            new_role["id"].as_str().unwrap().to_owned(),
            StatusCode::NO_CONTENT,
        ),
    ] {
        let response = app
            .clone()
            .oneshot(
                Request::delete(format!("{role_path}/{id}"))
                    .header("authorization", format!("Bearer {president_jwt}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), expected);
    }
    let president_assignment = mandate["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|member| member["role"] == "Presidente")
        .unwrap()["id"]
        .as_str()
        .unwrap();
    let mandate_id = mandate["id"].as_str().unwrap();
    let (status, refused) = request(
        &app,
        &format!("/academic-centers/{center}/mandates/{mandate_id}/members/{president_assignment}/disaffiliate"),
        &president_jwt,
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["error"]["code"], "last_management_administrator");

    let transition = format!("/academic-centers/{center}/mandates/transition");
    let mut successor = json!({
        "startDate": "2026-12-01",
        "endDate": "2027-11-30",
    });
    let (status, declined) =
        request(&app, &transition, &president_jwt, Some(successor.clone())).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{declined}");
    assert_eq!(declined["error"]["code"], "invalid_successor_management");
    let (status, still_current) = request(
        &app,
        &format!("/academic-centers/{center}/mandates/current"),
        &jwt,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{still_current}");
    assert_eq!(still_current["id"], mandate["id"]);

    successor["assignments"] = json!([{"userId": director, "roleId": president_role}]);
    let (status, new_mandate) = request(&app, &transition, &president_jwt, Some(successor)).await;
    assert_eq!(status, StatusCode::CREATED, "{new_mandate}");
    assert_eq!(new_mandate["members"][0]["userId"], json!(director));
    assert_eq!(new_mandate["members"][0]["role"], "Presidente");
    assert!(
        !news_authorization
            .can_publish_news(president, center)
            .await
            .unwrap()
    );
    assert!(
        news_authorization
            .can_publish_news(director, center)
            .await
            .unwrap()
    );
    let (status, historical) = request(
        &app,
        &format!("/academic-centers/{center}/mandates/{mandate_id}"),
        &jwt,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{historical}");
    assert_eq!(historical["status"], "concluded");
    assert_eq!(historical["members"], mandate["members"]);

    // Dois registros concorrentes disputam uma vaga de vice-presidente.
    let appoint_vice = |account_id| async move {
        sqlx::query(
            "INSERT INTO academic_center_role_assignment
                 (id, management_id, user_id, academic_center_id, role_id, member_name,
                  role_name, is_active, assigned_at)
             SELECT gen_random_uuid(), m.management_id, $2, $1, r.id, 'Integrante',
                    r.name, true, now()
             FROM academic_center_mandate m
             JOIN academic_center_role r ON r.academic_center_id = m.academic_center_id
             WHERE m.academic_center_id = $1 AND m.status = 'active' AND r.name = 'Vice-Presidente'",
        )
        .bind(center)
        .bind(account_id)
        .execute(pool)
        .await
    };
    let (first, second) = tokio::join!(appoint_vice(president), appoint_vice(director));
    let rejected = match (first, second) {
        (Ok(inserted), Err(rejected)) | (Err(rejected), Ok(inserted)) => {
            assert_eq!(inserted.rows_affected(), 1);
            rejected
        }
        other => panic!("apenas uma indicação deveria preencher a única vaga: {other:?}"),
    };
    assert_eq!(
        rejected
            .as_database_error()
            .and_then(|error| error.constraint()),
        Some("management_role_capacity")
    );

    database.close().await;
}
