//! Exercita a validação da identidade institucional e o bloqueio de requisições.
//!
//! Os dados institucionais são fornecidos pelo Graph HTTP local. A resposta
//! do router e o banco verificam que o backend usa o tenant e o grupo corretos
//! e que credenciais inválidas não permitem consultar ou atualizar uma conta.

use cucumber::{given, then, when};

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::support::{
    AppWorld,
    identity::{self as support_identity, EMAIL},
};

#[given("que o usuário não está autenticado no aplicativo")]
async fn user_is_not_authenticated(world: &mut AppWorld) {
    assert!(support_identity::identity(world).await.token.is_none());
}

#[given(expr = "que a instituição {string} está cadastrada no CApp")]
async fn institution_is_registered(world: &mut AppWorld, institution: String) {
    let scenario = support_identity::identity(world).await;
    if !scenario.institution_exists(&institution).await {
        scenario.tenant = uuid::Uuid::new_v4();
        scenario.group = uuid::Uuid::new_v4();
        scenario.register_institution(&institution).await;
    }
}

#[given(expr = "que a instituição {string} não está cadastrada no CApp")]
async fn institution_is_not_registered(world: &mut AppWorld, institution: String) {
    let scenario = support_identity::identity(world).await;
    assert!(!scenario.institution_exists(&institution).await);
}

#[given(
    expr = "que o estudante possui uma conta institucional válida da instituição {string} com o e-mail {string}"
)]
async fn student_has_institutional_account(
    world: &mut AppWorld,
    institution: String,
    email: String,
) {
    let scenario = support_identity::identity(world).await;
    scenario.select_institution(&institution).await;
    scenario.authenticate("microsoft.com", &email, false);
    scenario.graph_email = email;
}

#[given(
    expr = "que um estudante com o e-mail {string} realiza o primeiro acesso com conta institucional válida da instituição {string}"
)]
async fn student_accesses_for_the_first_time(
    world: &mut AppWorld,
    email: String,
    institution: String,
) {
    let scenario = support_identity::identity(world).await;
    scenario.select_institution(&institution).await;
    scenario.authenticate("microsoft.com", &email, false);
    scenario.graph_email = email;
    assert!(scenario.users().await.is_empty());
}

#[given(expr = "a instituição {string} reconhece essa conta como estudante")]
async fn institution_recognizes_student(world: &mut AppWorld, institution: String) {
    support_identity::identity(world)
        .await
        .student_groups
        .insert(institution, true);
}

#[given(expr = "a instituição {string} não reconhece essa conta como estudante")]
async fn institution_does_not_recognize_student(world: &mut AppWorld, institution: String) {
    support_identity::identity(world)
        .await
        .student_groups
        .insert(institution, false);
}

#[given(expr = "a conta informa o curso {string}")]
async fn account_has_course_name(world: &mut AppWorld, course: String) {
    support_identity::identity(world).await.course = Some(json!(course));
}

/// Pendente: que um usuário possui credenciais institucionais inválidas para o e-mail {string}.
#[given(expr = "que um usuário possui credenciais institucionais inválidas para o e-mail {string}")]
fn user_has_invalid_credentials(_world: &mut AppWorld, _email: String) {
    super::pending_step(
        "que um usuário possui credenciais institucionais inválidas para o e-mail {string}",
    );
}

/// Pendente: conta revogada pela instituição indicada.
#[given(
    expr = "que o estudante possui uma conta institucional com o e-mail {string} revogada pela instituição {string}"
)]
fn student_account_revoked(_world: &mut AppWorld, _email: String, _institution: String) {
    super::pending_step(
        "que o estudante possui uma conta institucional com o e-mail {string} revogada pela instituição {string}",
    );
}

/// Pendente: o serviço de autenticação recusa o acesso dessa conta.
#[given("o serviço de autenticação recusa o acesso dessa conta")]
fn provider_rejects_account(_world: &mut AppWorld) {
    super::pending_step("o serviço de autenticação recusa o acesso dessa conta");
}

/// Pendente: que o usuário possui uma conta pessoal Microsoft válida.
#[given("que o usuário possui uma conta pessoal Microsoft válida")]
fn user_has_personal_account(_world: &mut AppWorld) {
    super::pending_step("que o usuário possui uma conta pessoal Microsoft válida");
}

#[given(expr = "o serviço de autenticação confirma que a conta pertence à instituição {string}")]
async fn provider_confirms_institution(world: &mut AppWorld, institution: String) {
    assert_eq!(
        support_identity::identity(world).await.institution_name,
        institution
    );
}

/// Pendente: que o estudante iniciou o login institucional.
#[given("que o estudante iniciou o login institucional")]
fn student_started_login(_world: &mut AppWorld) {
    super::pending_step("que o estudante iniciou o login institucional");
}

/// Pendente: o serviço de autenticação está temporariamente indisponível.
#[given("o serviço de autenticação está temporariamente indisponível")]
fn provider_is_unavailable(_world: &mut AppWorld) {
    super::pending_step("o serviço de autenticação está temporariamente indisponível");
}

#[given(expr = "que o estudante possui uma sessão {string}")]
async fn student_has_unusable_session(world: &mut AppWorld, status: String) {
    let scenario = support_identity::identity(world).await;
    let code = match status.as_str() {
        "expirada sem possibilidade de renovação" => {
            scenario.authenticate("microsoft.com", EMAIL, true);
            "expired_token"
        }
        "inválida" => {
            scenario.token = Some("token-invalido".into());
            "invalid_token"
        }
        _ => panic!("sessão desconhecida: {status}"),
    };

    scenario.expected_error = Some(code);
}

/// Pendente: que o estudante possui uma sessão autenticada válida.
#[given("que o estudante possui uma sessão autenticada válida")]
fn student_has_valid_session(_world: &mut AppWorld) {
    super::pending_step("que o estudante possui uma sessão autenticada válida");
}

#[when("ele realiza a autenticação com suas credenciais institucionais")]
#[when("ele conclui a validação de sua identidade institucional")]
#[when("ele tenta realizar o login institucional")]
#[when("ele tenta autenticar no CApp")]
#[when("ele tenta realizar o login institucional com essa conta")]
async fn user_attempts_login(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;

    if scenario.original["user"]["status"] == "active" {
        let email = scenario.graph_email.clone();
        scenario.authenticate("microsoft.com", &email, false);
        scenario.restore().await;
    } else {
        scenario.verify().await;
    }
}

/// Pendente: ele cancela a autenticação antes de concluí-la.
#[when("ele cancela a autenticação antes de concluí-la")]
fn student_cancels_login(_world: &mut AppWorld) {
    super::pending_step("ele cancela a autenticação antes de concluí-la");
}

#[when("ele tenta acessar um serviço restrito da comunidade acadêmica")]
async fn user_accesses_restricted_service(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.last = scenario.request(Method::GET, "/protected", None).await;
}

#[when("ele tenta realizar uma ação que exige autenticação")]
async fn user_attempts_restricted_action(world: &mut AppWorld) {
    support_identity::identity(world)
        .await
        .complete(support_identity::profile_fields())
        .await;
}

/// Pendente: ele solicita sair do CApp.
#[when("ele solicita sair do CApp")]
fn student_logs_out(_world: &mut AppWorld) {
    super::pending_step("ele solicita sair do CApp");
}

#[then("o acesso à plataforma é concedido com sucesso")]
async fn access_is_granted(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.success()["user"]["status"], "active");
    assert_eq!(
        scenario.request(Method::GET, "/protected", None).await.0,
        StatusCode::OK
    );
}

#[then("uma sessão autenticada é estabelecida para o estudante")]
async fn session_is_established(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.success()["user"], scenario.original["user"]);
    assert_eq!(
        scenario.success()["verification"]["profile"]["affiliation"]["type"],
        "student"
    );
    assert_eq!(scenario.graph_calls().await, 0);
}

#[then(expr = "a sessão contém a confirmação institucional de {string}")]
async fn verification_matches_institution(world: &mut AppWorld, institution: String) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.success()["verification"]["institution"]["name"],
        institution
    );
    assert!(
        scenario.success()["verification"]["profile"]
            .get("email")
            .is_none()
    );
}

/// Pendente: não é solicitado cadastro manual para entrar no CApp.
#[then("não é solicitado cadastro manual para entrar no CApp")]
fn manual_registration_is_not_requested(_world: &mut AppWorld) {
    super::pending_step("não é solicitado cadastro manual para entrar no CApp");
}

/// Pendente: a autenticação é recusada indicando credenciais inválidas.
#[then("a autenticação é recusada indicando credenciais inválidas")]
fn invalid_credentials_are_rejected(_world: &mut AppWorld) {
    super::pending_step("a autenticação é recusada indicando credenciais inválidas");
}

/// Pendente: o aplicativo informa que não foi possível autenticar a conta institucional.
#[then("o aplicativo informa que não foi possível autenticar a conta institucional")]
fn account_rejection_is_reported(_world: &mut AppWorld) {
    super::pending_step(
        "o aplicativo informa que não foi possível autenticar a conta institucional",
    );
}

/// Pendente: conta pessoal não satisfaz a exigência de identidade institucional.
#[then("o aplicativo informa que é necessário utilizar uma conta institucional")]
fn institutional_account_is_required(_world: &mut AppWorld) {
    super::pending_step("o aplicativo informa que é necessário utilizar uma conta institucional");
}

#[then("o aplicativo informa que a instituição do usuário ainda não está cadastrada no CApp")]
async fn unknown_institution_is_reported(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.last.0, StatusCode::FORBIDDEN);
    assert_eq!(scenario.last.1["error"]["code"], "unknown_institution");
}

#[then(
    expr = "o aplicativo informa que o usuário não foi reconhecido como aluno da instituição {string}"
)]
async fn student_membership_is_required(world: &mut AppWorld, institution: String) {
    let scenario = support_identity::identity(world).await;
    let verification = &scenario.success()["verification"];
    assert_eq!(verification["institution"]["name"], institution);
    assert_eq!(verification["profile"]["affiliation"]["type"], "nonStudent");
}

/// Pendente: o aplicativo informa a indisponibilidade temporária da autenticação.
#[then("o aplicativo informa a indisponibilidade temporária da autenticação")]
fn provider_unavailability_is_reported(_world: &mut AppWorld) {
    super::pending_step("o aplicativo informa a indisponibilidade temporária da autenticação");
}

#[then("nenhuma sessão autenticada é estabelecida")]
#[then("o acesso à plataforma permanece bloqueado")]
async fn no_session_is_established(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert!(scenario.users().await.is_empty());
    assert_eq!(
        scenario.request(Method::GET, "/protected", None).await.0,
        StatusCode::FORBIDDEN
    );
}

/// Pendente: o aplicativo retorna à tela de entrada.
#[then("o aplicativo retorna à tela de entrada")]
fn entry_screen_is_displayed(_world: &mut AppWorld) {
    super::pending_step("o aplicativo retorna à tela de entrada");
}

/// Pendente: o estudante pode iniciar uma nova tentativa de login.
#[then("o estudante pode iniciar uma nova tentativa de login")]
fn retry_is_available(_world: &mut AppWorld) {
    super::pending_step("o estudante pode iniciar uma nova tentativa de login");
}

#[then("o acesso ao recurso é bloqueado por ausência de autenticação")]
#[then("a operação é impedida por ausência de autenticação")]
async fn unauthenticated_access_is_blocked(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert!(scenario.token.is_none());
    assert_eq!(scenario.last.0, StatusCode::UNAUTHORIZED);
    assert_eq!(scenario.last.1["error"]["code"], "unauthorized");
}

#[then("o acesso ao recurso é bloqueado por falta de uma sessão válida")]
async fn invalid_session_access_is_blocked(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.last.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        scenario.last.1["error"]["code"],
        scenario.expected_error.unwrap()
    );
}

/// Pendente: o aplicativo solicita que o usuário realize a autenticação institucional.
#[then("o aplicativo solicita que o usuário realize a autenticação institucional")]
fn authentication_is_requested(_world: &mut AppWorld) {
    super::pending_step("o aplicativo solicita que o usuário realize a autenticação institucional");
}

#[then("a ação solicitada não é realizada")]
async fn restricted_action_is_not_performed(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert!(scenario.users().await.is_empty());
    assert!(scenario.verification().await.is_none());
}

/// Pendente: a sessão do estudante é encerrada no aplicativo.
#[then("a sessão do estudante é encerrada no aplicativo")]
fn session_is_closed(_world: &mut AppWorld) {
    super::pending_step("a sessão do estudante é encerrada no aplicativo");
}

/// Pendente: o acesso a recursos restritos passa a exigir nova autenticação.
#[then("o acesso a recursos restritos passa a exigir nova autenticação")]
fn protected_access_requires_new_login(_world: &mut AppWorld) {
    super::pending_step("o acesso a recursos restritos passa a exigir nova autenticação");
}

#[given(expr = "o curso retornado pela instituição está {string}")]
async fn institutional_course_is_unavailable(world: &mut AppWorld, state: String) {
    support_identity::identity(world).await.course = match state.as_str() {
        "ausente" => None,
        "nulo" => Some(Value::Null),
        "vazio" => Some(json!("")),
        "somente em branco" => Some(json!("  ")),
        _ => panic!("estado de curso desconhecido: {state}"),
    };
}

#[then("o acesso à plataforma é concedido com limitações")]
async fn limited_access(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.success()["verification"]["profile"]["affiliation"],
        json!({"type": "nonStudent"}),
    );
    assert_eq!(
        scenario.request(Method::GET, "/protected", None).await.0,
        StatusCode::OK
    );
}

#[then("o usuário não recebe direitos de estudante em nenhum CA")]
async fn no_student_rights(world: &mut AppWorld) {
    let evidence = support_identity::identity(world)
        .await
        .verification()
        .await
        .unwrap();

    assert_eq!(evidence["student_membership_confirmed"], false);
    assert!(evidence["course_name"].is_null());
}
