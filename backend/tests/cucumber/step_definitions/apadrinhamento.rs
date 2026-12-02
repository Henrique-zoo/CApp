//! O programa de apadrinhamento é configurado pelo gestor e o pareamento manual
//! relaciona participantes válidos sob autorização do CA do programa.
//!
//! Os steps da regra de configuração (§ 9.4 e § 9.6) são reais: preparam CA,
//! gestor e programa no PostgreSQL do cenário e exercitam o serviço de
//! configuração com a autorização provisória, sem simular resultados. Os steps
//! do pareamento manual seguem pendentes e chamam `pending_step`, falhando
//! explicitamente se executados. Os passos reutilizados por esses dois grupos
//! (programa configurado e permissões) têm implementação real única.

use cucumber::{given, then, when};

use backend::modules::mentorship::{
    application::error::ProgramError, domain::MatchingStrategy, domain::rules::ParticipationPolicy,
};

use super::pending_step;
use crate::support::{
    AppWorld,
    mentorship::{insert_center, insert_user},
};

/// Permissão que o modelo de acesso atribuirá aos gestores do apadrinhamento.
const MANAGE_PERMISSION: &str = "Gerenciar o apadrinhamento";

/// Cursos representados pelo CA nos cenários de alcance entre cursos.
const REPRESENTED_COURSES: [&str; 2] = ["Ciência da Computação", "Engenharia de Software"];

/// Interpreta o rótulo de estratégia escrito no cenário.
fn strategy(label: &str) -> MatchingStrategy {
    match label {
        "manual" => MatchingStrategy::Manual,
        "criteria" => MatchingStrategy::Criteria,
        "secrets" => MatchingStrategy::Secrets,
        "neural" => MatchingStrategy::Neural,
        other => panic!("estratégia desconhecida no cenário: {other}"),
    }
}

/// Confere que o cenário se refere à permissão provisória de apadrinhamento.
fn assert_manage_permission(permission: &str) {
    assert_eq!(
        permission, MANAGE_PERMISSION,
        "só a permissão de gerenciar o apadrinhamento é modelada"
    );
}

/// Passo final comum: o resultado precisa ser uma recusa do tipo pedido.
#[track_caller]
fn assert_refusal(world: &AppWorld, expected: impl FnOnce(&ProgramError) -> bool, what: &str) {
    match world.mentorship.outcome() {
        Err(error) if expected(error) => {}
        other => panic!("esperava {what}, mas obteve {other:?}"),
    }
}

/// Pendente: existe uma pessoa que não está inscrita no programa.
#[given(regex = r#"^existe uma pessoa que não está inscrita no programa$"#)]
fn given_existe_uma_pessoa_que_nao_esta_inscrita_no_programa(_world: &mut AppWorld) {
    pending_step("existe uma pessoa que não está inscrita no programa");
}

/// Pendente: existem participantes com inscrição válida no programa.
#[given(regex = r#"^existem participantes com inscrição válida no programa$"#)]
fn given_existem_participantes_com_inscricao_valida_no_programa(_world: &mut AppWorld) {
    pending_step("existem participantes com inscrição válida no programa");
}

/// O gestor é quem criou o CA e o programa, a regra provisória da permissão.
#[given(regex = r#"^o gestor possui a permissão "([^"]*)" no CA do programa$"#)]
async fn given_o_gestor_possui_a_permissao_valor_no_ca_do_programa(
    world: &mut AppWorld,
    permission: String,
) {
    assert_manage_permission(&permission);
    world.mentorship.actor = world.mentorship.owner;
    world.mentorship.program_id();
}

/// Integrante sem vínculo com a criação do CA nem do programa.
#[given(regex = r#"^o integrante da gestão não possui a permissão "([^"]*)" nesse CA$"#)]
async fn given_o_integrante_da_gestao_nao_possui_a_permissao_valor_nesse_ca(
    world: &mut AppWorld,
    permission: String,
) {
    assert_manage_permission(&permission);
    world.mentorship.program_id();
    let member = insert_user(world.database_pool()).await;
    world.mentorship.actor = Some(member);
}

/// Integrante que gere outro CA, mas não o do programa.
#[given(regex = r#"^o integrante possui a permissão "([^"]*)" somente em outro CA$"#)]
async fn given_o_integrante_possui_a_permissao_valor_somente_em_outro_ca(
    world: &mut AppWorld,
    permission: String,
) {
    assert_manage_permission(&permission);
    world.mentorship.program_id();
    let pool = world.database_pool().clone();
    let member = insert_user(&pool).await;
    insert_center(&pool, member).await;
    world.mentorship.actor = Some(member);
}

/// Programa em rascunho no CA do gestor, com manual, dois padrinhos e outros cursos.
#[given(regex = r#"^que o programa de apadrinhamento está configurado$"#)]
async fn given_que_o_programa_de_apadrinhamento_esta_configurado(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.prepare_program(&pool).await;
}

/// Pendente: a associação entre os dois participantes é registrada.
#[then(regex = r#"^a associação entre os dois participantes é registrada$"#)]
fn then_a_associacao_entre_os_dois_participantes_e_registrada(_world: &mut AppWorld) {
    pending_step("a associação entre os dois participantes é registrada");
}

/// Pendente: a seleção é recusada.
#[then(regex = r#"^a seleção é recusada$"#)]
fn then_a_selecao_e_recusada(_world: &mut AppWorld) {
    pending_step("a seleção é recusada");
}

/// Pendente: nenhum pareamento é registrado.
#[then(regex = r#"^nenhum pareamento é registrado$"#)]
fn then_nenhum_pareamento_e_registrado(_world: &mut AppWorld) {
    pending_step("nenhum pareamento é registrado");
}

/// Pendente: nenhum pareamento é registrado com essa pessoa.
#[then(regex = r#"^nenhum pareamento é registrado com essa pessoa$"#)]
fn then_nenhum_pareamento_e_registrado_com_essa_pessoa(_world: &mut AppWorld) {
    pending_step("nenhum pareamento é registrado com essa pessoa");
}

/// Pendente: o gestor é informado de que precisa selecionar os dois participantes.
#[then(regex = r#"^o gestor é informado de que precisa selecionar os dois participantes$"#)]
fn then_o_gestor_e_informado_de_que_precisa_selecionar_os_dois_participantes(
    _world: &mut AppWorld,
) {
    pending_step("o gestor é informado de que precisa selecionar os dois participantes");
}

/// Pendente: o pareamento fica disponível na organização do programa.
#[then(regex = r#"^o pareamento fica disponível na organização do programa$"#)]
fn then_o_pareamento_fica_disponivel_na_organizacao_do_programa(_world: &mut AppWorld) {
    pending_step("o pareamento fica disponível na organização do programa");
}

/// Pendente: o pareamento não é registrado.
#[then(regex = r#"^o pareamento não é registrado$"#)]
fn then_o_pareamento_nao_e_registrado(_world: &mut AppWorld) {
    pending_step("o pareamento não é registrado");
}

/// Pendente: os pareamentos do programa permanecem inalterados.
#[then(regex = r#"^os pareamentos do programa permanecem inalterados$"#)]
fn then_os_pareamentos_do_programa_permanecem_inalterados(_world: &mut AppWorld) {
    pending_step("os pareamentos do programa permanecem inalterados");
}

/// Pendente: associa outro participante como afilhado.
#[when(regex = r#"^associa outro participante como afilhado$"#)]
fn when_associa_outro_participante_como_afilhado(_world: &mut AppWorld) {
    pending_step("associa outro participante como afilhado");
}

/// Pendente: ele seleciona um participante como padrinho.
#[when(regex = r#"^ele seleciona um participante como padrinho$"#)]
fn when_ele_seleciona_um_participante_como_padrinho(_world: &mut AppWorld) {
    pending_step("ele seleciona um participante como padrinho");
}

/// Pendente: ele tenta confirmar o pareamento sem selecionar um padrinho ou um afilhado.
#[when(regex = r#"^ele tenta confirmar o pareamento sem selecionar um padrinho ou um afilhado$"#)]
fn when_ele_tenta_confirmar_o_pareamento_sem_selecionar_um_padrinho_ou_um_afilhado(
    _world: &mut AppWorld,
) {
    pending_step("ele tenta confirmar o pareamento sem selecionar um padrinho ou um afilhado");
}

/// Pendente: ele tenta selecionar essa pessoa como padrinho ou afilhado.
#[when(regex = r#"^ele tenta selecionar essa pessoa como padrinho ou afilhado$"#)]
fn when_ele_tenta_selecionar_essa_pessoa_como_padrinho_ou_afilhado(_world: &mut AppWorld) {
    pending_step("ele tenta selecionar essa pessoa como padrinho ou afilhado");
}

/// Pendente: tenta confirmar um pareamento manual.
#[when(regex = r#"^tenta confirmar um pareamento manual$"#)]
fn when_tenta_confirmar_um_pareamento_manual(_world: &mut AppWorld) {
    pending_step("tenta confirmar um pareamento manual");
}

/// Pendente: tenta confirmar um pareamento manual neste programa.
#[when(regex = r#"^tenta confirmar um pareamento manual neste programa$"#)]
fn when_tenta_confirmar_um_pareamento_manual_neste_programa(_world: &mut AppWorld) {
    pending_step("tenta confirmar um pareamento manual neste programa");
}

/// Define a estratégia ativa e guarda o resultado para as verificações.
#[when(regex = r#"^ele define a estratégia ativa como "([^"]*)"$"#)]
async fn when_ele_define_a_estrategia_ativa_como_valor(world: &mut AppWorld, label: String) {
    let pool = world.database_pool().clone();
    let strategy = strategy(&label);
    world
        .mentorship
        .reconfigure(&pool, |config| config.matching_strategy = strategy)
        .await;
}

/// Define o limite de padrinhos por calouro, inclusive valores inválidos.
#[when(regex = r#"^ele define o máximo de padrinhos por calouro como (-?\d+)$"#)]
async fn when_ele_define_o_maximo_de_padrinhos_por_calouro_como_valor(
    world: &mut AppWorld,
    mentors: i32,
) {
    let pool = world.database_pool().clone();
    world
        .mentorship
        .reconfigure(&pool, |config| config.mentors_per_mentee = mentors)
        .await;
}

/// Liga o alcance multicurso.
#[when(regex = r#"^ele define que o programa aceita veteranos de outros cursos$"#)]
async fn when_ele_define_que_o_programa_aceita_veteranos_de_outros_cursos(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world
        .mentorship
        .reconfigure(&pool, |config| config.allow_other_courses = true)
        .await;
}

/// Desliga o alcance multicurso.
#[when(
    regex = r#"^ele define que o programa só aceita veteranos dos cursos representados pelo CA$"#
)]
async fn when_ele_define_que_o_programa_so_aceita_veteranos_dos_cursos_representados(
    world: &mut AppWorld,
) {
    let pool = world.database_pool().clone();
    world
        .mentorship
        .reconfigure(&pool, |config| config.allow_other_courses = false)
        .await;
}

/// Tenta uma alteração qualquer, válida, na identidade do ator do cenário.
#[when(regex = r#"^tenta alterar a configuração do programa$"#)]
async fn when_tenta_alterar_a_configuracao_do_programa(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world
        .mentorship
        .reconfigure(&pool, |config| {
            config.name = "Programa alterado sem permissão".into();
            config.mentors_per_mentee = 9;
            config.allow_other_courses = false;
        })
        .await;
}

/// Tenta ler a configuração na identidade do ator.
#[when(regex = r#"^tenta consultar a configuração do programa$"#)]
async fn when_tenta_consultar_a_configuracao_do_programa(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.consulted = Some(world.mentorship.read_as_actor(&pool).await);
}

/// A estratégia gravada é a informada, e a alteração foi aceita.
#[then(regex = r#"^a configuração do programa registra a estratégia "([^"]*)"$"#)]
async fn then_a_configuracao_do_programa_registra_a_estrategia_valor(
    world: &mut AppWorld,
    label: String,
) {
    assert!(
        world.mentorship.outcome().is_ok(),
        "{:?}",
        world.mentorship.outcome()
    );
    let stored = world.mentorship.stored(world.database_pool()).await;
    assert_eq!(stored.matching_strategy(), strategy(&label));
}

/// O limite gravado é o informado, e a alteração foi aceita.
#[then(
    regex = r#"^a configuração do programa registra o máximo de padrinhos por calouro como (\d+)$"#
)]
async fn then_a_configuracao_do_programa_registra_o_maximo_de_padrinhos_por_calouro(
    world: &mut AppWorld,
    mentors: i32,
) {
    assert!(
        world.mentorship.outcome().is_ok(),
        "{:?}",
        world.mentorship.outcome()
    );
    let stored = world.mentorship.stored(world.database_pool()).await;
    assert_eq!(stored.mentors_per_mentee(), mentors);
    assert_eq!(
        ParticipationPolicy::for_program(&stored).max_mentors_per_mentee(),
        mentors
    );
}

/// O programa grava o alcance multicurso ligado.
#[then(regex = r#"^a configuração do programa registra que aceita veteranos de outros cursos$"#)]
async fn then_a_configuracao_do_programa_registra_que_aceita_outros_cursos(world: &mut AppWorld) {
    assert!(
        world.mentorship.outcome().is_ok(),
        "{:?}",
        world.mentorship.outcome()
    );
    let stored = world.mentorship.stored(world.database_pool()).await;
    assert!(stored.allow_other_courses());
}

/// O programa grava o alcance multicurso desligado.
#[then(
    regex = r#"^a configuração do programa registra que aceita apenas veteranos dos cursos representados$"#
)]
async fn then_a_configuracao_do_programa_registra_que_aceita_apenas_cursos_representados(
    world: &mut AppWorld,
) {
    assert!(
        world.mentorship.outcome().is_ok(),
        "{:?}",
        world.mentorship.outcome()
    );
    let stored = world.mentorship.stored(world.database_pool()).await;
    assert!(!stored.allow_other_courses());
}

/// A estratégia existe no tipo, mas o serviço a recusa no MVP.
#[then(regex = r#"^a configuração é recusada porque a estratégia ainda não está disponível$"#)]
async fn then_a_configuracao_e_recusada_porque_a_estrategia_nao_esta_disponivel(
    world: &mut AppWorld,
) {
    assert_refusal(
        world,
        |error| matches!(error, ProgramError::StrategyUnavailable(_)),
        "estratégia indisponível",
    );
}

/// Valor fora das regras do domínio.
#[then(regex = r#"^a configuração é recusada por ser inválida$"#)]
async fn then_a_configuracao_e_recusada_por_ser_invalida(world: &mut AppWorld) {
    assert_refusal(
        world,
        |error| matches!(error, ProgramError::InvalidConfiguration),
        "configuração inválida",
    );
}

/// A autorização provisória recusou o ator.
#[then(regex = r#"^a alteração é recusada por falta de permissão no CA do programa$"#)]
async fn then_a_alteracao_e_recusada_por_falta_de_permissao_no_ca_do_programa(
    world: &mut AppWorld,
) {
    assert_refusal(
        world,
        |error| matches!(error, ProgramError::Forbidden),
        "recusa por falta de permissão",
    );
}

/// A autorização provisória também recusa a leitura.
#[then(regex = r#"^a consulta é recusada por falta de permissão no CA do programa$"#)]
async fn then_a_consulta_e_recusada_por_falta_de_permissao_no_ca_do_programa(world: &mut AppWorld) {
    match world.mentorship.consulted.as_ref() {
        Some(Err(ProgramError::Forbidden)) => {}
        other => panic!("esperava recusa por falta de permissão, mas obteve {other:?}"),
    }
}

/// Recusas não gravam nada: o programa é idêntico ao de antes da tentativa.
#[then(regex = r#"^a configuração do programa permanece inalterada$"#)]
async fn then_a_configuracao_do_programa_permanece_inalterada(world: &mut AppWorld) {
    let stored = world.mentorship.stored(world.database_pool()).await;
    let before = world
        .mentorship
        .baseline
        .as_ref()
        .expect("deveria haver uma fotografia anterior");

    assert_eq!(stored.name(), before.name());
    assert_eq!(stored.status(), before.status());
    assert_eq!(stored.matching_strategy(), before.matching_strategy());
    assert_eq!(stored.mentors_per_mentee(), before.mentors_per_mentee());
    assert_eq!(stored.allow_other_courses(), before.allow_other_courses());
    assert_eq!(stored.starts_at(), before.starts_at());
    assert_eq!(stored.ends_at(), before.ends_at());
}

/// A reconfiguração só informa o que merece revisão; nada retroage.
#[then(
    regex = r#"^o gestor é informado de que os participantes e vínculos existentes não são alterados$"#
)]
async fn then_o_gestor_e_informado_de_que_participantes_e_vinculos_nao_sao_alterados(
    world: &mut AppWorld,
) {
    let configured = world
        .mentorship
        .outcome()
        .as_ref()
        .expect("a alteração deveria ter sido aceita");

    assert!(configured.effect.requires_existing_review());
    assert!(
        configured.effect.mentors_per_mentee_reduced()
            || configured.effect.other_courses_disabled()
    );
}

/// Política do programa gravado aceita um veterano de curso não representado.
#[then(regex = r#"^um veterano de outro curso pode se inscrever como padrinho$"#)]
async fn then_um_veterano_de_outro_curso_pode_se_inscrever_como_padrinho(world: &mut AppWorld) {
    let stored = world.mentorship.stored(world.database_pool()).await;

    assert!(
        ParticipationPolicy::for_program(&stored)
            .can_enroll_mentor(&REPRESENTED_COURSES, "Direito")
    );
}

/// Política do programa gravado recusa um veterano de curso não representado.
#[then(regex = r#"^um veterano de outro curso não pode se inscrever como padrinho$"#)]
async fn then_um_veterano_de_outro_curso_nao_pode_se_inscrever_como_padrinho(world: &mut AppWorld) {
    let stored = world.mentorship.stored(world.database_pool()).await;

    assert!(
        !ParticipationPolicy::for_program(&stored)
            .can_enroll_mentor(&REPRESENTED_COURSES, "Direito")
    );
}

/// Veterano de curso do CA continua aceito mesmo sem o alcance multicurso.
#[then(regex = r#"^um veterano de um curso representado pelo CA pode se inscrever como padrinho$"#)]
async fn then_um_veterano_de_curso_representado_pode_se_inscrever_como_padrinho(
    world: &mut AppWorld,
) {
    let stored = world.mentorship.stored(world.database_pool()).await;

    assert!(
        ParticipationPolicy::for_program(&stored)
            .can_enroll_mentor(&REPRESENTED_COURSES, "ciência da computação")
    );
}
