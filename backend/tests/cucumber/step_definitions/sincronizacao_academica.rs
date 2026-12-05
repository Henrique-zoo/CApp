//! Verifica a renovação institucional e seu efeito nas permissões.
//!
//! Uma confirmação inicial cria o perfil, a sincronização usa a mesma
//! identidade e os dados atualizados do Graph. A elegibilidade eleitoral
//! consulta a confirmação persistida, inclusive depois de recusa do Graph.

use cucumber::{given, then, when};

use axum::http::StatusCode;
use serde_json::json;

use crate::support::{
    AppWorld,
    identity::{self as support_identity, COURSE},
};

#[given(
    regex = r#"^a fonte institucional confirma a mudança para um curso que não atende aos critérios dessa funcionalidade$"#
)]
async fn changed_to_nonrepresented_course(world: &mut AppWorld) {
    support_identity::identity(world).await.course = Some(json!("Engenharia de Redes"));
}

#[given(regex = r#"^a fonte institucional confirma o desligamento do estudante$"#)]
async fn graph_reports_membership_ended(world: &mut AppWorld) {
    support_identity::identity(world).await.member = false;
}

#[given(
    regex = r#"^a fonte institucional confirma uma alteração de vínculo que passa a atender aos critérios dessa funcionalidade$"#
)]
async fn new_student_membership(world: &mut AppWorld) {
    support_identity::identity(world).await.member = true;
}

#[given(regex = r#"^a fonte institucional está temporariamente indisponível$"#)]
async fn provider_temporarily_unavailable(world: &mut AppWorld) {
    support_identity::identity(world).await.graph_available = false;
}

#[given(regex = r#"^existe uma ação que exige vínculo acadêmico ativo$"#)]
async fn voter_registration_initially_allowed(world: &mut AppWorld) {
    assert!(
        support_identity::identity(world)
            .await
            .can_register_to_vote()
            .await
    );
}

#[given(
    regex = r#"^que a fonte institucional contém dados acadêmicos mais recentes que os associados ao estudante$"#
)]
async fn graph_has_new_course(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.verification().await.unwrap()["course_name"],
        COURSE
    );
    scenario.course = Some(json!("Engenharia de Redes"));
}

#[given(
    regex = r#"^que a situação acadêmica atual do estudante não atende aos critérios de acesso a uma funcionalidade$"#
)]
async fn initially_no_student_membership(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.member = false;
    scenario.verify().await;
    assert!(!scenario.can_register_to_vote().await);
}

#[given(
    regex = r#"^que as informações acadêmicas atuais da fonte institucional correspondem às associadas ao estudante$"#
)]
async fn provider_still_confirms_existing_course(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    let evidence = scenario.verification().await.unwrap();
    assert_eq!(scenario.course.as_ref(), Some(&evidence["course_name"]));
    assert_eq!(evidence["student_membership_confirmed"], scenario.member);
}

#[given(
    regex = r#"^que o curso atual do estudante atende aos critérios de acesso a uma funcionalidade acadêmica$"#
)]
async fn course_initially_eligible(world: &mut AppWorld) {
    assert!(
        support_identity::identity(world)
            .await
            .can_register_to_vote()
            .await
    );
}

#[given(
    regex = r#"^que o estudante possui um perfil no CApp com dados acadêmicos previamente associados$"#
)]
async fn existing_academic_profile(world: &mut AppWorld) {
    support_identity::provision(world, true).await;
    support_identity::identity(world)
        .await
        .prepare_election()
        .await;
}

#[given(regex = r#"^que o estudante possui vínculo acadêmico ativo$"#)]
async fn initially_active_membership(world: &mut AppWorld) {
    let evidence = support_identity::identity(world)
        .await
        .verification()
        .await
        .unwrap();
    assert_eq!(evidence["student_membership_confirmed"], true);
}

#[given(regex = r#"^que o perfil do estudante possui dados acadêmicos anteriormente confirmados$"#)]
async fn profile_has_confirmed_evidence(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    let evidence = scenario.verification().await.unwrap();
    assert_eq!(evidence["course_name"], COURSE);
    scenario.prior_verification = Some(evidence);
}

#[then(regex = r#"^a ação é recusada por ausência de vínculo acadêmico ativo$"#)]
async fn ended_membership_blocks_registration(world: &mut AppWorld) {
    assert_eq!(
        support_identity::identity(world).await.registration_allowed,
        Some(false)
    );
}

#[then(
    regex = r#"^a situação acadêmica associada ao estudante reflete o desligamento confirmado$"#
)]
async fn membership_loss_is_persisted(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.success()["verification"]["profile"]["affiliation"]["type"],
        "nonStudent"
    );
    assert_eq!(
        scenario.verification().await.unwrap()["student_membership_confirmed"],
        false
    );
}

#[then(regex = r#"^a tentativa que falhou não renova nem prorroga essa validade$"#)]
async fn failed_sync_keeps_original_expiration(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.verification().await, scenario.prior_verification);
    scenario.expire_verification().await;
    assert!(!scenario.can_register_to_vote().await);
}

#[then(
    regex = r#"^as informações acadêmicas associadas ao estudante continuam correspondendo à fonte institucional$"#
)]
async fn unchanged_course_remains_confirmed(world: &mut AppWorld) {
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

#[then(regex = r#"^as informações próprias do perfil no CApp permanecem preservadas$"#)]
async fn sync_preserves_original_profile(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.success()["user"], scenario.original["user"]);
}

#[then(regex = r#"^as permissões continuam coerentes com a situação acadêmica confirmada$"#)]
async fn unchanged_course_remains_eligible(world: &mut AppWorld) {
    assert!(
        support_identity::identity(world)
            .await
            .can_register_to_vote()
            .await
    );
}

#[then(
    regex = r#"^as regras de acesso continuam avaliando a validade dos últimos dados confirmados$"#
)]
async fn eligibility_uses_latest_valid_evidence(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert!(scenario.can_register_to_vote().await);
}

/// Pendente: as regras de acesso dependentes desses dados consideram as informações atualizadas.
#[then(
    regex = r#"^as regras de acesso dependentes desses dados consideram as informações atualizadas$"#
)]
fn then_as_regras_de_acesso_dependentes_desses_dados_consideram_as_informacoes_atualizadas(
    _world: &mut AppWorld,
) {
    super::pending_step(
        "as regras de acesso dependentes desses dados consideram as informações atualizadas",
    );
}

#[then(
    regex = r#"^o acesso à funcionalidade é permitido conforme a situação acadêmica atualizada$"#
)]
async fn confirmed_student_can_register(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.success()["verification"]["profile"]["affiliation"]["type"],
        "student"
    );
    assert_eq!(scenario.registration_allowed, Some(true));
}

#[then(regex = r#"^o acesso à funcionalidade é recusado conforme o curso atualizado$"#)]
async fn changed_course_blocks_registration(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.success()["verification"]["profile"]["affiliation"]["type"],
        "student"
    );
    assert_eq!(scenario.registration_allowed, Some(false));
}

#[then(
    regex = r#"^os dados acadêmicos associados ao estudante refletem as informações atuais confirmadas pela fonte institucional$"#
)]
async fn synchronized_course_matches_directory(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.success()["verification"]["profile"]["affiliation"]["courseName"],
        "Engenharia de Redes"
    );
    assert_eq!(
        scenario.verification().await.unwrap()["course_name"],
        "Engenharia de Redes"
    );
}

#[then(regex = r#"^os últimos dados acadêmicos confirmados permanecem associados ao estudante$"#)]
async fn failed_sync_preserves_confirmed_course(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.last.0, StatusCode::SERVICE_UNAVAILABLE);
    let stored = scenario.verification().await.unwrap();
    let prior = scenario.prior_verification.as_ref().unwrap();
    for field in ["course_name", "student_membership_confirmed"] {
        assert_eq!(stored[field], prior[field]);
    }
}

#[when(regex = r#"^o estudante acessa o CApp com a confirmação institucional vencida$"#)]
async fn return_with_expired_evidence(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.expire_verification().await;
    scenario.restore().await;
    assert!(scenario.success()["verification"].is_null());
    scenario.verify().await;
}

#[when(regex = r#"^o estudante tenta acessar essa funcionalidade$"#)]
async fn check_access_after_sync(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.registration_allowed = Some(scenario.can_register_to_vote().await);
}

#[when(regex = r#"^o estudante tenta realizar essa ação$"#)]
async fn check_registration_after_sync(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.registration_allowed = Some(scenario.can_register_to_vote().await);
}

/// Pendente: ocorre a rotina periódica de sincronização acadêmica.
#[when(regex = r#"^ocorre a rotina periódica de sincronização acadêmica$"#)]
fn when_ocorre_a_rotina_periodica_de_sincronizacao_academica(_world: &mut AppWorld) {
    super::pending_step("ocorre a rotina periódica de sincronização acadêmica");
}

#[when(regex = r#"^ocorre uma sincronização acadêmica$"#)]
async fn synchronize_current_academic_data(world: &mut AppWorld) {
    support_identity::identity(world).await.verify().await;
}

#[when(regex = r#"^ocorre uma tentativa de sincronização acadêmica$"#)]
async fn attempt_to_synchronize(world: &mut AppWorld) {
    support_identity::identity(world).await.verify().await;
}

#[when(regex = r#"^os dados acadêmicos do estudante são sincronizados$"#)]
async fn synchronize_student(world: &mut AppWorld) {
    support_identity::identity(world).await.verify().await;
}

#[when(regex = r#"^seus dados acadêmicos são sincronizados$"#)]
async fn synchronize_previous_membership(world: &mut AppWorld) {
    support_identity::identity(world).await.verify().await;
}
