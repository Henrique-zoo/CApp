//! Steps compartilhados entre funcionalidades dos cenários de produto.
//!
//! O vocabulário reutilizado precisa de um registro único para evitar definições
//! ambíguas. Este módulo registra essas expressões na coleção do Cucumber usada
//! pela suíte do backend; os módulos de cada funcionalidade mantêm seus passos
//! específicos.
//!
//! Os passos ainda sem automação chamam `pending_step` e falham explicitamente se
//! executados. Ao implementar seu comportamento real, o registro permanece neste
//! módulo e as tags de pendência são removidas dos cenários já automatizados.

use cucumber::{given, then, when};

use backend::modules::mentorship::application::error::ProgramError;

use crate::support::AppWorld;

/// Pendente: estou autenticado como {string}.
#[given(regex = r#"^estou autenticado como "([^"]*)"$"#)]
fn given_estou_autenticado_como_valor(_world: &mut AppWorld, _value_1: String) {
    super::pending_step("estou autenticado como {string}");
}

/// Prepara um material publicado no CA da consulta.
#[given(regex = r#"^existe o material publicado "([^"]*)" nesse CA$"#)]
async fn given_existe_o_material_publicado_valor_nesse_ca(world: &mut AppWorld, title: String) {
    let scenario = super::visualizacao_materiais::reads(world);
    scenario.seed(scenario.active, title, false).await;
}

/// Pendente: não recebeu uma concessão separada de {string}.
#[given(regex = r#"^não recebeu uma concessão separada de "([^"]*)"$"#)]
fn given_nao_recebeu_uma_concessao_separada_de_valor(_world: &mut AppWorld, _value_1: String) {
    super::pending_step("não recebeu uma concessão separada de {string}");
}

/// Pendente: o CA {string} possui os cargos {string} e {string}.
#[given(regex = r#"^o CA "([^"]*)" possui os cargos "([^"]*)" e "([^"]*)"$"#)]
fn given_o_ca_valor_possui_os_cargos_valor_e_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
    _value_3: String,
) {
    super::pending_step("o CA {string} possui os cargos {string} e {string}");
}

/// Registra os três cargos iniciais no Centro Acadêmico informado.
#[given(regex = r#"^o CA "([^"]*)" possui os cargos "([^"]*)", "([^"]*)" e "([^"]*)"$"#)]
async fn given_o_ca_valor_possui_os_cargos_valor_valor_e_valor(
    world: &mut AppWorld,
    ca: String,
    first_role: String,
    second_role: String,
    third_role: String,
) {
    super::criacao_edicao_eventos::academic_center_has_roles(
        world,
        ca,
        first_role,
        second_role,
        third_role,
    )
    .await;
}

/// Pendente: o Centro Acadêmico {string} está cadastrado na UnB.
#[given(regex = r#"^o Centro Acadêmico "([^"]*)" está cadastrado na UnB$"#)]
fn given_o_centro_academico_valor_esta_cadastrado_na_unb(_world: &mut AppWorld, _value_1: String) {
    super::pending_step("o Centro Acadêmico {string} está cadastrado na UnB");
}

/// Pendente: o cargo {string} de {string} não possui integrante vinculado.
#[given(regex = r#"^o cargo "([^"]*)" de "([^"]*)" não possui integrante vinculado$"#)]
fn given_o_cargo_valor_de_valor_nao_possui_integrante_vinculado(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    super::pending_step("o cargo {string} de {string} não possui integrante vinculado");
}

/// Remove a permissão informada do cargo nos Centros Acadêmicos cadastrados.
#[given(regex = r#"^o cargo "([^"]*)" não possui a permissão de "([^"]*)"$"#)]
async fn given_o_cargo_valor_nao_possui_a_permissao_de_valor(
    world: &mut AppWorld,
    role: String,
    permission: String,
) {
    super::criacao_edicao_eventos::role_does_not_have_permission(world, role, permission).await;
}

/// Associa a permissão informada ao cargo nos Centros Acadêmicos cadastrados.
#[given(regex = r#"^o cargo "([^"]*)" possui a permissão de "([^"]*)"$"#)]
async fn given_o_cargo_valor_possui_a_permissao_de_valor(
    world: &mut AppWorld,
    role: String,
    permission: String,
) {
    super::criacao_edicao_eventos::role_has_permission(world, role, permission).await;
}

/// Vincula o estudante ao cargo indicado no Centro Acadêmico.
#[given(regex = r#"^o estudante "([^"]*)" exerce o cargo de "([^"]*)" em "([^"]*)"$"#)]
async fn given_o_estudante_valor_exerce_o_cargo_de_valor_em_valor(
    world: &mut AppWorld,
    student_email: String,
    role: String,
    ca: String,
) {
    super::criacao_edicao_eventos::student_holds_role_in_ca(world, student_email, role, ca).await;
}

/// Garante que o estudante não possua cargo de gestão no CA indicado.
#[given(regex = r#"^o estudante "([^"]*)" não possui cargo de gestão em "([^"]*)"$"#)]
async fn given_o_estudante_valor_nao_possui_cargo_de_gestao_em_valor(
    world: &mut AppWorld,
    student_email: String,
    ca: String,
) {
    super::criacao_edicao_eventos::student_has_no_management_role_in_ca(world, student_email, ca)
        .await;
}

/// Pendente: {string} não possui cargo de gestão em {string}.
#[given(regex = r#"^"([^"]*)" não possui cargo de gestão em "([^"]*)"$"#)]
fn given_valor_nao_possui_cargo_de_gestao_em_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    super::pending_step("{string} não possui cargo de gestão em {string}");
}

/// Pendente: o estudante {string} possui perfil no CApp.
#[given(regex = r#"^o estudante "([^"]*)" possui perfil no CApp$"#)]
fn given_o_estudante_valor_possui_perfil_no_capp(_world: &mut AppWorld, _value_1: String) {
    super::pending_step("o estudante {string} possui perfil no CApp");
}

/// Pendente: o integrante possui a permissão {string} nesse CA.
#[given(regex = r#"^o integrante possui a permissão "([^"]*)" nesse CA$"#)]
fn given_o_integrante_possui_a_permissao_valor_nesse_ca(_world: &mut AppWorld, _value_1: String) {
    super::pending_step("o integrante possui a permissão {string} nesse CA");
}

/// Pendente: possuo a permissão {string} nesse CA.
#[given(regex = r#"^possuo a permissão "([^"]*)" nesse CA$"#)]
fn given_possuo_a_permissao_valor_nesse_ca(_world: &mut AppWorld, _value_1: String) {
    super::pending_step("possuo a permissão {string} nesse CA");
}

/// Pendente: que estou autenticado como {string}.
#[given(regex = r#"^que estou autenticado como "([^"]*)"$"#)]
fn given_que_estou_autenticado_como_valor(_world: &mut AppWorld, _value_1: String) {
    super::pending_step("que estou autenticado como {string}");
}

/// Inicializa o contexto autenticado do estudante no CApp para os cenários de consulta e inscrição em eventos.
#[given(regex = r#"^que estou autenticado no CApp$"#)]
async fn given_que_estou_autenticado_no_capp(world: &mut AppWorld) {
    super::consulta_inscricao_eventos::given_authenticated_in_capp(world).await;
}

/// Pendente: o CA ativo é {string}.
#[given(regex = r#"^o CA ativo é "([^"]*)"$"#)]
fn given_o_ca_ativo_e_valor(_world: &mut AppWorld, _value_1: String) {
    super::pending_step("o CA ativo é {string}");
}

/// Define o Centro Acadêmico ativo na sessão de consulta do estudante.
#[given(regex = r#"^que o CA ativo é "([^"]*)"$"#)]
async fn given_que_o_ca_ativo_e_valor(world: &mut AppWorld, ca_name: String) {
    super::consulta_inscricao_eventos::given_active_ca_is(world, ca_name).await;
}

/// Cadastra o Centro Acadêmico informado no banco isolado do cenário.
#[given(regex = r#"^que o Centro Acadêmico "([^"]*)" está cadastrado na UnB$"#)]
async fn given_que_o_centro_academico_valor_esta_cadastrado_na_unb(
    world: &mut AppWorld,
    ca_name: String,
) {
    super::criacao_edicao_eventos::academic_center_is_registered(world, ca_name).await;
}

/// Pendente: que o cargo {string} de {string} não possui integrante vinculado.
#[given(regex = r#"^que o cargo "([^"]*)" de "([^"]*)" não possui integrante vinculado$"#)]
fn given_que_o_cargo_valor_de_valor_nao_possui_integrante_vinculado(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    super::pending_step("que o cargo {string} de {string} não possui integrante vinculado");
}

/// Pendente: que o estudante {string} possui perfil no CApp.
#[given(regex = r#"^que o estudante "([^"]*)" possui perfil no CApp$"#)]
fn given_que_o_estudante_valor_possui_perfil_no_capp(_world: &mut AppWorld, _value_1: String) {
    super::pending_step("que o estudante {string} possui perfil no CApp");
}

/// Pendente: que o histórico de {string} registra a remoção de {string} do cargo {string}.
#[given(
    regex = r#"^que o histórico de "([^"]*)" registra a remoção de "([^"]*)" do cargo "([^"]*)"$"#
)]
fn given_que_o_historico_de_valor_registra_a_remocao_de_valor_do_cargo_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
    _value_3: String,
) {
    super::pending_step(
        "que o histórico de {string} registra a remoção de {string} do cargo {string}",
    );
}

/// Pendente: a operação é recusada informando que o cargo de Presidente não pode ser excluído.
#[then(
    regex = r#"^a operação é recusada informando que o cargo de Presidente não pode ser excluído$"#
)]
fn then_a_operacao_e_recusada_informando_que_o_cargo_de_presidente_nao_pode_ser_excluido(
    _world: &mut AppWorld,
) {
    super::pending_step(
        "a operação é recusada informando que o cargo de Presidente não pode ser excluído",
    );
}

/// Pendente: a operação é recusada informando que o cargo não existe no CA.
#[then(regex = r#"^a operação é recusada informando que o cargo não existe no CA$"#)]
fn then_a_operacao_e_recusada_informando_que_o_cargo_nao_existe_no_ca(_world: &mut AppWorld) {
    super::pending_step("a operação é recusada informando que o cargo não existe no CA");
}

/// Pendente: a operação é recusada informando que o cargo possui integrante ativo.
#[then(regex = r#"^a operação é recusada informando que o cargo possui integrante ativo$"#)]
fn then_a_operacao_e_recusada_informando_que_o_cargo_possui_integrante_ativo(
    _world: &mut AppWorld,
) {
    super::pending_step("a operação é recusada informando que o cargo possui integrante ativo");
}

/// Verifica que a operação foi recusada por falta de permissão.
///
/// No pareamento manual do apadrinhamento, todas as tentativas em
/// `world.mentorship.pairings` precisam ter sido `Forbidden`. Fora desse
/// contexto, delega à verificação de outcome das operações de eventos.
#[then(regex = r#"^a operação é recusada por falta de permissão$"#)]
async fn then_a_operacao_e_recusada_por_falta_de_permissao(world: &mut AppWorld) {
    if !world.mentorship.pairings.is_empty() {
        for attempt in &world.mentorship.pairings {
            assert!(
                matches!(attempt, Err(ProgramError::Forbidden)),
                "esperava recusa por falta de permissão, mas obteve {attempt:?}"
            );
        }
        return;
    }
    super::criacao_edicao_eventos::operation_is_rejected_for_lack_of_permission(world).await;
}

/// Verifica que o evento informado não aparece na listagem retornada.
#[then(regex = r#"^não vejo "([^"]*)"$"#)]
async fn then_nao_vejo_valor(world: &mut AppWorld, forbidden_title: String) {
    super::consulta_inscricao_eventos::then_do_not_see_event_in_list(world, forbidden_title).await;
}

/// Pendente: o CA {string} deixa de possuir o cargo {string}.
#[then(regex = r#"^o CA "([^"]*)" deixa de possuir o cargo "([^"]*)"$"#)]
fn then_o_ca_valor_deixa_de_possuir_o_cargo_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    super::pending_step("o CA {string} deixa de possuir o cargo {string}");
}

/// Pendente: o CA {string} mantém o cargo {string}.
#[then(regex = r#"^o CA "([^"]*)" mantém o cargo "([^"]*)"$"#)]
fn then_o_ca_valor_mantem_o_cargo_valor(_world: &mut AppWorld, _value_1: String, _value_2: String) {
    super::pending_step("o CA {string} mantém o cargo {string}");
}

/// Verifica que o título do evento aparece na resposta de detalhes.
#[then(regex = r#"^vejo o título "([^"]*)"$"#)]
async fn then_vejo_o_titulo_valor(world: &mut AppWorld, expected_title: String) {
    super::consulta_inscricao_eventos::then_see_event_detail_title(world, expected_title).await;
}

/// Verifica que o evento informado aparece na listagem retornada.
#[then(regex = r#"^vejo "([^"]*)"$"#)]
async fn then_vejo_valor(world: &mut AppWorld, expected_title: String) {
    super::consulta_inscricao_eventos::then_see_event_in_list(world, expected_title).await;
}

/// Verifica que ambos os eventos informados aparecem na listagem retornada.
#[then(regex = r#"^vejo "([^"]*)" e "([^"]*)"$"#)]
async fn then_vejo_valor_e_valor(world: &mut AppWorld, first_title: String, second_title: String) {
    super::consulta_inscricao_eventos::then_see_two_events_in_list(
        world,
        first_title,
        second_title,
    )
    .await;
}

/// Pendente: {string} continua podendo acessar {string} como estudante.
#[then(regex = r#"^"([^"]*)" continua podendo acessar "([^"]*)" como estudante$"#)]
fn then_valor_continua_podendo_acessar_valor_como_estudante(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    super::pending_step("{string} continua podendo acessar {string} como estudante");
}

/// Pendente: {string} deixa de integrar a gestão de {string}.
#[then(regex = r#"^"([^"]*)" deixa de integrar a gestão de "([^"]*)"$"#)]
fn then_valor_deixa_de_integrar_a_gestao_de_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    super::pending_step("{string} deixa de integrar a gestão de {string}");
}

/// Pendente: {string} não passa a integrar a gestão de {string}.
#[then(regex = r#"^"([^"]*)" não passa a integrar a gestão de "([^"]*)"$"#)]
fn then_valor_nao_passa_a_integrar_a_gestao_de_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    super::pending_step("{string} não passa a integrar a gestão de {string}");
}

/// Pendente: {string} permanece com a permissão de {string} em {string}.
#[then(regex = r#"^"([^"]*)" permanece com a permissão de "([^"]*)" em "([^"]*)"$"#)]
fn then_valor_permanece_com_a_permissao_de_valor_em_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
    _value_3: String,
) {
    super::pending_step("{string} permanece com a permissão de {string} em {string}");
}

/// Pendente: {string} permanece no cargo {string} em {string}.
#[then(regex = r#"^"([^"]*)" permanece no cargo "([^"]*)" em "([^"]*)"$"#)]
fn then_valor_permanece_no_cargo_valor_em_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
    _value_3: String,
) {
    super::pending_step("{string} permanece no cargo {string} em {string}");
}

/// Altera o Centro Acadêmico ativo na sessão do estudante.
#[when(regex = r#"^altero o CA ativo para "([^"]*)"$"#)]
async fn when_altero_o_ca_ativo_para_valor(world: &mut AppWorld, ca_name: String) {
    super::consulta_inscricao_eventos::when_switch_active_ca(world, ca_name).await;
}

/// Pendente: o gestor {string} remove {string} da gestão de {string}.
#[when(regex = r#"^o gestor "([^"]*)" remove "([^"]*)" da gestão de "([^"]*)"$"#)]
fn when_o_gestor_valor_remove_valor_da_gestao_de_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
    _value_3: String,
) {
    super::pending_step("o gestor {string} remove {string} da gestão de {string}");
}

/// Pendente: o gestor {string} tenta vincular {string} ao cargo {string} em {string}.
#[when(regex = r#"^o gestor "([^"]*)" tenta vincular "([^"]*)" ao cargo "([^"]*)" em "([^"]*)"$"#)]
fn when_o_gestor_valor_tenta_vincular_valor_ao_cargo_valor_em_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
    _value_3: String,
    _value_4: String,
) {
    super::pending_step("o gestor {string} tenta vincular {string} ao cargo {string} em {string}");
}

/// Solicita a inscrição do estudante autenticado no evento informado.
#[when(regex = r#"^solicito minha inscrição no evento "([^"]*)"$"#)]
async fn when_solicito_minha_inscricao_no_evento_valor(world: &mut AppWorld, title: String) {
    super::consulta_inscricao_eventos::when_request_event_registration(world, title).await;
}

/// Pendente: nenhum vencedor ou posse é produzido.
#[then(regex = r#"^nenhum vencedor ou posse é produzido$"#)]
fn then_nenhum_vencedor_ou_posse_e_produzido(_world: &mut AppWorld) {
    super::pending_step("nenhum vencedor ou posse é produzido");
}
