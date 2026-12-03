//! Exercita a API de identidade e o PostgreSQL a partir dos cenários de produto.
//!
//! O Firebase fornece apenas as chaves públicas e o Graph fornece as respostas
//! institucionais por HTTP local. A validação dos tokens, a classificação do
//! vínculo, o provisionamento e as escritas passam pelo código real do backend.

use std::collections::HashMap;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use backend::{
    api::state::AppState,
    config::HttpConfig,
    infrastructure::database::PgDatabase,
    modules::elections::{
        application::{ports::VoterRegistrationRepository, registration::VoterIdentity},
        domain::identifiers::{AccountId, ElectionId},
    },
    test_support::{identity_router, local_identity_clients},
};
use chrono::Utc;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, header, method, path},
};

use super::AppWorld;

const PROJECT: &str = "capp-bdd-identity";
const GRAPH_TOKEN: &str = "bdd-graph-token";
const KEY: &[u8] = include_bytes!("../../fixtures/jwt/test-only-rsa-private.pem");
const JWKS: &str = include_str!("../../fixtures/jwt/jwks.json");

pub(crate) const COURSE: &str = "Ciência da Computação";
pub(crate) const EMAIL: &str = "primeiro@institucional.example";
pub(crate) const INTERNAL_EMAIL: &str = "interno@example.test";
pub(crate) const NICKNAME: &str = "Apelido BDD";

type Response = (StatusCode, Value);

/// Respostas dos provedores, identidade e resultados próprios de um cenário.
pub(crate) struct IdentityScenario {
    app: Router,
    pool: PgPool,
    graph: MockServer,
    _jwks: MockServer,
    uid: String,
    object: Uuid,
    pub tenant: Uuid,
    pub group: Uuid,
    pub member: bool,
    pub institution_name: String,
    pub student_groups: HashMap<String, bool>,
    pub expected_error: Option<&'static str>,
    pub prior_verification: Option<Value>,
    election_id: Option<ElectionId>,
    pub registration_allowed: Option<bool>,
    pub course: Option<Value>,
    pub graph_email: String,
    pub graph_name: Option<&'static str>,
    pub graph_available: bool,
    pub token: Option<String>,
    pub last: Response,
    pub original: Value,
    pub concurrent: Option<Response>,
}

impl IdentityScenario {
    async fn new(pool: PgPool) -> Self {
        let jwks = MockServer::start().await;
        let graph = MockServer::start().await;

        Mock::given(path("/keys"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("cache-control", "max-age=300")
                    .set_body_raw(JWKS, "application/json"),
            )
            .mount(&jwks)
            .await;

        let clients = local_identity_clients(
            PROJECT.into(),
            HttpConfig::default_for_test().build_client().unwrap(),
            format!("{}/keys", jwks.uri()),
            format!("{}/v1.0", graph.uri()),
        )
        .unwrap();

        Self {
            app: identity_router()
                .with_state(AppState::new(PgDatabase::new(pool.clone()), clients)),
            pool,
            graph,
            _jwks: jwks,
            uid: Uuid::new_v4().to_string(),
            object: Uuid::new_v4(),
            tenant: Uuid::new_v4(),
            group: Uuid::new_v4(),
            member: true,
            institution_name: String::new(),
            student_groups: HashMap::new(),
            expected_error: None,
            prior_verification: None,
            election_id: None,
            registration_allowed: None,
            course: Some(json!(COURSE)),
            graph_email: EMAIL.into(),
            graph_name: Some("Pessoa BDD"),
            graph_available: true,
            token: None,
            last: (StatusCode::INTERNAL_SERVER_ERROR, Value::Null),
            original: Value::Null,
            concurrent: None,
        }
    }

    /// Cadastra a instituição e associa o Graph simulado ao seu tenant e grupo.
    pub(crate) async fn register_institution(&self, name: &str) {
        sqlx::query(
            "INSERT INTO institution (id, name, microsoft_tenant_id, microsoft_student_group_id)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(Uuid::new_v4())
        .bind(name)
        .bind(self.tenant)
        .bind(self.group)
        .execute(&self.pool)
        .await
        .unwrap();
    }

    /// Seleciona o tenant que o Graph deve identificar como origem da conta.
    pub(crate) async fn select_institution(&mut self, name: &str) {
        self.institution_name = name.into();

        let registered: Option<(Uuid, Uuid)> = sqlx::query_as(
            "SELECT microsoft_tenant_id, microsoft_student_group_id FROM institution WHERE name = $1",
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await
        .unwrap();

        (self.tenant, self.group) = registered.unwrap_or_else(|| (Uuid::new_v4(), Uuid::new_v4()));
    }

    pub(crate) async fn institution_exists(&self, name: &str) -> bool {
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM institution WHERE name = $1)")
            .bind(name)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    /// Emite um ID token local para a mesma identidade usada nas respostas Graph.
    pub(crate) fn authenticate(&mut self, provider: &str, email: &str, expired: bool) {
        let now = Utc::now().timestamp();
        let exp = if expired { now - 600 } else { now + 3600 };
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some("test-kid".into());

        self.token = Some(
            encode(
                &header,
                &json!({
                    "sub": self.uid, "aud": PROJECT,
                    "iss": format!("https://securetoken.google.com/{PROJECT}"),
                    "iat": now - 7200, "auth_time": now - 7200, "exp": exp,
                    "email": email,
                    "firebase": {
                        "sign_in_provider": provider,
                        "identities": {"microsoft.com": [self.object]},
                    },
                }),
                &EncodingKey::from_rsa_pem(KEY).unwrap(),
            )
            .unwrap(),
        );
    }

    /// Representa a reautenticação por senha que precede a conclusão do perfil.
    pub(crate) fn authenticate_with_password(&mut self) {
        self.authenticate("password", INTERNAL_EMAIL, false);
    }

    /// Executa a verificação real e armazena o corpo para os passos Então.
    pub(crate) async fn verify(&mut self) {
        self.prepare_graph(1).await;
        self.last = self.verify_request().await;
        self.graph.verify().await;
    }

    /// Executa dois primeiros acessos concorrentes com o mesmo UID.
    pub(crate) async fn verify_concurrently(&mut self) {
        self.prepare_graph(2).await;

        let (first, second) = tokio::join!(self.verify_request(), self.verify_request());

        self.last = first;
        self.concurrent = Some(second);
        self.graph.verify().await;
    }

    async fn verify_request(&self) -> Response {
        self.request(
            Method::POST,
            "/auth/institutional/verify",
            Some(json!({"microsoftAccessToken": GRAPH_TOKEN})),
        )
        .await
    }

    async fn prepare_graph(&self, attempts: u64) {
        self.graph.reset().await;

        let organization = Mock::given(method("GET"))
            .and(path("/v1.0/organization"))
            .and(header("authorization", format!("Bearer {GRAPH_TOKEN}")));

        if !self.graph_available {
            organization
                .respond_with(ResponseTemplate::new(503))
                .expect(1..)
                .mount(&self.graph)
                .await;
            return;
        }

        organization
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "value": [{"id": self.tenant}],
            })))
            .expect(attempts)
            .mount(&self.graph)
            .await;

        let member = self
            .student_groups
            .get(&self.institution_name)
            .copied()
            .unwrap_or(self.member);
        let groups = if member { vec![self.group] } else { vec![] };
        Mock::given(method("POST"))
            .and(path("/v1.0/me/checkMemberGroups"))
            .and(header("authorization", format!("Bearer {GRAPH_TOKEN}")))
            .and(body_json(json!({"groupIds": [self.group]})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": groups})))
            .mount(&self.graph)
            .await;

        for (name, member) in &self.student_groups {
            if name == &self.institution_name || !member {
                continue;
            }

            let group: Uuid = sqlx::query_scalar(
                "SELECT microsoft_student_group_id FROM institution WHERE name = $1",
            )
            .bind(name)
            .fetch_one(&self.pool)
            .await
            .unwrap();

            Mock::given(method("POST"))
                .and(path("/v1.0/me/checkMemberGroups"))
                .and(body_json(json!({"groupIds": [group]})))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": [group]})))
                .mount(&self.graph)
                .await;
        }

        let mut profile = json!({
            "id": self.object, "displayName": self.graph_name, "mail": self.graph_email,
        });
        if let Some(course) = &self.course {
            profile["jobTitle"] = course.clone();
        }

        Mock::given(method("GET"))
            .and(path("/v1.0/me"))
            .and(header("authorization", format!("Bearer {GRAPH_TOKEN}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(profile))
            .mount(&self.graph)
            .await;
    }

    /// Testa restauração medindo chamadas Graph após o início desta requisição.
    pub(crate) async fn restore(&mut self) {
        self.graph.reset().await;
        self.last = self.request(Method::GET, "/auth/session", None).await;
    }

    pub(crate) async fn graph_calls(&self) -> usize {
        self.graph.received_requests().await.unwrap().len()
    }

    /// Conclui o perfil com os dados enviados pelo cenário, sem escrever diretamente no banco.
    pub(crate) async fn complete(&mut self, body: Value) {
        self.last = self
            .request(Method::PUT, "/users/me/profile", Some(body))
            .await;
    }

    pub(crate) async fn request(&self, method: Method, uri: &str, body: Option<Value>) -> Response {
        let mut builder = Request::builder().method(method).uri(uri);

        if let Some(token) = &self.token {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }

        let request = if let Some(body) = body {
            builder
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
        } else {
            builder.body(Body::empty())
        };

        let response = self.app.clone().oneshot(request.unwrap()).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();

        (status, serde_json::from_slice(&bytes).unwrap())
    }

    /// Prepara uma eleição publicada, com cadastro aberto para o curso original.
    pub(crate) async fn prepare_election(&mut self) {
        let mut tx = self.pool.begin().await.unwrap();
        let center: Uuid = sqlx::query_scalar(
            "INSERT INTO academic_center (institution_id, name, status)
             SELECT id, 'CA de Computação BDD', 'active' FROM institution
             WHERE microsoft_tenant_id = $1 RETURNING id",
        )
        .bind(self.tenant)
        .fetch_one(&mut *tx)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO academic_center_course (academic_center_id, course_name) VALUES ($1, $2)",
        )
        .bind(center)
        .bind(COURSE)
        .execute(&mut *tx)
        .await
        .unwrap();

        let id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO election (election_id, academic_center_id, starts_at, ends_at,
                                  requires_voter_registration)
             VALUES ($1, $2, now() + interval '1 day', now() + interval '2 days', true)",
        )
        .bind(id)
        .bind(center)
        .execute(&mut *tx)
        .await
        .unwrap();

        let manifest = json!({"payload": {
            "electionId": id,
            "academicCenterId": center,
            "serverSigningKey": "chave-bdd",
            "options": [{"id": Uuid::new_v4()}, {"id": Uuid::nil()}],
        }});

        sqlx::query(
            "INSERT INTO election_board (election_id, manifest, manifest_hash, head_hash, accumulator)
             VALUES ($1, $2, repeat('0', 64), repeat('0', 64), $3)",
        )
        .bind(id)
        .bind(manifest)
        .bind(vec![0_u8; 1024])
        .execute(&mut *tx)
        .await
        .unwrap();

        sqlx::query("UPDATE election SET status = 'published' WHERE election_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .unwrap();

        tx.commit().await.unwrap();
        self.election_id = Some(ElectionId::try_from_uuid(id).unwrap());
    }

    /// Consulta a elegibilidade real usada no cadastro da chave do eleitor.
    pub(crate) async fn can_register_to_vote(&self) -> bool {
        let account = Uuid::parse_str(self.original["user"]["id"].as_str().unwrap()).unwrap();
        let (_, window, transaction) = PgDatabase::new(self.pool.clone())
            .lock_registration(
                self.election_id.unwrap(),
                VoterIdentity {
                    account_id: AccountId::try_from_uuid(account).unwrap(),
                    microsoft_object_id: Some(self.object),
                },
            )
            .await
            .unwrap();
        drop(transaction);

        assert!(!window.closed && window.now < window.starts_at);
        window
            .eligible_until
            .is_some_and(|until| window.now < until)
    }

    /// Lê as linhas físicas do UID para detectar duplicações e efeitos em erros.
    pub(crate) async fn users(&self) -> Vec<Value> {
        sqlx::query_scalar("SELECT to_jsonb(u) FROM app_user u WHERE firebase_uid = $1")
            .bind(&self.uid)
            .fetch_all(&self.pool)
            .await
            .unwrap()
    }

    /// Lê a confirmação armazenada para distinguir uma renovação de uma restauração.
    pub(crate) async fn verification(&self) -> Option<Value> {
        sqlx::query_scalar(
            "SELECT to_jsonb(v)
             FROM institutional_verification v JOIN app_user u ON u.id = v.user_id
             WHERE u.firebase_uid = $1",
        )
        .bind(&self.uid)
        .fetch_optional(&self.pool)
        .await
        .unwrap()
    }

    /// Prepara uma confirmação vencida sem depender do relógio ou da espera real.
    pub(crate) async fn expire_verification(&self) {
        let result = sqlx::query(
            "UPDATE institutional_verification v
             SET checked_at = now() - interval '121 days', expires_at = now() - interval '1 day'
             FROM app_user u WHERE u.id = v.user_id AND u.firebase_uid = $1",
        )
        .bind(&self.uid)
        .execute(&self.pool)
        .await
        .unwrap();

        assert_eq!(result.rows_affected(), 1);
    }

    pub(crate) fn success(&self) -> &Value {
        assert_eq!(self.last.0, StatusCode::OK, "{}", self.last.1);
        &self.last.1
    }
}

/// Corpo válido para concluir o perfil de uma conta autenticada por senha.
pub(crate) fn profile_fields() -> Value {
    json!({"nickname": NICKNAME, "currentSemester": 4, "institutionEntrySemester": "2023.2"})
}

/// Inicializa a infraestrutura de identidade na primeira utilização do World.
pub(crate) async fn identity(world: &mut AppWorld) -> &mut IdentityScenario {
    if world.identity.is_none() {
        world.identity = Some(IdentityScenario::new(world.database_pool().clone()).await);
    }

    world.identity.as_mut().unwrap()
}

/// Provisiona via autenticação real. O cenário escolhe se também conclui o perfil.
pub(crate) async fn provision(world: &mut AppWorld, complete: bool) {
    let scenario = identity(world).await;
    scenario.register_institution("Universidade BDD").await;
    scenario.authenticate("microsoft.com", EMAIL, false);
    scenario.verify().await;

    let first = scenario.success();
    assert_eq!(first["user"]["status"], "incomplete");
    scenario.original = first.clone();

    if complete {
        scenario.authenticate_with_password();
        scenario.complete(profile_fields()).await;
        let user = scenario.success();
        assert_eq!(user["status"], "active");
        scenario.original["user"] = user.clone();
    }
}
