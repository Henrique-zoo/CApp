//! Verifica que a API cria uma conta por identidade e ativa esse mesmo registro.
//!
//! A escrita e a concorrência passam pelo router e PostgreSQL. As verificações
//! combinam a resposta pública com o estado persistido para detectar duplicações
//! ou uma ativação parcial após uma requisição inválida.

use cucumber::{given, then, when};

use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::support::{
    AppWorld,
    identity::{self as support_identity, EMAIL, NICKNAME},
};

#[given(regex = r#"^ainda não existe um perfil do CApp associado a essa identidade$"#)]
async fn account_does_not_exist(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.restore().await;
    assert_eq!(scenario.last.0, StatusCode::NOT_FOUND);
    assert_eq!(scenario.last.1["error"]["code"], "account_not_provisioned");
    assert!(scenario.users().await.is_empty());
}

/// Pendente: já informou parte dos dados complementares do perfil.
#[given(regex = r#"^já informou parte dos dados complementares do perfil$"#)]
fn given_ja_informou_parte_dos_dados_complementares_do_perfil(_world: &mut AppWorld) {
    super::pending_step("já informou parte dos dados complementares do perfil");
}

#[given(regex = r#"^o e-mail dessa identidade foi alterado pela instituição$"#)]
async fn changed_institutional_email(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.graph_email = "novo@institucional.example".into();
    scenario.authenticate("microsoft.com", "novo@institucional.example", false);
}

#[given(regex = r#"^que a identidade institucional do usuário foi autenticada e verificada$"#)]
async fn authenticated_identity(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.register_institution("Universidade BDD").await;
    scenario.authenticate("microsoft.com", EMAIL, false);
}

#[given(regex = r#"^que o usuário já possui um perfil associado à sua identidade institucional$"#)]
async fn existing_identity_profile(world: &mut AppWorld) {
    support_identity::provision(world, true).await;
}

#[given(regex = r#"^que o usuário possui um perfil com status "([^"]*)"$"#)]
async fn profile_with_status(world: &mut AppWorld, status: String) {
    assert!(matches!(status.as_str(), "Incomplete" | "Active"));
    support_identity::provision(world, status == "Active").await;
}

#[then(
    regex = r#"^a criação do perfil não exige o preenchimento prévio dos dados complementares$"#
)]
async fn account_created_before_completion(world: &mut AppWorld) {
    let user = &support_identity::identity(world).await.success()["user"];
    for field in ["nickname", "currentSemester", "institutionEntrySemester"] {
        assert_eq!(user.get(field), Some(&Value::Null));
    }
}

#[then("a confirmação institucional mais recente permanece associada ao perfil")]
async fn concurrent_verification_remains_current(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    let second = scenario.concurrent.as_ref().unwrap();
    let user = &scenario.users().await[0];
    let evidence = scenario.verification().await.unwrap();
    let expiration = |body: &Value| {
        chrono::DateTime::parse_from_rfc3339(body["verification"]["expiresAt"].as_str().unwrap())
            .unwrap()
            .timestamp_micros()
    };

    let successes: Vec<_> = [&scenario.last, second]
        .into_iter()
        .filter_map(|(status, body)| match *status {
            StatusCode::OK => {
                assert_eq!(body["user"]["id"], user["id"]);
                Some(expiration(body))
            }
            StatusCode::FORBIDDEN => {
                assert_eq!(body["error"]["code"], "institutional_verification_required");
                None
            }
            status => panic!("status inesperado no provisionamento concorrente: {status}: {body}"),
        })
        .collect();

    let stored = chrono::DateTime::parse_from_rfc3339(evidence["expires_at"].as_str().unwrap())
        .unwrap()
        .timestamp_micros();
    assert_eq!(successes.into_iter().max(), Some(stored));
    assert_eq!(evidence["user_id"], user["id"]);
}

#[then("a sessão pode ser restaurada com esse mesmo identificador interno")]
async fn restores_account_after_concurrent_access(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    let users = scenario.users().await;
    scenario.restore().await;
    assert_eq!(scenario.success()["user"]["id"], users[0]["id"]);
}

#[then(regex = r#"^existe somente um perfil do CApp para essa identidade$"#)]
async fn only_one_account(world: &mut AppWorld) {
    assert_eq!(
        support_identity::identity(world).await.users().await.len(),
        1
    );
}

#[then(regex = r#"^nenhum novo perfil é criado apenas pela alteração do e-mail$"#)]
async fn email_change_does_not_duplicate(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.users().await.len(), 1);
    assert!(scenario.success().get("suggestedEmail").is_none());
}

#[then(regex = r#"^nenhum novo perfil é criado para essa identidade$"#)]
async fn restore_does_not_duplicate(world: &mut AppWorld) {
    assert_eq!(
        support_identity::identity(world).await.users().await.len(),
        1
    );
}

#[then(regex = r#"^o CApp cria um perfil associado à identidade autenticada$"#)]
async fn provisioned_account_matches_identity(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    let users = scenario.users().await;
    assert_eq!(users.len(), 1);
    assert_eq!(scenario.success()["user"]["id"], users[0]["id"]);
    assert_eq!(
        scenario.verification().await.unwrap()["user_id"],
        users[0]["id"]
    );
}

/// Pendente: o aplicativo permite continuar o preenchimento.
#[then(regex = r#"^o aplicativo permite continuar o preenchimento$"#)]
fn then_o_aplicativo_permite_continuar_o_preenchimento(_world: &mut AppWorld) {
    super::pending_step("o aplicativo permite continuar o preenchimento");
}

#[then(regex = r#"^o aplicativo recupera o mesmo perfil ativo$"#)]
async fn restore_active_account(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.success()["user"]["status"], "active");
    assert_eq!(
        scenario.success()["user"]["id"],
        scenario.original["user"]["id"]
    );
}

/// Pendente: o aplicativo recupera o mesmo perfil incompleto.
#[then(regex = r#"^o aplicativo recupera o mesmo perfil incompleto$"#)]
fn then_o_aplicativo_recupera_o_mesmo_perfil_incompleto(_world: &mut AppWorld) {
    super::pending_step("o aplicativo recupera o mesmo perfil incompleto");
}

#[then(regex = r#"^o aplicativo recupera o perfil associado à identidade autenticada$"#)]
async fn email_change_returns_associated_account(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    let users = scenario.users().await;
    assert_eq!(scenario.success()["user"]["id"], users[0]["id"]);
    assert_eq!(scenario.success()["user"]["status"], "active");
}

#[then(regex = r#"^o identificador interno original permanece inalterado$"#)]
async fn email_change_keeps_original_id(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.success()["user"]["id"],
        scenario.original["user"]["id"]
    );
}

#[then(regex = r#"^o perfil existente passa ao status "([^"]*)"$"#)]
async fn profile_becomes_active(world: &mut AppWorld, status: String) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.success()["status"], status.to_lowercase());
    assert_eq!(scenario.users().await[0]["status"], status.to_lowercase());
}

#[then(regex = r#"^o perfil permanece com o status "([^"]*)"$"#)]
async fn rejected_update_keeps_status(world: &mut AppWorld, status: String) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.last.0,
        StatusCode::BAD_REQUEST,
        "{}",
        scenario.last.1
    );
    let users = scenario.users().await;
    assert_eq!(users.len(), 1);
    assert_eq!(users[0]["id"], scenario.original["user"]["id"]);
    assert_eq!(users[0]["status"], status.to_lowercase());
    assert!(users[0]["current_semester"].is_null());
}

#[then(regex = r#"^o perfil é criado com o status "([^"]*)"$"#)]
async fn created_with_status(world: &mut AppWorld, status: String) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.success()["user"]["status"], status.to_lowercase());
    assert_eq!(scenario.users().await[0]["status"], status.to_lowercase());
}

/// Pendente: os dados complementares já salvos permanecem disponíveis.
#[then(regex = r#"^os dados complementares já salvos permanecem disponíveis$"#)]
fn then_os_dados_complementares_ja_salvos_permanecem_disponiveis(_world: &mut AppWorld) {
    super::pending_step("os dados complementares já salvos permanecem disponíveis");
}

#[then(regex = r#"^os dados informados ficam associados ao mesmo perfil$"#)]
async fn completion_persists_data_for_original_account(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    let users = scenario.users().await;
    assert_eq!(users[0]["id"], scenario.original["user"]["id"]);
    assert_eq!(users[0]["nickname"], NICKNAME);
    assert_eq!(users[0]["current_semester"], 4);
    assert_eq!(users[0]["institution_entry_semester"], "2023.2");
}

#[then(regex = r#"^seu identificador interno permanece inalterado$"#)]
async fn completion_keeps_original_id(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.success()["id"], scenario.original["user"]["id"]);
}

#[then(regex = r#"^seus dados próprios do CApp permanecem preservados$"#)]
async fn restore_preserves_profile_data(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.success()["user"], scenario.original["user"]);
}

#[when(
    regex = r#"^duas solicitações de primeiro acesso dessa identidade são processadas simultaneamente$"#
)]
async fn simultaneous_accesses(world: &mut AppWorld) {
    support_identity::identity(world)
        .await
        .verify_concurrently()
        .await;
}

#[when(
    regex = r#"^informa todos os dados complementares obrigatórios válidos e confirma a conclusão$"#
)]
async fn complete_profile(world: &mut AppWorld) {
    support_identity::identity(world)
        .await
        .complete(support_identity::profile_fields())
        .await;
}

#[when(regex = r#"^o usuário conclui seu primeiro acesso institucional$"#)]
async fn first_access(world: &mut AppWorld) {
    support_identity::identity(world).await.verify().await;
}

#[when(regex = r#"^retorna ao CApp com a mesma identidade institucional autenticada$"#)]
async fn return_with_same_identity(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    if scenario.graph_email == EMAIL {
        scenario.restore().await;
    } else {
        scenario.verify().await;
    }
}

#[when(regex = r#"^tenta concluir o perfil sem informar todos os dados obrigatórios$"#)]
async fn omit_required_data(world: &mut AppWorld) {
    support_identity::identity(world)
        .await
        .complete(json!({"currentSemester": 4}))
        .await;
}
