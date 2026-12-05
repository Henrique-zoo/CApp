//! Consulta do catálogo e filtro por disciplina pelo router real.

use axum::http::StatusCode;
use cucumber::{given, then, when};
use serde_json::Value;

use super::visualizacao_materiais;
use crate::support::AppWorld;

fn catalog(world: &mut AppWorld) -> Vec<Value> {
    visualizacao_materiais::reads(world)
        .response()
        .json(StatusCode::OK)
        .as_array()
        .expect("catálogo de disciplinas")
        .to_owned()
}

async fn seed(world: &mut AppWorld, ca: usize, title: String, discipline: &str) {
    let scenario = visualizacao_materiais::reads(world);
    let id = scenario.ensure_discipline(ca, discipline).await;
    scenario.seed_in(ca, id, title, false).await;
}

#[given(regex = r#"^a disciplina "([^"]*)" pertence à grade curricular do contexto acadêmico$"#)]
#[given(regex = r#"^a grade curricular desse contexto possui a disciplina "([^"]*)"$"#)]
async fn available_discipline(world: &mut AppWorld, name: String) {
    let scenario = visualizacao_materiais::reads(world);
    scenario.ensure_discipline(scenario.active, &name).await;
}

#[given(
    regex = r#"^a grade curricular do contexto acadêmico possui as disciplinas "([^"]*)", "([^"]*)" e "([^"]*)"$"#
)]
async fn available_disciplines(world: &mut AppWorld, first: String, second: String, third: String) {
    let scenario = visualizacao_materiais::reads(world);
    for name in [first, second, third] {
        scenario.ensure_discipline(scenario.active, &name).await;
    }
}

#[given(regex = r#"^existe a disciplina "([^"]*)" em outro contexto acadêmico$"#)]
async fn foreign_discipline(world: &mut AppWorld, name: String) {
    let scenario = visualizacao_materiais::reads(world);
    scenario.ensure_discipline(1 - scenario.active, &name).await;
}

#[given(
    regex = r#"^existe o material publicado "([^"]*)" associado à disciplina "([^"]*)"(?: nesse CA)?$"#
)]
#[given(regex = r#"^o material publicado "([^"]*)" está associado à disciplina "([^"]*)"$"#)]
async fn associated_material(world: &mut AppWorld, title: String, discipline: String) {
    let ca = visualizacao_materiais::reads(world).active;
    seed(world, ca, title, &discipline).await;
}

#[given(
    regex = r#"^existe o material publicado "([^"]*)" associado à disciplina "([^"]*)" no "([^"]*)"$"#
)]
async fn foreign_material(world: &mut AppWorld, title: String, discipline: String, ca: String) {
    let ca = visualizacao_materiais::reads(world).ca(&ca);
    seed(world, ca, title, &discipline).await;
}

#[given(regex = r#"^existe o material publicado "([^"]*)" no formato (PDF|de link)$"#)]
async fn material_by_format(world: &mut AppWorld, title: String, format: String) {
    let scenario = visualizacao_materiais::reads(world);
    scenario.seed(scenario.active, title, format == "PDF").await;
}

#[given(regex = r#"^ambos estão associados à disciplina "([^"]*)"$"#)]
async fn both_associated(world: &mut AppWorld, discipline: String) {
    select_discipline(world, discipline).await;
    assert_eq!(visualizacao_materiais::reads(world).titles().len(), 2);
    visualizacao_materiais::reads(world).assert_selected_discipline();
}

#[given(
    regex = r#"^existem materiais publicados associados às disciplinas "([^"]*)" e "([^"]*)"$"#
)]
async fn materials_in_two_disciplines(world: &mut AppWorld, first: String, second: String) {
    let ca = visualizacao_materiais::reads(world).active;
    for name in [first, second] {
        seed(world, ca, format!("Resumo de {name}"), &name).await;
    }
}

#[given(
    regex = r#"^existem os materiais publicados "([^"]*)" e "([^"]*)" associados à disciplina "([^"]*)"$"#
)]
async fn two_materials_in_discipline(
    world: &mut AppWorld,
    first: String,
    second: String,
    discipline: String,
) {
    let ca = visualizacao_materiais::reads(world).active;
    for title in [first, second] {
        seed(world, ca, title, &discipline).await;
    }
}

#[given(regex = r"^não existem disciplinas cadastradas na grade curricular do contexto acadêmico$")]
async fn no_disciplines(world: &mut AppWorld) {
    visualizacao_materiais::reads(world).clear_catalog().await;
}

#[given(regex = r#"^não existem materiais publicados associados à disciplina "([^"]*)"$"#)]
async fn no_materials(world: &mut AppWorld, discipline: String) {
    select_discipline(world, discipline).await;
    assert!(visualizacao_materiais::reads(world).titles().is_empty());
}

#[given(regex = r#"^o estudante está consultando os materiais de "([^"]*)"$"#)]
async fn initial_selection(world: &mut AppWorld, discipline: String) {
    select_discipline(world, discipline).await;
    assert!(!visualizacao_materiais::reads(world).titles().is_empty());
}

#[given(regex = r#"^que o estudante está no "([^"]*)"$"#)]
async fn student_center(world: &mut AppWorld, ca: String) {
    visualizacao_materiais::active_center(world, ca).await;
}

#[when(
    regex = r"^(?:o estudante acessa|acessa novamente) a organização de materiais por disciplina$"
)]
#[when(regex = r"^o estudante retorna à lista de disciplinas$")]
async fn open_catalog(world: &mut AppWorld) {
    let scenario = visualizacao_materiais::reads(world);
    scenario.selected_discipline = None;
    scenario
        .get(format!("{}/disciplines", scenario.root()))
        .await;
}

#[when(regex = r#"^o estudante altera o CA ativo para "([^"]*)"$"#)]
async fn switch_center(world: &mut AppWorld, ca: String) {
    let scenario = visualizacao_materiais::reads(world);
    scenario.active = scenario.ca(&ca);
    open_catalog(world).await;
    assert!(!catalog(world).is_empty());
}

#[when(regex = r#"^(?:o estudante )?consulta os materiais da disciplina "([^"]*)"$"#)]
#[when(regex = r#"^(?:o estudante )?seleciona(?: novamente)? a disciplina "([^"]*)"$"#)]
#[when(regex = r#"^seleciona "([^"]*)"$"#)]
async fn select_discipline(world: &mut AppWorld, name: String) {
    let scenario = visualizacao_materiais::reads(world);
    let discipline = scenario
        .discipline(scenario.active, &name)
        .await
        .expect("disciplina da fixture");
    scenario.selected_discipline = Some(discipline);
    scenario
        .get(format!("{}?disciplineId={discipline}", scenario.root()))
        .await;
}

#[when(regex = r"^o estudante sai da organização de materiais$")]
fn leave_catalog(world: &mut AppWorld) {
    let scenario = visualizacao_materiais::reads(world);
    scenario.response = None;
    scenario.selected_discipline = None;
}

#[when(regex = r#"^seleciona o material "([^"]*)"$"#)]
async fn select_material(world: &mut AppWorld, title: String) {
    let scenario = visualizacao_materiais::reads(world);
    assert!(scenario.titles().contains(&title));
    let id = scenario.id(&title);
    scenario.get(format!("{}/{id}", scenario.root())).await;
    assert_eq!(
        scenario.response().json(StatusCode::OK)["id"],
        id.to_string()
    );
}

#[then(regex = r#"^a disciplina "([^"]*)" é apresentada$"#)]
fn discipline_shown(world: &mut AppWorld, name: String) {
    assert!(catalog(world).iter().any(|item| item["name"] == name));
}

#[then(regex = r#"^a disciplina "([^"]*)" não é apresentada$"#)]
fn discipline_hidden(world: &mut AppWorld, name: String) {
    assert!(!catalog(world).iter().any(|item| item["name"] == name));
}

#[then(regex = r"^as disciplinas da grade curricular são apresentadas para consulta$")]
fn grade_shown(world: &mut AppWorld) {
    let response = catalog(world);
    let mut names: Vec<_> = response
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["Cálculo I", "Física I", "Álgebra Linear"]);
}

#[then(regex = r"^o estudante pode selecionar uma disciplina para visualizar seus materiais$")]
async fn select_from_catalog(world: &mut AppWorld) {
    let response = catalog(world);
    let ids: Vec<uuid::Uuid> = response
        .iter()
        .map(|item| item["id"].as_str().unwrap().parse().unwrap())
        .collect();
    let scenario = visualizacao_materiais::reads(world);
    for id in ids {
        scenario.selected_discipline = Some(id);
        scenario
            .get(format!("{}?disciplineId={id}", scenario.root()))
            .await;
        assert!(scenario.titles().is_empty());
    }
}

#[then(regex = r"^ambos ficam disponíveis na organização da disciplina$")]
fn both_formats_shown(world: &mut AppWorld) {
    let scenario = visualizacao_materiais::reads(world);
    scenario.assert_selected_discipline();
    let response = scenario.response().json(StatusCode::OK);
    let mut formats: Vec<_> = response["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["content"]["type"].as_str().unwrap())
        .collect();
    formats.sort_unstable();
    assert_eq!(formats, ["external_link", "file"]);
}

#[then(regex = r#"^a organização corresponde ao contexto do "([^"]*)"$"#)]
fn organization_in_center(world: &mut AppWorld, ca: String) {
    let scenario = visualizacao_materiais::reads(world);
    assert_eq!(scenario.active, scenario.ca(&ca));
    scenario.assert_selected_discipline();
}

#[then(
    regex = r"^(?:nenhum material é apresentado|o aplicativo informa que não existem materiais disponíveis para essa disciplina)$"
)]
fn empty_selection(world: &mut AppWorld) {
    assert!(visualizacao_materiais::reads(world).titles().is_empty());
}

#[then(
    regex = r"^(?:nenhuma disciplina é apresentada para consulta|o aplicativo informa que não existem disciplinas disponíveis para a organização dos materiais)$"
)]
fn empty_catalog(world: &mut AppWorld) {
    assert!(catalog(world).is_empty());
}

#[then(regex = r#"^o material "([^"]*)" (?:é apresentado|continua associado à disciplina)$"#)]
fn material_shown(world: &mut AppWorld, title: String) {
    let scenario = visualizacao_materiais::reads(world);
    assert!(scenario.titles().contains(&title));
    scenario.assert_selected_discipline();
}

#[then(
    regex = r#"^o material "([^"]*)" não é apresentado(?: nessa consulta| na consulta atual)?$"#
)]
fn material_hidden(world: &mut AppWorld, title: String) {
    assert!(
        !visualizacao_materiais::reads(world)
            .titles()
            .contains(&title)
    );
}

#[then(regex = r#"^os materiais de "([^"]*)" não são apresentados nessa consulta$"#)]
async fn other_discipline_hidden(world: &mut AppWorld, name: String) {
    let scenario = visualizacao_materiais::reads(world);
    let other = scenario
        .discipline(scenario.active, &name)
        .await
        .unwrap()
        .to_string();
    let result = scenario.response().json(StatusCode::OK);
    assert!(
        result["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["disciplineId"] != other)
    );
}

#[then(regex = r#"^são apresentados os materiais associados à disciplina "([^"]*)"$"#)]
async fn results_by_discipline(world: &mut AppWorld, name: String) {
    let scenario = visualizacao_materiais::reads(world);
    let discipline = scenario.discipline(scenario.active, &name).await.unwrap();
    assert_eq!(scenario.selected_discipline, Some(discipline));
    assert_eq!(scenario.titles(), [format!("Resumo de {name}")]);
    scenario.assert_selected_discipline();
}

#[then(regex = r"^permanece disponível para consulta$")]
fn still_listed(world: &mut AppWorld) {
    let scenario = visualizacao_materiais::reads(world);
    assert!(!scenario.titles().is_empty());
    scenario.assert_selected_discipline();
}

#[then(regex = r"^o material selecionado fica disponível para acesso$")]
fn can_access_selected_material(world: &mut AppWorld) {
    let response = visualizacao_materiais::reads(world)
        .response()
        .json(StatusCode::OK);
    assert!(response["content"]["url"].as_str().is_some());
}

#[then(regex = r#"^sua associação com a disciplina "([^"]*)" é mantida$"#)]
async fn selected_material_keeps_discipline(world: &mut AppWorld, name: String) {
    let scenario = visualizacao_materiais::reads(world);
    let id = scenario.discipline(scenario.active, &name).await.unwrap();
    let response = scenario.response().json(StatusCode::OK);
    assert_eq!(response["disciplineId"], id.to_string());
}

#[given(regex = r#"^existe o material arquivado "([^"]*)" associado à disciplina "([^"]*)"$"#)]
async fn archived_material(world: &mut AppWorld, title: String, name: String) {
    let scenario = visualizacao_materiais::reads(world);
    let discipline = scenario.ensure_discipline(scenario.active, &name).await;
    let id = scenario
        .seed_in(scenario.active, discipline, title, false)
        .await;
    scenario.archive(id).await;
}

#[given(regex = r"^o integrante pode alterar a disciplina no CA ativo$")]
async fn manage_active_center(world: &mut AppWorld) {
    let scenario = visualizacao_materiais::reads(world);
    scenario.set_publisher(Some(scenario.active)).await;
}

#[given(regex = r"^o integrante pode alterar a disciplina somente em outro CA$")]
async fn manage_other_center(world: &mut AppWorld) {
    let scenario = visualizacao_materiais::reads(world);
    scenario.set_publisher(Some(1 - scenario.active)).await;
}

async fn change_discipline(world: &mut AppWorld, title: String, name: String, foreign: bool) {
    let scenario = visualizacao_materiais::reads(world);
    let ca = if foreign {
        1 - scenario.active
    } else {
        scenario.active
    };
    let discipline = scenario.discipline(ca, &name).await.unwrap();
    scenario
        .change_discipline(scenario.id(&title), discipline)
        .await;
}

#[when(regex = r#"^esse integrante associa "([^"]*)" à disciplina "([^"]*)"$"#)]
#[when(
    regex = r#"^esse integrante tenta associar "([^"]*)" à disciplina "([^"]*)" sem permissão$"#
)]
async fn change_to_local_discipline(world: &mut AppWorld, title: String, name: String) {
    change_discipline(world, title, name, false).await;
}

#[when(regex = r#"^esse integrante tenta associar "([^"]*)" à disciplina "([^"]*)" de outro CA$"#)]
async fn change_to_foreign_discipline(world: &mut AppWorld, title: String, name: String) {
    change_discipline(world, title, name, true).await;
}

#[then(regex = r"^a alteração da disciplina é confirmada$")]
fn discipline_changed(world: &mut AppWorld) {
    let scenario = visualizacao_materiais::reads(world);
    let result = scenario.response().json(StatusCode::OK);
    assert_eq!(
        result["caId"],
        scenario.fixture.ca[scenario.active].to_string()
    );
    assert_eq!(
        result["disciplineId"],
        scenario.fixture.discipline[scenario.active].to_string()
    );
}

#[then(regex = r"^a alteração é recusada por disciplina incompatível$")]
fn incompatible_discipline_denied(world: &mut AppWorld) {
    let result = visualizacao_materiais::reads(world)
        .response()
        .json(StatusCode::BAD_REQUEST);
    assert_eq!(result["error"]["code"], "invalid_material_discipline");
}

#[then(regex = r"^a alteração é recusada por falta de permissão$")]
fn unauthorized_discipline_change_denied(world: &mut AppWorld) {
    let result = visualizacao_materiais::reads(world)
        .response()
        .json(StatusCode::FORBIDDEN);
    assert_eq!(result["error"]["code"], "material_access_denied");
}

#[then(regex = r#"^o material "([^"]*)" aparece na disciplina "([^"]*)"$"#)]
async fn material_listed_in_discipline(world: &mut AppWorld, title: String, name: String) {
    select_discipline(world, name).await;
    material_shown(world, title);
}

#[then(
    regex = r#"^o material "([^"]*)" (?:deixa de aparecer|fica ausente) na disciplina "([^"]*)"$"#
)]
async fn material_absent_in_discipline(world: &mut AppWorld, title: String, name: String) {
    select_discipline(world, name).await;
    material_hidden(world, title);
}
