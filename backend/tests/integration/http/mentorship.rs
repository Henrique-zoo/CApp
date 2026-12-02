//! Fluxos HTTP da configuração do programa de apadrinhamento (§ 9.4), da inscrição
//! e do gerenciamento de participantes (§ 9.1) e do pareamento manual (§ 9.2).
//!
//! Exercitam as rotas reais de `mentorship::api::protected_routes` com o extrator
//! de conta real, PostgreSQL real e um JWKS local, sem Firebase, Graph ou App Check.
//! Cobrem o ciclo criar → ler → reconfigurar → abrir → encerrar, o envelope de
//! erro de cada recusa e a leitura sem nenhum efeito colateral em recusas. A inscrição
//! cobre o ciclo inscrever → consultar → sair → listar → remover, a elegibilidade
//! (verificação estudantil e curso do veterano), os programas que não aceitam
//! inscrição e a restrição de listagem e remoção ao gestor. O pareamento manual
//! (§ 9.2) cobre o ciclo confirmar → listar com filtro, cada recusa (400, 401, 403,
//! 404, 409 e 422, com `details.reason`) sem gravar vínculo e a restrição ao gestor.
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

// --- Inscrição e gerenciamento de participantes (§ 9.1) -----------------------------

/// Configuração vigente agora: começou em março de 2026 e não tem término.
fn open_ended_config(allow_other_courses: bool) -> Value {
    let mut body = config();
    body["allowOtherCourses"] = json!(allow_other_courses);
    body.as_object_mut().unwrap().remove("endsAt");
    body
}

/// CA passa a representar `course`.
async fn represent_course(pool: &PgPool, ca_id: Uuid, course: &str) {
    sqlx::query(
        "INSERT INTO academic_center_course (academic_center_id, course_name) VALUES ($1, $2)",
    )
    .bind(ca_id)
    .bind(course)
    .execute(pool)
    .await
    .expect("should insert academic center course");
}

/// Conta com verificação estudantil válida no curso, perante a instituição do CA.
async fn verified_account(pool: &PgPool, ca_id: Uuid, course: &str) -> (Uuid, String) {
    let (id, jwt) = new_account(pool).await;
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
    .bind(id)
    .bind(ca_id)
    .bind(course)
    .execute(pool)
    .await
    .expect("should insert institutional verification");
    (id, jwt)
}

/// Cria o programa pelo gestor via HTTP e devolve o seu identificador.
async fn create_program(app: &Router, jwt: &str, ca_id: Uuid, body: Value) -> String {
    let created = json_request(
        app,
        "POST",
        &format!("/ca/{ca_id}/mentorship/programs"),
        jwt,
        body,
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    created.body["id"].as_str().unwrap().to_owned()
}

async fn transition(app: &Router, jwt: &str, program_id: &str, action: &str) {
    let reply = plain_request(
        app,
        "POST",
        &format!("/mentorship/programs/{program_id}/{action}"),
        jwt,
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
}

/// Programa criado e aberto pelo gestor.
async fn open_program(app: &Router, jwt: &str, ca_id: Uuid, body: Value) -> String {
    let program_id = create_program(app, jwt, ca_id, body).await;
    transition(app, jwt, &program_id, "open").await;
    program_id
}

fn enroll_uri(program_id: &str) -> String {
    format!("/mentorship/programs/{program_id}/participants")
}

fn own_uri(program_id: &str) -> String {
    format!("/mentorship/programs/{program_id}/participants/me")
}

async fn enroll_as(app: &Router, jwt: &str, program_id: &str, role: &str) -> Reply {
    json_request(
        app,
        "POST",
        &enroll_uri(program_id),
        jwt,
        json!({ "role": role }),
    )
    .await
}

/// Quantas inscrições existem; recusas não podem gravar nenhuma.
async fn participant_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM mentorship_participant")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn should_run_the_enrollment_lifecycle_over_http() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    represent_course(&db.pool, ca_id, "Ciência da Computação").await;
    let program_id = open_program(&app, &owner_jwt, ca_id, open_ended_config(false)).await;
    // Rascunho e encerrado não aparecem na lista de programas abertos.
    create_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let closed = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    transition(&app, &owner_jwt, &closed, "close").await;

    let (mentee, mentee_jwt) = verified_account(&db.pool, ca_id, "Medicina").await;
    let (mentor, mentor_jwt) = verified_account(&db.pool, ca_id, "Ciência da Computação").await;

    let open_uri = format!("/ca/{ca_id}/mentorship/programs/open");
    let open = plain_request(&app, "GET", &open_uri, &mentee_jwt).await;
    assert_eq!(open.status, StatusCode::OK, "{}", open.body);
    assert_eq!(open.cache_control.as_deref(), Some("no-store"));
    let programs = open.body["programs"].as_array().unwrap();
    assert_eq!(programs.len(), 1, "{}", open.body);
    assert_eq!(programs[0]["id"], program_id);
    assert_eq!(programs[0]["caId"], ca_id.to_string());
    assert_eq!(programs[0]["name"], "Apadrinhamento 2026.1");
    assert_eq!(programs[0]["mentorsPerMentee"], 2);
    assert_eq!(programs[0]["allowOtherCourses"], false);
    assert_eq!(programs[0]["endsAt"], Value::Null);
    // O estudante não vê dados de gestão.
    assert!(programs[0].get("createdById").is_none());
    assert!(programs[0].get("enabledStrategies").is_none());

    let absent = plain_request(&app, "GET", &own_uri(&program_id), &mentee_jwt).await;
    assert_error(&absent, StatusCode::NOT_FOUND, "participant_not_found");

    let enrolled = enroll_as(&app, &mentee_jwt, &program_id, "calouro").await;
    assert_eq!(enrolled.status, StatusCode::CREATED, "{}", enrolled.body);
    assert_eq!(enrolled.cache_control.as_deref(), Some("no-store"));
    assert_eq!(
        enrolled.location.as_deref(),
        Some(own_uri(&program_id).as_str())
    );
    assert_eq!(enrolled.body["programId"], program_id);
    assert_eq!(enrolled.body["userId"], mentee.to_string());
    assert_eq!(enrolled.body["role"], "calouro");
    assert_eq!(enrolled.body["status"], "active");
    assert_eq!(enrolled.body["includeOtherCoursesInQuiz"], false);
    assert_eq!(enrolled.body["leftAt"], Value::Null);
    assert!(enrolled.body["joinedAt"].is_string());
    assert!(enrolled.body.get("enrollmentId").is_none());

    let own = plain_request(&app, "GET", &own_uri(&program_id), &mentee_jwt).await;
    assert_eq!(own.status, StatusCode::OK, "{}", own.body);
    assert_eq!(own.cache_control.as_deref(), Some("no-store"));
    assert_eq!(own.body, enrolled.body);

    let mentor_enrolled = enroll_as(&app, &mentor_jwt, &program_id, "veterano").await;
    assert_eq!(
        mentor_enrolled.status,
        StatusCode::CREATED,
        "{}",
        mentor_enrolled.body
    );
    assert_eq!(mentor_enrolled.body["role"], "veterano");
    let mentor_participant = mentor_enrolled.body["id"].as_str().unwrap().to_owned();

    // O gestor lista com nome de exibição e curso, e filtra por papel e situação.
    sqlx::query("UPDATE app_user SET nickname = 'Calouro Apelido' WHERE id = $1")
        .bind(mentee)
        .execute(&db.pool)
        .await
        .unwrap();
    let list_uri = enroll_uri(&program_id);
    let listed = plain_request(&app, "GET", &list_uri, &owner_jwt).await;
    assert_eq!(listed.status, StatusCode::OK, "{}", listed.body);
    assert_eq!(listed.cache_control.as_deref(), Some("no-store"));
    let rows = listed.body["participants"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{}", listed.body);
    let mentee_row = rows
        .iter()
        .find(|r| r["userId"] == mentee.to_string())
        .unwrap();
    assert_eq!(mentee_row["id"], enrolled.body["id"]);
    assert_eq!(mentee_row["displayName"], "Calouro Apelido");
    assert_eq!(mentee_row["courseName"], "Medicina");
    assert_eq!(mentee_row["role"], "calouro");
    let mentor_row = rows
        .iter()
        .find(|r| r["userId"] == mentor.to_string())
        .unwrap();
    assert_eq!(mentor_row["courseName"], "Ciência da Computação");

    for (query, expected) in [
        ("?role=veterano", 1),
        ("?role=calouro", 1),
        ("?status=active", 2),
        ("?status=inactive", 0),
        ("?role=calouro&status=inactive", 0),
        ("?role=veterano&status=active", 1),
    ] {
        let reply = plain_request(&app, "GET", &format!("{list_uri}{query}"), &owner_jwt).await;
        assert_eq!(reply.status, StatusCode::OK, "{query}: {}", reply.body);
        assert_eq!(
            reply.body["participants"].as_array().unwrap().len(),
            expected,
            "{query}"
        );
    }

    // O calouro sai: a inscrição permanece como histórico.
    let left = plain_request(&app, "DELETE", &own_uri(&program_id), &mentee_jwt).await;
    assert_eq!(left.status, StatusCode::OK, "{}", left.body);
    assert_eq!(left.cache_control.as_deref(), Some("no-store"));
    assert_eq!(left.body["id"], enrolled.body["id"]);
    assert_eq!(left.body["status"], "inactive");
    assert!(left.body["leftAt"].is_string());
    assert_eq!(left.body["role"], "calouro");

    let history = plain_request(&app, "GET", &own_uri(&program_id), &mentee_jwt).await;
    assert_eq!(history.body, left.body);
    let again = plain_request(&app, "DELETE", &own_uri(&program_id), &mentee_jwt).await;
    assert_error(&again, StatusCode::CONFLICT, "invalid_participant_state");
    let reenroll = enroll_as(&app, &mentee_jwt, &program_id, "calouro").await;
    assert_error(&reenroll, StatusCode::CONFLICT, "already_enrolled");

    let inactive = plain_request(
        &app,
        "GET",
        &format!("{list_uri}?status=inactive"),
        &owner_jwt,
    )
    .await;
    assert_eq!(inactive.body["participants"].as_array().unwrap().len(), 1);

    // O gestor retira o padrinho.
    let removed = plain_request(
        &app,
        "DELETE",
        &format!("{list_uri}/{mentor_participant}"),
        &owner_jwt,
    )
    .await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.body);
    assert_eq!(removed.cache_control.as_deref(), Some("no-store"));
    assert_eq!(removed.body["id"], mentor_participant);
    assert_eq!(removed.body["status"], "inactive");
    assert!(removed.body["leftAt"].is_string());
    let removed_again = plain_request(
        &app,
        "DELETE",
        &format!("{list_uri}/{mentor_participant}"),
        &owner_jwt,
    )
    .await;
    assert_error(
        &removed_again,
        StatusCode::CONFLICT,
        "invalid_participant_state",
    );

    let stored: Vec<(String, bool)> = sqlx::query_as(
        "SELECT status::text, left_at IS NOT NULL FROM mentorship_participant ORDER BY joined_at",
    )
    .fetch_all(&db.pool)
    .await
    .unwrap();
    assert_eq!(
        stored,
        vec![("inactive".to_owned(), true), ("inactive".to_owned(), true)]
    );

    db.close().await;
}

#[tokio::test]
async fn should_refuse_enrollment_without_eligibility_and_write_nothing() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let other_ca = new_ca(&db.pool, owner).await;
    represent_course(&db.pool, ca_id, "Ciência da Computação").await;
    let restricted = open_program(&app, &owner_jwt, ca_id, open_ended_config(false)).await;
    let multicourse = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;

    let (_, unverified_jwt) = new_account(&db.pool).await;
    let (_, outsider_jwt) = verified_account(&db.pool, ca_id, "Direito").await;
    // Verificada, mas na instituição de outro CA.
    let (_, elsewhere_jwt) = verified_account(&db.pool, other_ca, "Ciência da Computação").await;

    for jwt in [&unverified_jwt, &elsewhere_jwt] {
        for role in ["calouro", "veterano"] {
            let reply = enroll_as(&app, jwt, &restricted, role).await;
            assert_error(&reply, StatusCode::FORBIDDEN, "mentorship_not_eligible");
            assert_eq!(
                reply.body["error"]["details"]["reason"],
                "not_verified_student"
            );
        }
        let open = plain_request(
            &app,
            "GET",
            &format!("/ca/{ca_id}/mentorship/programs/open"),
            jwt,
        )
        .await;
        assert_error(&open, StatusCode::FORBIDDEN, "mentorship_not_eligible");
        assert_eq!(
            open.body["error"]["details"]["reason"],
            "not_verified_student"
        );
    }
    // CA inexistente não revela que não existe.
    let unknown_ca = plain_request(
        &app,
        "GET",
        &format!("/ca/{}/mentorship/programs/open", Uuid::new_v4()),
        &outsider_jwt,
    )
    .await;
    assert_error(
        &unknown_ca,
        StatusCode::FORBIDDEN,
        "mentorship_not_eligible",
    );
    assert_eq!(participant_count(&db.pool).await, 0);

    // Veterano de outro curso só entra no programa que aceita outros cursos.
    let refused = enroll_as(&app, &outsider_jwt, &restricted, "veterano").await;
    assert_error(&refused, StatusCode::FORBIDDEN, "mentorship_not_eligible");
    assert_eq!(
        refused.body["error"]["details"]["reason"],
        "course_not_allowed"
    );
    assert_eq!(participant_count(&db.pool).await, 0);

    let mentee = enroll_as(&app, &outsider_jwt, &restricted, "calouro").await;
    assert_eq!(mentee.status, StatusCode::CREATED, "{}", mentee.body);
    let mentor = enroll_as(&app, &outsider_jwt, &multicourse, "veterano").await;
    assert_eq!(mentor.status, StatusCode::CREATED, "{}", mentor.body);
    assert_eq!(participant_count(&db.pool).await, 2);

    // Inscrição duplicada é recusada, inclusive com outro papel.
    let duplicate = enroll_as(&app, &outsider_jwt, &restricted, "calouro").await;
    assert_error(&duplicate, StatusCode::CONFLICT, "already_enrolled");
    assert_eq!(participant_count(&db.pool).await, 2);

    db.close().await;
}

#[tokio::test]
async fn should_refuse_enrollment_in_programs_that_do_not_accept_it() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let (_, jwt) = verified_account(&db.pool, ca_id, "Medicina").await;

    let draft = create_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let closed = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    transition(&app, &owner_jwt, &closed, "close").await;
    let mut future = open_ended_config(true);
    future["startsAt"] = json!("2099-01-01T00:00:00Z");
    let not_started = open_program(&app, &owner_jwt, ca_id, future).await;
    let mut past = open_ended_config(true);
    past["startsAt"] = json!("2020-01-01T00:00:00Z");
    past["endsAt"] = json!("2021-01-01T00:00:00Z");
    let ended = open_program(&app, &owner_jwt, ca_id, past).await;

    for program_id in [&draft, &closed, &not_started, &ended] {
        let reply = enroll_as(&app, &jwt, program_id, "calouro").await;
        assert_error(&reply, StatusCode::CONFLICT, "enrollment_closed");
    }
    assert_eq!(participant_count(&db.pool).await, 0);

    // Nenhum desses programas aparece como aberto à inscrição.
    let open = plain_request(
        &app,
        "GET",
        &format!("/ca/{ca_id}/mentorship/programs/open"),
        &jwt,
    )
    .await;
    assert_eq!(open.status, StatusCode::OK, "{}", open.body);
    assert_eq!(open.body["programs"], json!([]));

    let unknown = enroll_as(&app, &jwt, &Uuid::new_v4().to_string(), "calouro").await;
    assert_error(&unknown, StatusCode::NOT_FOUND, "mentorship_not_found");

    db.close().await;
}

#[tokio::test]
async fn should_allow_leaving_after_the_program_closed() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let (_, jwt) = verified_account(&db.pool, ca_id, "Medicina").await;
    let program_id = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;

    let enrolled = enroll_as(&app, &jwt, &program_id, "calouro").await;
    assert_eq!(enrolled.status, StatusCode::CREATED, "{}", enrolled.body);
    transition(&app, &owner_jwt, &program_id, "close").await;

    let left = plain_request(&app, "DELETE", &own_uri(&program_id), &jwt).await;
    assert_eq!(left.status, StatusCode::OK, "{}", left.body);
    assert_eq!(left.body["status"], "inactive");

    db.close().await;
}

#[tokio::test]
async fn should_report_a_missing_own_participation_as_not_found() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let (_, jwt) = verified_account(&db.pool, ca_id, "Medicina").await;
    let program_id = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;

    for program in [program_id, Uuid::new_v4().to_string()] {
        for method in ["GET", "DELETE"] {
            let reply = plain_request(&app, method, &own_uri(&program), &jwt).await;
            assert_error(&reply, StatusCode::NOT_FOUND, "participant_not_found");
        }
    }

    db.close().await;
}

#[tokio::test]
async fn should_refuse_invalid_enrollment_bodies_without_writing() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let (_, jwt) = verified_account(&db.pool, ca_id, "Medicina").await;
    let program_id = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let uri = enroll_uri(&program_id);

    for (label, body) in [
        ("unknown role", json!({"role": "padrinho"})),
        ("role in another case", json!({"role": "Veterano"})),
        ("role as number", json!({"role": 1})),
        ("null role", json!({"role": null})),
        ("missing role", json!({})),
        (
            "extra field",
            json!({"role": "calouro", "userId": Uuid::new_v4()}),
        ),
    ] {
        let reply = json_request(&app, "POST", &uri, &jwt, body).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "invalid_enrollment");
        assert!(reply.body["error"]["message"].is_string(), "{label}");
    }

    let not_json = send(
        &app,
        "POST",
        &uri,
        Some(&jwt),
        Some(Body::from("{ isto não é json")),
        Some("application/json"),
    )
    .await;
    assert_error(&not_json, StatusCode::BAD_REQUEST, "invalid_enrollment");

    let empty = send(
        &app,
        "POST",
        &uri,
        Some(&jwt),
        None,
        Some("application/json"),
    )
    .await;
    assert_error(&empty, StatusCode::BAD_REQUEST, "invalid_enrollment");

    let wrong_media_type = send(
        &app,
        "POST",
        &uri,
        Some(&jwt),
        Some(Body::from(json!({"role": "calouro"}).to_string())),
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
        &uri,
        &jwt,
        json!({"role": "calouro", "padding": "x".repeat(20 * 1024)}),
    )
    .await;
    assert_eq!(oversized.status, StatusCode::PAYLOAD_TOO_LARGE);

    assert_eq!(participant_count(&db.pool).await, 0);

    // Depois das recusas a inscrição válida ainda é possível.
    let valid = enroll_as(&app, &jwt, &program_id, "calouro").await;
    assert_eq!(valid.status, StatusCode::CREATED, "{}", valid.body);

    db.close().await;
}

#[tokio::test]
async fn should_refuse_participant_routes_without_a_valid_credential() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, _) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let program = Uuid::new_v4();
    let participant = Uuid::new_v4();

    let routes = [
        ("GET", format!("/ca/{ca_id}/mentorship/programs/open")),
        (
            "POST",
            format!("/mentorship/programs/{program}/participants"),
        ),
        (
            "GET",
            format!("/mentorship/programs/{program}/participants"),
        ),
        (
            "GET",
            format!("/mentorship/programs/{program}/participants/me"),
        ),
        (
            "DELETE",
            format!("/mentorship/programs/{program}/participants/me"),
        ),
        (
            "DELETE",
            format!("/mentorship/programs/{program}/participants/{participant}"),
        ),
    ];
    for (method, uri) in routes {
        let anonymous = send(
            &app,
            method,
            &uri,
            None,
            Some(Body::from(json!({"role": "calouro"}).to_string())),
            Some("application/json"),
        )
        .await;
        assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED, "{method} {uri}");

        let forged = json_request(
            &app,
            method,
            &uri,
            "nao.e.um.jwt",
            json!({"role": "calouro"}),
        )
        .await;
        assert_eq!(forged.status, StatusCode::UNAUTHORIZED, "{method} {uri}");
    }
    assert_eq!(participant_count(&db.pool).await, 0);

    db.close().await;
}

#[tokio::test]
async fn should_restrict_listing_and_removal_to_program_managers() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let program_id = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let other_program = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let (_, member_jwt) = verified_account(&db.pool, ca_id, "Medicina").await;
    let (_, other_member_jwt) = verified_account(&db.pool, ca_id, "Direito").await;
    // Gere outro CA, mas não este.
    let (rival, rival_jwt) = new_account(&db.pool).await;
    new_ca(&db.pool, rival).await;

    let enrolled = enroll_as(&app, &member_jwt, &program_id, "calouro").await;
    let participant = enrolled.body["id"].as_str().unwrap().to_owned();
    let elsewhere = enroll_as(&app, &other_member_jwt, &other_program, "calouro").await;
    let elsewhere_participant = elsewhere.body["id"].as_str().unwrap().to_owned();
    let list_uri = enroll_uri(&program_id);

    // Quem não gere o programa não lista nem retira, nem sendo participante.
    for jwt in [&member_jwt, &rival_jwt] {
        let list = plain_request(&app, "GET", &list_uri, jwt).await;
        assert_error(&list, StatusCode::FORBIDDEN, "mentorship_forbidden");
        let remove = plain_request(&app, "DELETE", &format!("{list_uri}/{participant}"), jwt).await;
        assert_error(&remove, StatusCode::FORBIDDEN, "mentorship_forbidden");
    }
    let still_active: String =
        sqlx::query_scalar("SELECT status::text FROM mentorship_participant WHERE id = $1")
            .bind(Uuid::parse_str(&participant).unwrap())
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(still_active, "active");

    // Programa e participante inexistentes, ou de outro programa, são 404.
    let missing_program = plain_request(
        &app,
        "GET",
        &enroll_uri(&Uuid::new_v4().to_string()),
        &owner_jwt,
    )
    .await;
    assert_error(
        &missing_program,
        StatusCode::NOT_FOUND,
        "mentorship_not_found",
    );
    let missing_remove = plain_request(
        &app,
        "DELETE",
        &format!(
            "{}/{}",
            enroll_uri(&Uuid::new_v4().to_string()),
            participant
        ),
        &owner_jwt,
    )
    .await;
    assert_error(
        &missing_remove,
        StatusCode::NOT_FOUND,
        "mentorship_not_found",
    );
    for id in [Uuid::new_v4().to_string(), elsewhere_participant.clone()] {
        let reply = plain_request(&app, "DELETE", &format!("{list_uri}/{id}"), &owner_jwt).await;
        assert_error(&reply, StatusCode::NOT_FOUND, "participant_not_found");
    }
    let untouched: String =
        sqlx::query_scalar("SELECT status::text FROM mentorship_participant WHERE id = $1")
            .bind(Uuid::parse_str(&elsewhere_participant).unwrap())
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(untouched, "active");

    // Depois das recusas, o gestor continua vendo só os participantes deste programa.
    let managed = plain_request(&app, "GET", &list_uri, &owner_jwt).await;
    assert_eq!(managed.status, StatusCode::OK, "{}", managed.body);
    assert_eq!(managed.body["participants"].as_array().unwrap().len(), 1);

    db.close().await;
}

#[tokio::test]
async fn should_refuse_invalid_participant_filters() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let program_id = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let list_uri = enroll_uri(&program_id);

    for query in [
        "?role=padrinho",
        "?role=Veterano",
        "?status=pendente",
        "?status=",
        "?extra=1",
        "?role=calouro&extra=1",
    ] {
        let reply = plain_request(&app, "GET", &format!("{list_uri}{query}"), &owner_jwt).await;
        assert_error(
            &reply,
            StatusCode::BAD_REQUEST,
            "invalid_participant_filter",
        );
    }

    let valid = plain_request(&app, "GET", &list_uri, &owner_jwt).await;
    assert_eq!(valid.body["participants"], json!([]));

    db.close().await;
}

// --- Pareamento manual (§ 9.2) -----------------------------------------------------

fn pairings_uri(program_id: &str) -> String {
    format!("/mentorship/programs/{program_id}/pairings")
}

async fn assign_pair(
    app: &Router,
    jwt: &str,
    program_id: &str,
    mentor: &str,
    mentee: &str,
) -> Reply {
    json_request(
        app,
        "POST",
        &pairings_uri(program_id),
        jwt,
        json!({ "mentorId": mentor, "menteeId": mentee }),
    )
    .await
}

/// Inscreve um estudante verificado e devolve a inscrição, sem checar o conteúdo.
async fn enrolled_participant(
    app: &Router,
    pool: &PgPool,
    ca_id: Uuid,
    program_id: &str,
    course: &str,
    role: &str,
) -> (String, String) {
    let (_, jwt) = verified_account(pool, ca_id, course).await;
    let enrolled = enroll_as(app, &jwt, program_id, role).await;
    assert_eq!(enrolled.status, StatusCode::CREATED, "{}", enrolled.body);
    (enrolled.body["id"].as_str().unwrap().to_owned(), jwt)
}

/// Quantos vínculos existem; recusas não podem gravar nenhum.
async fn pairing_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM mentorship_match")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn should_run_the_pairing_lifecycle_over_http() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let program_id = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let (mentor, _) = enrolled_participant(
        &app,
        &db.pool,
        ca_id,
        &program_id,
        "Ciência da Computação",
        "veterano",
    )
    .await;
    let (other_mentor, _) =
        enrolled_participant(&app, &db.pool, ca_id, &program_id, "Direito", "veterano").await;
    let (mentee, _) =
        enrolled_participant(&app, &db.pool, ca_id, &program_id, "Medicina", "calouro").await;

    let empty = plain_request(&app, "GET", &pairings_uri(&program_id), &owner_jwt).await;
    assert_eq!(empty.status, StatusCode::OK, "{}", empty.body);
    assert_eq!(empty.cache_control.as_deref(), Some("no-store"));
    assert_eq!(empty.body, json!({ "pairings": [] }));

    let created = assign_pair(&app, &owner_jwt, &program_id, &mentor, &mentee).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(created.cache_control.as_deref(), Some("no-store"));
    assert_eq!(
        created.location.as_deref(),
        Some(pairings_uri(&program_id).as_str())
    );
    assert_eq!(created.body["programId"], program_id);
    assert_eq!(created.body["mentorId"], mentor);
    assert_eq!(created.body["menteeId"], mentee);
    assert_eq!(created.body["confirmedById"], owner.to_string());
    assert_eq!(created.body["status"], "active");
    assert_eq!(created.body["suggestionId"], Value::Null);
    assert_eq!(created.body["endsAt"], Value::Null);
    let pairing_id = created.body["id"].as_str().unwrap().to_owned();

    // Mais um padrinho para o mesmo afilhado: o programa permite dois.
    let second = assign_pair(&app, &owner_jwt, &program_id, &other_mentor, &mentee).await;
    assert_eq!(second.status, StatusCode::CREATED, "{}", second.body);

    let listed = plain_request(&app, "GET", &pairings_uri(&program_id), &owner_jwt).await;
    assert_eq!(listed.status, StatusCode::OK, "{}", listed.body);
    assert_eq!(listed.cache_control.as_deref(), Some("no-store"));
    let pairings = listed.body["pairings"].as_array().unwrap();
    assert_eq!(pairings.len(), 2, "{}", listed.body);
    // Ordem de início: o vínculo mais antigo primeiro, com os dados de cada lado.
    assert_eq!(pairings[0]["id"], pairing_id);
    assert_eq!(pairings[0]["startsAt"], created.body["startsAt"]);
    assert_eq!(pairings[0]["mentorCourseName"], "Ciência da Computação");
    assert_eq!(pairings[0]["menteeCourseName"], "Medicina");
    assert!(pairings[0]["mentorDisplayName"].is_string());
    assert!(pairings[0]["menteeDisplayName"].is_string());
    assert_eq!(pairings[1]["mentorId"], other_mentor);
    assert_eq!(pairings[1]["mentorCourseName"], "Direito");

    let active = plain_request(
        &app,
        "GET",
        &format!("{}?status=active", pairings_uri(&program_id)),
        &owner_jwt,
    )
    .await;
    assert_eq!(active.body["pairings"].as_array().unwrap().len(), 2);
    let ended = plain_request(
        &app,
        "GET",
        &format!("{}?status=ended", pairings_uri(&program_id)),
        &owner_jwt,
    )
    .await;
    assert_eq!(ended.status, StatusCode::OK, "{}", ended.body);
    assert_eq!(ended.body, json!({ "pairings": [] }));

    // Encerrado no banco, o vínculo passa para o filtro `ended`.
    sqlx::query(
        "UPDATE mentorship_match SET status = 'ended', ends_at = starts_at + interval '1 day'
         WHERE id = $1",
    )
    .bind(Uuid::parse_str(&pairing_id).unwrap())
    .execute(&db.pool)
    .await
    .unwrap();
    let ended = plain_request(
        &app,
        "GET",
        &format!("{}?status=ended", pairings_uri(&program_id)),
        &owner_jwt,
    )
    .await;
    let ended = ended.body["pairings"].as_array().unwrap().clone();
    assert_eq!(ended.len(), 1);
    assert_eq!(ended[0]["id"], pairing_id);
    assert_eq!(ended[0]["status"], "ended");
    assert_ne!(ended[0]["endsAt"], Value::Null);
    let active = plain_request(
        &app,
        "GET",
        &format!("{}?status=active", pairings_uri(&program_id)),
        &owner_jwt,
    )
    .await;
    assert_eq!(active.body["pairings"].as_array().unwrap().len(), 1);

    // O vínculo encerrado libera o par e o afilhado volta a ter uma vaga.
    let renewed = assign_pair(&app, &owner_jwt, &program_id, &mentor, &mentee).await;
    assert_eq!(renewed.status, StatusCode::CREATED, "{}", renewed.body);
    assert_eq!(pairing_count(&db.pool).await, 3);

    db.close().await;
}

#[tokio::test]
async fn should_refuse_invalid_pairing_selections_without_writing() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let program_id = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let other_program = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let uri = pairings_uri(&program_id);

    let (mentor, _) = enrolled_participant(
        &app,
        &db.pool,
        ca_id,
        &program_id,
        "Ciência da Computação",
        "veterano",
    )
    .await;
    let (mentee, _) =
        enrolled_participant(&app, &db.pool, ca_id, &program_id, "Medicina", "calouro").await;
    let (other_mentee, _) =
        enrolled_participant(&app, &db.pool, ca_id, &program_id, "Medicina", "calouro").await;
    let (foreign_mentee, _) =
        enrolled_participant(&app, &db.pool, ca_id, &other_program, "Medicina", "calouro").await;

    // 400: seleção incompleta chega ao serviço; corpo malformado é recusado antes.
    for body in [
        json!({}),
        json!({ "mentorId": mentor }),
        json!({ "menteeId": mentee }),
        json!({ "mentorId": null, "menteeId": null }),
    ] {
        let reply = json_request(&app, "POST", &uri, &owner_jwt, body).await;
        assert_error(
            &reply,
            StatusCode::BAD_REQUEST,
            "pairing_selection_incomplete",
        );
        assert_eq!(
            reply.body["error"]["message"],
            "Selecione um padrinho e um afilhado para formar o par."
        );
    }
    for body in [
        json!({ "mentorId": "nao-e-uuid", "menteeId": mentee }),
        json!({ "mentorId": mentor, "menteeId": 7 }),
        json!({ "mentorId": mentor, "menteeId": mentee, "status": "ended" }),
        json!({ "mentor_id": mentor, "mentee_id": mentee }),
    ] {
        let reply = json_request(&app, "POST", &uri, &owner_jwt, body).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "invalid_pairing_request");
    }

    // 404: inscrição inexistente ou de outro programa; programa desconhecido.
    for (mentor_id, mentee_id) in [
        (Uuid::new_v4().to_string(), mentee.clone()),
        (mentor.clone(), Uuid::new_v4().to_string()),
        (mentor.clone(), foreign_mentee.clone()),
    ] {
        let reply = assign_pair(&app, &owner_jwt, &program_id, &mentor_id, &mentee_id).await;
        assert_error(&reply, StatusCode::NOT_FOUND, "participant_not_found");
    }
    let unknown = assign_pair(
        &app,
        &owner_jwt,
        &Uuid::new_v4().to_string(),
        &mentor,
        &mentee,
    )
    .await;
    assert_error(&unknown, StatusCode::NOT_FOUND, "mentorship_not_found");

    // 422: o mesmo participante e papéis incompatíveis.
    let reply = assign_pair(&app, &owner_jwt, &program_id, &mentor, &mentor).await;
    assert_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "invalid_pairing");
    assert_eq!(reply.body["error"]["details"]["reason"], "same_participant");
    for (mentor_id, mentee_id) in [
        (&mentee, &mentor),
        (&mentee, &other_mentee),
        (&mentor, &mentor),
    ] {
        let reply = assign_pair(&app, &owner_jwt, &program_id, mentor_id, mentee_id).await;
        assert_eq!(
            reply.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            reply.body
        );
        assert_eq!(reply.body["error"]["code"], "invalid_pairing");
    }
    let roles = assign_pair(&app, &owner_jwt, &program_id, &mentee, &other_mentee).await;
    assert_eq!(roles.body["error"]["details"]["reason"], "role_mismatch");

    assert_eq!(pairing_count(&db.pool).await, 0);

    // Depois de todas as recusas, o par válido continua sendo aceito.
    let valid = assign_pair(&app, &owner_jwt, &program_id, &mentor, &mentee).await;
    assert_eq!(valid.status, StatusCode::CREATED, "{}", valid.body);

    db.close().await;
}

#[tokio::test]
async fn should_refuse_conflicting_pairings_with_the_reason() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let mut single = open_ended_config(true);
    single["mentorsPerMentee"] = json!(1);
    let program_id = open_program(&app, &owner_jwt, ca_id, single).await;

    let (mentor, _) =
        enrolled_participant(&app, &db.pool, ca_id, &program_id, "Direito", "veterano").await;
    let (other_mentor, _) =
        enrolled_participant(&app, &db.pool, ca_id, &program_id, "Direito", "veterano").await;
    let (departing_mentor, departing_jwt) =
        enrolled_participant(&app, &db.pool, ca_id, &program_id, "Direito", "veterano").await;
    let (mentee, _) =
        enrolled_participant(&app, &db.pool, ca_id, &program_id, "Medicina", "calouro").await;
    let (other_mentee, _) =
        enrolled_participant(&app, &db.pool, ca_id, &program_id, "Medicina", "calouro").await;

    let first = assign_pair(&app, &owner_jwt, &program_id, &mentor, &mentee).await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);

    let repeated = assign_pair(&app, &owner_jwt, &program_id, &mentor, &mentee).await;
    assert_error(&repeated, StatusCode::CONFLICT, "pairing_conflict");
    assert_eq!(
        repeated.body["error"]["details"]["reason"],
        "already_paired"
    );

    let full = assign_pair(&app, &owner_jwt, &program_id, &other_mentor, &mentee).await;
    assert_error(&full, StatusCode::CONFLICT, "pairing_conflict");
    assert_eq!(
        full.body["error"]["details"]["reason"],
        "mentor_capacity_reached"
    );

    let left = plain_request(&app, "DELETE", &own_uri(&program_id), &departing_jwt).await;
    assert!(left.status.is_success(), "{}", left.body);
    let inactive = assign_pair(
        &app,
        &owner_jwt,
        &program_id,
        &departing_mentor,
        &other_mentee,
    )
    .await;
    assert_error(&inactive, StatusCode::CONFLICT, "pairing_conflict");
    assert_eq!(
        inactive.body["error"]["details"]["reason"],
        "inactive_participant"
    );
    assert_eq!(pairing_count(&db.pool).await, 1);

    // Programa encerrado não recebe novos vínculos, mas continua consultável.
    transition(&app, &owner_jwt, &program_id, "close").await;
    let closed = assign_pair(&app, &owner_jwt, &program_id, &other_mentor, &other_mentee).await;
    assert_error(&closed, StatusCode::CONFLICT, "pairing_conflict");
    assert_eq!(
        closed.body["error"]["details"]["reason"],
        "program_not_accepting_pairings"
    );
    assert_eq!(pairing_count(&db.pool).await, 1);
    let listed = plain_request(&app, "GET", &pairings_uri(&program_id), &owner_jwt).await;
    assert_eq!(listed.body["pairings"].as_array().unwrap().len(), 1);

    // Programa em rascunho tampouco: nem existe inscrição para escolher.
    let draft = create_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let reply = assign_pair(
        &app,
        &owner_jwt,
        &draft,
        &Uuid::new_v4().to_string(),
        &Uuid::new_v4().to_string(),
    )
    .await;
    assert_error(&reply, StatusCode::NOT_FOUND, "participant_not_found");

    db.close().await;
}

#[tokio::test]
async fn should_refuse_pairing_routes_without_a_valid_credential() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let uri = pairings_uri(&Uuid::new_v4().to_string());

    for method in ["GET", "POST"] {
        let anonymous = send(
            &app,
            method,
            &uri,
            None,
            Some(Body::from(
                json!({ "mentorId": Uuid::new_v4(), "menteeId": Uuid::new_v4() }).to_string(),
            )),
            Some("application/json"),
        )
        .await;
        assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED, "{method}");

        let forged = json_request(&app, method, &uri, "nao.e.um.jwt", json!({})).await;
        assert_eq!(forged.status, StatusCode::UNAUTHORIZED, "{method}");
    }
    assert_eq!(pairing_count(&db.pool).await, 0);

    db.close().await;
}

#[tokio::test]
async fn should_restrict_pairing_to_program_managers() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let program_id = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let (mentor, mentor_jwt) = enrolled_participant(
        &app,
        &db.pool,
        ca_id,
        &program_id,
        "Ciência da Computação",
        "veterano",
    )
    .await;
    let (mentee, _) =
        enrolled_participant(&app, &db.pool, ca_id, &program_id, "Medicina", "calouro").await;
    // Gere outro CA, mas não este.
    let (rival, rival_jwt) = new_account(&db.pool).await;
    new_ca(&db.pool, rival).await;
    let uri = pairings_uri(&program_id);

    // Nem participante nem gestor de outro CA formam ou consultam pares, e a
    // recusa vem antes da validação da seleção.
    for jwt in [&mentor_jwt, &rival_jwt] {
        let assign = assign_pair(&app, jwt, &program_id, &mentor, &mentee).await;
        assert_error(&assign, StatusCode::FORBIDDEN, "mentorship_forbidden");
        let incomplete = json_request(&app, "POST", &uri, jwt, json!({})).await;
        assert_error(&incomplete, StatusCode::FORBIDDEN, "mentorship_forbidden");
        let list = plain_request(&app, "GET", &uri, jwt).await;
        assert_error(&list, StatusCode::FORBIDDEN, "mentorship_forbidden");
    }
    assert_eq!(pairing_count(&db.pool).await, 0);

    let missing = plain_request(
        &app,
        "GET",
        &pairings_uri(&Uuid::new_v4().to_string()),
        &owner_jwt,
    )
    .await;
    assert_error(&missing, StatusCode::NOT_FOUND, "mentorship_not_found");

    let created = assign_pair(&app, &owner_jwt, &program_id, &mentor, &mentee).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);

    db.close().await;
}

#[tokio::test]
async fn should_refuse_invalid_pairing_filters() {
    let db = TestDatabase::new().await;
    let jwks = MockServer::start().await;
    let app = app(&db.pool, &jwks).await;
    let (owner, owner_jwt) = new_account(&db.pool).await;
    let ca_id = new_ca(&db.pool, owner).await;
    let program_id = open_program(&app, &owner_jwt, ca_id, open_ended_config(true)).await;
    let uri = pairings_uri(&program_id);

    for query in [
        "?status=pendente",
        "?status=Active",
        "?status=",
        "?extra=1",
        "?status=active&extra=1",
    ] {
        let reply = plain_request(&app, "GET", &format!("{uri}{query}"), &owner_jwt).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "invalid_pairing_filter");
    }

    let valid = plain_request(&app, "GET", &uri, &owner_jwt).await;
    assert_eq!(valid.body["pairings"], json!([]));

    db.close().await;
}
