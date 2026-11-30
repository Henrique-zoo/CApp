//! Fluxos HTTP da configuração do programa de apadrinhamento (§ 9.4).
//!
//! Exercitam as rotas reais de `mentorship::api::protected_routes` com o extrator
//! de conta real, PostgreSQL real e um JWKS local, sem Firebase, Graph ou App Check.
//! Cobrem o ciclo criar → ler → reconfigurar → abrir → encerrar, o envelope de
//! erro de cada recusa e a leitura sem nenhum efeito colateral em recusas.
//! Execute `cargo test --test integration --features test-support http::mentorship::`.

use crate::support::TestDatabase;
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use backend::{
    api::state::AppState, infrastructure::database::PgDatabase,
    modules::mentorship::api::protected_routes, test_support::local_identity_clients,
};
use chrono::Utc;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

const PROJECT: &str = "http-mentorship-tests";

const KEY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/jwt/test-only-rsa-private.pem"
));

const JWKS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/jwt/jwks.json"
));

/// Token RS256 local para a conta `uid`, aceito pelo verificador com o JWKS de teste.
fn token(uid: &str) -> String {
    let now = Utc::now().timestamp();
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some("test-kid".into());

    encode(
        &header,
        &json!({
            "sub": uid,
            "aud": PROJECT,
            "iss": format!("https://securetoken.google.com/{PROJECT}"),
            "iat": now - 60,
            "auth_time": now - 120,
            "exp": now + 3600,
            "email": "institucional@example.test",
            "firebase": {
                "sign_in_provider": "microsoft.com",
                "identities": {"microsoft.com": [Uuid::new_v4()]},
            },
        }),
        &EncodingKey::from_rsa_pem(KEY.as_bytes()).unwrap(),
    )
    .unwrap()
}

/// Conta interna e o token que a identifica; devolve `(user_id, jwt)`.
async fn new_account(pool: &PgPool) -> (Uuid, String) {
    let id = Uuid::new_v4();
    let uid = id.to_string();
    sqlx::query("INSERT INTO app_user (id, firebase_uid) VALUES ($1, $2)")
        .bind(id)
        .bind(&uid)
        .execute(pool)
        .await
        .expect("should insert app user");
    (id, token(&uid))
}

/// CA criado por `created_by`, dentro de uma instituição própria.
async fn new_ca(pool: &PgPool, created_by: Uuid) -> Uuid {
    let institution_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO institution (id, name, microsoft_tenant_id, microsoft_student_group_id) \
         VALUES ($1, 'Instituição HTTP de apadrinhamento', $2, $3)",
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
         VALUES ($1, $2, $3, 'CA HTTP')",
    )
    .bind(ca_id)
    .bind(institution_id)
    .bind(created_by)
    .execute(pool)
    .await
    .expect("should insert academic center");
    ca_id
}

/// Configuração válida; os testes alteram campos pontuais.
fn config() -> Value {
    json!({
        "name": "Apadrinhamento 2026.1",
        "matchingStrategy": "manual",
        "mentorsPerMentee": 2,
        "allowOtherCourses": true,
        "startsAt": "2026-03-01T12:00:00Z",
        "endsAt": "2026-07-01T12:00:00Z",
    })
}

/// Resposta já interpretada: status, cabeçalhos relevantes e corpo JSON (ou `null`).
struct Reply {
    status: StatusCode,
    cache_control: Option<String>,
    location: Option<String>,
    body: Value,
}

/// Envia uma requisição em memória ao router, sem servidor HTTP.
async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    jwt: Option<&str>,
    body: Option<Body>,
    content_type: Option<&str>,
) -> Reply {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(jwt) = jwt {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {jwt}"));
    }
    if let Some(content_type) = content_type {
        builder = builder.header(header::CONTENT_TYPE, content_type);
    }
    let response = app
        .clone()
        .oneshot(builder.body(body.unwrap_or_else(Body::empty)).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let text = |name| {
        response
            .headers()
            .get(name)
            .map(|value| value.to_str().unwrap().to_owned())
    };
    let cache_control = text(header::CACHE_CONTROL);
    let location = text(header::LOCATION);
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();

    Reply {
        status,
        cache_control,
        location,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

/// Requisição com corpo JSON.
async fn json_request(app: &Router, method: &str, uri: &str, jwt: &str, body: Value) -> Reply {
    send(
        app,
        method,
        uri,
        Some(jwt),
        Some(Body::from(body.to_string())),
        Some("application/json"),
    )
    .await
}

/// Requisição sem corpo.
async fn plain_request(app: &Router, method: &str, uri: &str, jwt: &str) -> Reply {
    send(app, method, uri, Some(jwt), None, None).await
}

fn assert_error(reply: &Reply, status: StatusCode, code: &str) {
    assert_eq!(reply.status, status, "{}", reply.body);
    assert_eq!(reply.body["error"]["code"], code, "{}", reply.body);
}

/// Quantos programas existem; recusas não podem criar nem remover nenhum.
async fn program_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM mentorship_program")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Sobe o router real do apadrinhamento sobre o banco do teste.
async fn app(pool: &PgPool, jwks: &MockServer) -> Router {
    Mock::given(path("/keys"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("cache-control", "max-age=300")
                .set_body_raw(JWKS, "application/json"),
        )
        .mount(jwks)
        .await;

    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let clients = local_identity_clients(
        PROJECT.into(),
        http,
        format!("{}/keys", jwks.uri()),
        // O apadrinhamento não consulta o Graph; a URL nunca é acessada.
        "http://127.0.0.1:9/v1.0".into(),
    )
    .unwrap();

    protected_routes().with_state(AppState::new(PgDatabase::new(pool.clone()), clients))
}

#[tokio::test]
async fn should_run_the_configuration_lifecycle_over_http() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;

    let created = json_request(
        &app,
        "POST",
        &format!("/ca/{ca_id}/mentorship/programs"),
        &jwt,
        config(),
    )
    .await;

    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(created.cache_control.as_deref(), Some("no-store"));
    let program_id = created.body["id"].as_str().unwrap().to_owned();
    assert_eq!(
        created.location.as_deref(),
        Some(format!("/mentorship/programs/{program_id}/configuration").as_str())
    );
    assert_eq!(created.body["caId"], ca_id.to_string());
    assert_eq!(created.body["createdById"], owner.to_string());
    assert_eq!(created.body["status"], "draft");
    assert_eq!(created.body["matchingStrategy"], "manual");
    assert_eq!(created.body["mentorsPerMentee"], 2);
    assert_eq!(created.body["allowOtherCourses"], true);
    assert_eq!(created.body["enabledStrategies"], json!(["manual"]));

    let uri = format!("/mentorship/programs/{program_id}/configuration");
    let read = plain_request(&app, "GET", &uri, &jwt).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.body);
    assert_eq!(read.cache_control.as_deref(), Some("no-store"));
    assert_eq!(read.body, created.body);

    let configured = json_request(
        &app,
        "PUT",
        &uri,
        &jwt,
        json!({
            "name": "Apadrinhamento 2026.1",
            "matchingStrategy": "manual",
            "mentorsPerMentee": 1,
            "allowOtherCourses": false,
            "startsAt": "2026-03-01T12:00:00Z",
        }),
    )
    .await;

    assert_eq!(configured.status, StatusCode::OK, "{}", configured.body);
    assert_eq!(configured.cache_control.as_deref(), Some("no-store"));
    assert_eq!(configured.body["program"]["mentorsPerMentee"], 1);
    assert_eq!(configured.body["program"]["allowOtherCourses"], false);
    // PUT substitui tudo: `endsAt` ausente remove o término anterior.
    assert_eq!(configured.body["program"]["endsAt"], Value::Null);
    assert_eq!(configured.body["effect"]["previousMentorsPerMentee"], 2);
    assert_eq!(configured.body["effect"]["mentorsPerMenteeReduced"], true);
    assert_eq!(configured.body["effect"]["otherCoursesDisabled"], true);
    assert_eq!(configured.body["effect"]["strategyChanged"], false);

    let reread = plain_request(&app, "GET", &uri, &jwt).await;
    assert_eq!(reread.body, configured.body["program"]);

    let opened = plain_request(
        &app,
        "POST",
        &format!("/mentorship/programs/{program_id}/open"),
        &jwt,
    )
    .await;
    assert_eq!(opened.status, StatusCode::OK, "{}", opened.body);
    assert_eq!(opened.body["status"], "open");

    let reopened = plain_request(
        &app,
        "POST",
        &format!("/mentorship/programs/{program_id}/open"),
        &jwt,
    )
    .await;
    assert_error(&reopened, StatusCode::CONFLICT, "invalid_program_state");

    let closed = plain_request(
        &app,
        "POST",
        &format!("/mentorship/programs/{program_id}/close"),
        &jwt,
    )
    .await;
    assert_eq!(closed.status, StatusCode::OK, "{}", closed.body);
    assert_eq!(closed.body["status"], "closed");

    let reconfigured = json_request(&app, "PUT", &uri, &jwt, config()).await;
    assert_error(&reconfigured, StatusCode::CONFLICT, "invalid_program_state");

    let stored: String =
        sqlx::query_scalar("SELECT status::text FROM mentorship_program WHERE id = $1")
            .bind(Uuid::parse_str(&program_id).unwrap())
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(stored, "closed");

    db.close().await;
}

#[tokio::test]
async fn should_refuse_without_a_valid_credential() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, _) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let program = Uuid::new_v4();

    let routes = [
        ("POST", format!("/ca/{ca_id}/mentorship/programs")),
        (
            "GET",
            format!("/mentorship/programs/{program}/configuration"),
        ),
        (
            "PUT",
            format!("/mentorship/programs/{program}/configuration"),
        ),
        ("POST", format!("/mentorship/programs/{program}/open")),
        ("POST", format!("/mentorship/programs/{program}/close")),
    ];
    for (method, uri) in routes {
        let anonymous = send(
            &app,
            method,
            &uri,
            None,
            Some(Body::from(config().to_string())),
            Some("application/json"),
        )
        .await;
        assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED, "{method} {uri}");

        let forged = json_request(&app, method, &uri, "nao.e.um.jwt", config()).await;
        assert_eq!(forged.status, StatusCode::UNAUTHORIZED, "{method} {uri}");
    }

    // Conta autenticada, porém nunca provisionada no sistema.
    let stranger = token(&Uuid::new_v4().to_string());
    let unprovisioned = json_request(
        &app,
        "POST",
        &format!("/ca/{ca_id}/mentorship/programs"),
        &stranger,
        config(),
    )
    .await;
    assert!(
        unprovisioned.status.is_client_error(),
        "{}",
        unprovisioned.body
    );
    assert_ne!(unprovisioned.status, StatusCode::CREATED);
    assert_eq!(program_count(&db.pool).await, 0);

    db.close().await;
}

#[tokio::test]
async fn should_refuse_actors_without_permission_and_leave_no_trace() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let (_, stranger_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;

    let denied_create = json_request(
        &app,
        "POST",
        &format!("/ca/{ca_id}/mentorship/programs"),
        &stranger_jwt,
        config(),
    )
    .await;
    assert_error(
        &denied_create,
        StatusCode::FORBIDDEN,
        "mentorship_forbidden",
    );
    assert_eq!(program_count(&db.pool).await, 0);

    // Um CA inexistente não revela que não existe: a autorização recusa antes.
    let unknown_ca = json_request(
        &app,
        "POST",
        &format!("/ca/{}/mentorship/programs", Uuid::new_v4()),
        &owner_jwt,
        config(),
    )
    .await;
    assert_error(&unknown_ca, StatusCode::FORBIDDEN, "mentorship_forbidden");

    let created = json_request(
        &app,
        "POST",
        &format!("/ca/{ca_id}/mentorship/programs"),
        &owner_jwt,
        config(),
    )
    .await;
    let program_id = created.body["id"].as_str().unwrap();
    let uri = format!("/mentorship/programs/{program_id}/configuration");

    // Quem não criou este CA não administra o programa, mesmo gerindo outro CA.
    let (rival, rival_jwt) = new_account(&db.pool).await;
    new_ca(&db.pool, rival).await;

    for jwt in [&stranger_jwt, &rival_jwt] {
        let read = plain_request(&app, "GET", &uri, jwt).await;
        assert_error(&read, StatusCode::FORBIDDEN, "mentorship_forbidden");

        let put = json_request(
            &app,
            "PUT",
            &uri,
            jwt,
            json!({"name":"Invasão","matchingStrategy":"manual","mentorsPerMentee":9,
                   "allowOtherCourses":false,"startsAt":"2026-03-01T12:00:00Z"}),
        )
        .await;
        assert_error(&put, StatusCode::FORBIDDEN, "mentorship_forbidden");

        for action in ["open", "close"] {
            let reply = plain_request(
                &app,
                "POST",
                &format!("/mentorship/programs/{program_id}/{action}"),
                jwt,
            )
            .await;
            assert_error(&reply, StatusCode::FORBIDDEN, "mentorship_forbidden");
        }
    }

    // Nada mudou: o programa continua como o gestor o criou.
    let unchanged = plain_request(&app, "GET", &uri, &owner_jwt).await;
    assert_eq!(unchanged.body, created.body);
    assert_eq!(program_count(&db.pool).await, 1);

    db.close().await;
}

#[tokio::test]
async fn should_report_unknown_programs_as_not_found() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (_, jwt) = new_account(&db.pool).await;
    let missing = Uuid::new_v4();

    for (method, uri, body) in [
        (
            "GET",
            format!("/mentorship/programs/{missing}/configuration"),
            None,
        ),
        (
            "PUT",
            format!("/mentorship/programs/{missing}/configuration"),
            Some(config()),
        ),
        ("POST", format!("/mentorship/programs/{missing}/open"), None),
        (
            "POST",
            format!("/mentorship/programs/{missing}/close"),
            None,
        ),
    ] {
        let reply = match body {
            Some(body) => json_request(&app, method, &uri, &jwt, body).await,
            None => plain_request(&app, method, &uri, &jwt).await,
        };
        assert_error(&reply, StatusCode::NOT_FOUND, "mentorship_not_found");
    }

    db.close().await;
}

#[tokio::test]
async fn should_refuse_invalid_and_unavailable_configurations_without_writing() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let create_uri = format!("/ca/{ca_id}/mentorship/programs");

    let invalid_bodies = [
        ("zero mentors", json!({"mentorsPerMentee": 0})),
        ("negative mentors", json!({"mentorsPerMentee": -3})),
        ("mentors out of i32", json!({"mentorsPerMentee": i64::MAX})),
        ("mentors as text", json!({"mentorsPerMentee": "2"})),
        ("blank name", json!({"name": "   "})),
        ("unknown strategy", json!({"matchingStrategy": "quantum"})),
        (
            "end before start",
            json!({"startsAt": "2026-08-01T12:00:00Z", "endsAt": "2026-07-01T12:00:00Z"}),
        ),
        ("malformed date", json!({"startsAt": "ontem"})),
        ("unknown field", json!({"extra": true})),
    ];
    for (label, patch) in invalid_bodies {
        let mut body = config();
        for (key, value) in patch.as_object().unwrap() {
            body[key] = value.clone();
        }
        let reply = json_request(&app, "POST", &create_uri, &jwt, body).await;
        assert_error(
            &reply,
            StatusCode::BAD_REQUEST,
            "invalid_program_configuration",
        );
        assert!(reply.body["error"]["message"].is_string(), "{label}");
    }

    let mut missing_field = config();
    missing_field
        .as_object_mut()
        .unwrap()
        .remove("allowOtherCourses");
    let reply = json_request(&app, "POST", &create_uri, &jwt, missing_field).await;
    assert_error(
        &reply,
        StatusCode::BAD_REQUEST,
        "invalid_program_configuration",
    );

    let not_json = send(
        &app,
        "POST",
        &create_uri,
        Some(&jwt),
        Some(Body::from("{ isto não é json")),
        Some("application/json"),
    )
    .await;
    assert_error(
        &not_json,
        StatusCode::BAD_REQUEST,
        "invalid_program_configuration",
    );

    let wrong_media_type = send(
        &app,
        "POST",
        &create_uri,
        Some(&jwt),
        Some(Body::from(config().to_string())),
        Some("text/plain"),
    )
    .await;
    assert_error(
        &wrong_media_type,
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "unsupported_media_type",
    );

    let oversized = json_request(
        &app,
        "POST",
        &create_uri,
        &jwt,
        json!({"name": "x".repeat(20 * 1024)}),
    )
    .await;
    assert_eq!(oversized.status, StatusCode::PAYLOAD_TOO_LARGE);

    for strategy in ["criteria", "secrets", "neural"] {
        let mut body = config();
        body["matchingStrategy"] = json!(strategy);
        let reply = json_request(&app, "POST", &create_uri, &jwt, body).await;
        assert_error(
            &reply,
            StatusCode::UNPROCESSABLE_ENTITY,
            "matching_strategy_unavailable",
        );
        assert_eq!(reply.body["error"]["details"]["strategy"], strategy);
    }
    assert_eq!(program_count(&db.pool).await, 0);

    // As mesmas recusas valem ao reconfigurar, sem alterar o programa existente.
    let created = json_request(&app, "POST", &create_uri, &jwt, config()).await;
    let program_id = created.body["id"].as_str().unwrap();
    let uri = format!("/mentorship/programs/{program_id}/configuration");

    let mut zero = config();
    zero["mentorsPerMentee"] = json!(0);
    let reply = json_request(&app, "PUT", &uri, &jwt, zero).await;
    assert_error(
        &reply,
        StatusCode::BAD_REQUEST,
        "invalid_program_configuration",
    );

    let mut neural = config();
    neural["matchingStrategy"] = json!("neural");
    let reply = json_request(&app, "PUT", &uri, &jwt, neural).await;
    assert_error(
        &reply,
        StatusCode::UNPROCESSABLE_ENTITY,
        "matching_strategy_unavailable",
    );

    let unchanged = plain_request(&app, "GET", &uri, &jwt).await;
    assert_eq!(unchanged.body, created.body);
    assert_eq!(program_count(&db.pool).await, 1);

    db.close().await;
}

#[tokio::test]
async fn should_refuse_closing_a_program_that_was_never_opened() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let created = json_request(
        &app,
        "POST",
        &format!("/ca/{ca_id}/mentorship/programs"),
        &jwt,
        config(),
    )
    .await;
    let program_id = created.body["id"].as_str().unwrap();

    let closed = plain_request(
        &app,
        "POST",
        &format!("/mentorship/programs/{program_id}/close"),
        &jwt,
    )
    .await;

    assert_error(&closed, StatusCode::CONFLICT, "invalid_program_state");
    let read = plain_request(
        &app,
        "GET",
        &format!("/mentorship/programs/{program_id}/configuration"),
        &jwt,
    )
    .await;
    assert_eq!(read.body["status"], "draft");

    db.close().await;
}
