//! Verifica a associação do curso e a confirmação de vínculo pelo Graph.
//!
//! Os passos exercitam a API e a evidência persistida. A falta de curso ou
//! de vínculo é avaliada pelo backend a partir das respostas do provedor.

use cucumber::{given, then, when};

use axum::http::StatusCode;
use serde_json::json;

use crate::support::{
    AppWorld,
    identity::{self as support_identity, COURSE, EMAIL},
};

#[given(regex = r#"^a instituição disponibiliza o curso e a situação acadêmica do estudante$"#)]
async fn academic_data_available(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.course = Some(json!(COURSE));
    scenario.member = true;
}

#[given(regex = r#"^a instituição não disponibiliza a informação "([^"]*)" do estudante$"#)]
async fn missing_academic_data(world: &mut AppWorld, field: String) {
    let scenario = support_identity::identity(world).await;
    match field.as_str() {
        "curso" => scenario.course = None,
        "situação acadêmica" => scenario.member = false,
        _ => panic!("dado acadêmico desconhecido: {field}"),
    }
}

#[given(
    regex = r#"^a instituição não disponibiliza os dados acadêmicos necessários para identificar seu contexto$"#
)]
async fn no_academic_data(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.course = None;
    scenario.member = false;
}

#[given(regex = r#"^não foi possível obter os dados acadêmicos da instituição$"#)]
async fn institutional_provider_unavailable(world: &mut AppWorld) {
    support_identity::identity(world).await.graph_available = false;
}

#[given(regex = r#"^que o estudante possui uma identidade institucional autenticada$"#)]
async fn authenticated_student(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.register_institution("Universidade BDD").await;
    scenario.authenticate("microsoft.com", EMAIL, false);
}

#[then(regex = r#"^a informação "([^"]*)" não é apresentada como confirmada$"#)]
async fn missing_field_is_not_confirmed(world: &mut AppWorld, field: String) {
    let scenario = support_identity::identity(world).await;
    let affiliation = &scenario.success()["verification"]["profile"]["affiliation"];
    match field.as_str() {
        "curso" => assert!(affiliation.get("courseName").is_none()),
        "situação acadêmica" => assert_eq!(affiliation["type"], "nonStudent"),
        _ => panic!("dado acadêmico desconhecido: {field}"),
    }
}

#[then(regex = r#"^a situação acadêmica do estudante fica associada ao seu perfil$"#)]
async fn membership_is_confirmed(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.success()["verification"]["profile"]["affiliation"]["type"],
        "student"
    );
    assert_eq!(
        scenario.verification().await.unwrap()["student_membership_confirmed"],
        true
    );
}

#[then(
    regex = r#"^as informações acadêmicas não obtidas permanecem indisponíveis para as regras de acesso$"#
)]
async fn failed_association_cannot_restore_account(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.restore().await;
    assert_eq!(scenario.last.0, StatusCode::NOT_FOUND);
    assert_eq!(scenario.last.1["error"]["code"], "account_not_provisioned");
}

#[then(
    regex = r#"^as regras de acesso não tratam os dados ausentes como informações acadêmicas confirmadas$"#
)]
async fn missing_academic_data_remains_unconfirmed(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.restore().await;
    assert_eq!(
        scenario.success()["verification"]["profile"]["affiliation"],
        json!({"type": "nonStudent"})
    );
}

#[then(regex = r#"^essas informações ficam disponíveis para as regras de acesso do aplicativo$"#)]
async fn restored_session_includes_academic_data(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    let verification = scenario.success()["verification"].clone();
    scenario.restore().await;
    assert_eq!(
        scenario.success()["verification"]["profile"],
        verification["profile"]
    );
}

#[then(regex = r#"^o curso do estudante fica associado ao seu perfil$"#)]
async fn course_is_associated(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.success()["verification"]["profile"]["affiliation"]["courseName"],
        COURSE
    );
    assert_eq!(
        scenario.verification().await.unwrap()["course_name"],
        COURSE
    );
}

#[then(regex = r#"^o perfil não apresenta esses dados como se estivessem confirmados$"#)]
async fn missing_course_is_not_confirmed(world: &mut AppWorld) {
    let affiliation = &support_identity::identity(world).await.success()["verification"]["profile"]
        ["affiliation"];
    assert!(affiliation.get("courseName").is_none());
}

#[then(regex = r#"^o sistema não associa dados acadêmicos que não foram recuperados$"#)]
async fn missing_course_is_not_persisted(world: &mut AppWorld) {
    assert!(
        support_identity::identity(world)
            .await
            .verification()
            .await
            .unwrap()["course_name"]
            .is_null()
    );
}

#[then(regex = r#"^o sistema não confirma uma associação que não foi concluída$"#)]
async fn failed_verification_is_not_persisted(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.last.0, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        scenario.last.1["error"]["code"],
        "authentication_provider_unavailable"
    );
    assert!(scenario.verification().await.is_none());
}

#[then(regex = r#"^o sistema não considera completo o contexto acadêmico do estudante$"#)]
async fn academic_context_is_incomplete(world: &mut AppWorld) {
    assert_eq!(
        support_identity::identity(world)
            .await
            .verification()
            .await
            .unwrap()["student_membership_confirmed"],
        false
    );
}

#[when(regex = r#"^o sistema obtém os dados acadêmicos do estudante$"#)]
async fn verify_academic_data(world: &mut AppWorld) {
    support_identity::identity(world).await.verify().await;
}

#[when(regex = r#"^o sistema tenta associar os dados acadêmicos ao perfil$"#)]
async fn verify_partial_academic_data(world: &mut AppWorld) {
    support_identity::identity(world).await.verify().await;
}

#[when(regex = r#"^o sistema tenta concluir a associação dos dados acadêmicos$"#)]
async fn verify_with_unavailable_provider(world: &mut AppWorld) {
    support_identity::identity(world).await.verify().await;
}

#[when(regex = r#"^o sistema tenta obter os dados acadêmicos do estudante$"#)]
async fn verify_without_academic_data(world: &mut AppWorld) {
    support_identity::identity(world).await.verify().await;
}
