//! O programa de apadrinhamento é configurado pelo gestor, os estudantes se
//! inscrevem nele e o pareamento manual relaciona participantes válidos sob
//! autorização do CA do programa.
//!
//! Os steps das regras de configuração (§ 9.4 e § 9.6), de inscrição (§ 9.1) e de
//! pareamento manual (§ 9.2) são reais: preparam CA, gestor, programa e
//! estudantes verificados no PostgreSQL do cenário e exercitam os serviços de
//! configuração, de inscrição e de pareamento com a autorização provisória, sem
//! simular resultados. Os passos reutilizados pelos três grupos (programa
//! configurado e permissões) têm implementação real única. A recusa genérica por
//! falta de permissão (`a operação é recusada por falta de permissão`) é
//! compartilhada com outras features e fica em `shared_steps`.

use cucumber::{given, then, when};

use backend::modules::mentorship::{
    application::error::{NotEligibleReason, PairingRefusal, ProgramError},
    domain::{
        MatchingStrategy, MentorshipParticipantRole, MentorshipParticipantStatus,
        entities::MentorshipMatch, rules::ParticipationPolicy,
    },
};
use uuid::Uuid;

use crate::support::{AppWorld, mentorship};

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

/// Interpreta o papel escrito no cenário.
fn role(label: &str) -> MentorshipParticipantRole {
    MentorshipParticipantRole::parse(Some(label))
        .unwrap_or_else(|| panic!("papel desconhecido no cenário: {label}"))
}

/// Passo final comum: o resultado precisa ser uma recusa do tipo pedido.
#[track_caller]
fn assert_refusal(world: &AppWorld, expected: impl FnOnce(&ProgramError) -> bool, what: &str) {
    match world.mentorship.outcome() {
        Err(error) if expected(error) => {}
        other => panic!("esperava {what}, mas obteve {other:?}"),
    }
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
    let member = mentorship::insert_user(world.database_pool()).await;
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
    let member = mentorship::insert_user(&pool).await;
    mentorship::insert_center(&pool, member).await;
    world.mentorship.actor = Some(member);
}

/// Programa em rascunho no CA do gestor, com manual, dois padrinhos e outros cursos.
#[given(regex = r#"^que o programa de apadrinhamento está configurado$"#)]
async fn given_que_o_programa_de_apadrinhamento_esta_configurado(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.prepare_program(&pool).await;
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

// --- Inscrição e gerenciamento de participantes (§ 9.1) ---------------------------

/// Resultado de uma operação de inscrição que precisa ter sido recusada com `expected`.
#[track_caller]
fn assert_refused<T: std::fmt::Debug>(
    result: Option<&Result<T, ProgramError>>,
    expected: impl FnOnce(&ProgramError) -> bool,
    what: &str,
) {
    match result {
        Some(Err(error)) if expected(error) => {}
        other => panic!("esperava {what}, mas obteve {other:?}"),
    }
}

/// Abre o programa configurado para receber inscrições.
#[given(regex = r#"^que o programa está aberto para inscrições$"#)]
async fn given_que_o_programa_esta_aberto_para_inscricoes(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.open_program(&pool).await;
}

/// Rascunho é o estado inicial; encerrado passa por aberto.
#[given(regex = r#"^que o programa está (em rascunho|encerrado)$"#)]
async fn given_que_o_programa_esta_em_situacao(world: &mut AppWorld, situation: String) {
    let pool = world.database_pool().clone();
    world.mentorship.program_id();
    if situation == "encerrado" {
        world.mentorship.close_program(&pool).await;
    }
}

/// O CA do programa representa o curso informado.
#[given(regex = r#"^que o CA representa o curso "([^"]*)"$"#)]
async fn given_que_o_ca_representa_o_curso_valor(world: &mut AppWorld, course: String) {
    let pool = world.database_pool().clone();
    world.mentorship.represent_course(&pool, &course).await;
}

/// O gestor restringe o programa aos cursos do CA antes de abri-lo.
#[given(regex = r#"^que o programa aceita apenas veteranos dos cursos representados pelo CA$"#)]
async fn given_que_o_programa_aceita_apenas_veteranos_dos_cursos_representados(
    world: &mut AppWorld,
) {
    let pool = world.database_pool().clone();
    world.mentorship.set_allow_other_courses(&pool, false).await;
}

/// O gestor amplia o programa a veteranos de outros cursos antes de abri-lo.
#[given(regex = r#"^que o programa aceita veteranos de outros cursos$"#)]
async fn given_que_o_programa_aceita_veteranos_de_outros_cursos(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.set_allow_other_courses(&pool, true).await;
}

/// Estudante com verificação institucional válida no curso, na instituição do CA.
#[given(regex = r#"^existe uma pessoa com verificação estudantil válida no curso "([^"]*)"$"#)]
async fn given_existe_uma_pessoa_com_verificacao_estudantil_valida_no_curso(
    world: &mut AppWorld,
    course: String,
) {
    let pool = world.database_pool().clone();
    let person = world.mentorship.insert_student(&pool, &course).await;
    world.mentorship.candidate = Some(person);
}

/// Conta provisionada que nunca passou pela verificação institucional.
#[given(regex = r#"^existe uma pessoa sem verificação estudantil válida$"#)]
async fn given_existe_uma_pessoa_sem_verificacao_estudantil_valida(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.program_id();
    let person = mentorship::insert_user(&pool).await;
    world.mentorship.candidate = Some(person);
}

/// A pessoa já tem inscrição ativa, feita pelo serviço de inscrição.
#[given(regex = r#"^essa pessoa está inscrita como "([^"]*)"$"#)]
async fn given_essa_pessoa_esta_inscrita_como_papel(world: &mut AppWorld, label: String) {
    let pool = world.database_pool().clone();
    world.mentorship.enroll_candidate(&pool, role(&label)).await;
    let enrolled = world
        .mentorship
        .enrollment
        .as_ref()
        .expect("a inscrição deveria ter sido tentada");
    assert!(
        enrolled.is_ok(),
        "a inscrição preparada deveria ser aceita: {enrolled:?}"
    );
}

/// Um calouro de Medicina e um veterano de Ciência da Computação, curso do CA.
#[given(regex = r#"^existem um calouro e um veterano inscritos no programa$"#)]
async fn given_existem_um_calouro_e_um_veterano_inscritos_no_programa(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world
        .mentorship
        .represent_course(&pool, REPRESENTED_COURSES[0])
        .await;
    let mentee = world.mentorship.insert_student(&pool, "Medicina").await;
    let mentor = world
        .mentorship
        .insert_student(&pool, REPRESENTED_COURSES[0])
        .await;

    world.mentorship.mentee = Some(
        world
            .mentorship
            .enroll(&pool, mentee, MentorshipParticipantRole::Calouro)
            .await
            .expect("a inscrição do calouro deveria ser aceita"),
    );
    world.mentorship.mentor = Some(
        world
            .mentorship
            .enroll(&pool, mentor, MentorshipParticipantRole::Veterano)
            .await
            .expect("a inscrição do veterano deveria ser aceita"),
    );
}

/// A pessoa declara o papel e tenta se inscrever.
#[when(regex = r#"^essa pessoa se inscreve como "([^"]*)"$"#)]
async fn when_essa_pessoa_se_inscreve_como_papel(world: &mut AppWorld, label: String) {
    let pool = world.database_pool().clone();
    world.mentorship.enroll_candidate(&pool, role(&label)).await;
}

/// A pessoa sai do programa em que está inscrita.
#[when(regex = r#"^essa pessoa sai do programa$"#)]
async fn when_essa_pessoa_sai_do_programa(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.leave_candidate(&pool).await;
}

/// A pessoa consulta os programas abertos do CA.
#[when(regex = r#"^essa pessoa consulta os programas abertos do CA$"#)]
async fn when_essa_pessoa_consulta_os_programas_abertos_do_ca(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world
        .mentorship
        .list_open_programs_of_candidate(&pool)
        .await;
}

/// O gestor lista todos os participantes.
#[when(regex = r#"^ele lista os participantes do programa$"#)]
async fn when_ele_lista_os_participantes_do_programa(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.list_as_actor(&pool, None).await;
}

/// O gestor lista os participantes de um papel.
#[when(regex = r#"^ele lista os participantes do programa com o papel "([^"]*)"$"#)]
async fn when_ele_lista_os_participantes_do_programa_com_o_papel(
    world: &mut AppWorld,
    label: String,
) {
    let pool = world.database_pool().clone();
    world
        .mentorship
        .list_as_actor(&pool, Some(role(&label)))
        .await;
}

/// Quem não pode gerir tenta listar, na identidade do ator do cenário.
#[when(regex = r#"^tenta listar os participantes do programa$"#)]
async fn when_tenta_listar_os_participantes_do_programa(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.list_as_actor(&pool, None).await;
}

/// O gestor retira o veterano.
#[when(regex = r#"^ele retira o veterano do programa$"#)]
async fn when_ele_retira_o_veterano_do_programa(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    let mentor = world
        .mentorship
        .mentor
        .as_ref()
        .expect("o veterano deveria estar inscrito")
        .id();
    world.mentorship.remove_as_actor(&pool, mentor).await;
}

/// Quem não pode gerir tenta retirar o calouro, na identidade do ator do cenário.
#[when(regex = r#"^tenta retirar um participante do programa$"#)]
async fn when_tenta_retirar_um_participante_do_programa(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    let mentee = world
        .mentorship
        .mentee
        .as_ref()
        .expect("o calouro deveria estar inscrito")
        .id();
    world.mentorship.remove_as_actor(&pool, mentee).await;
}

/// A inscrição foi aceita, ativa, com o papel declarado e gravada no banco.
#[then(regex = r#"^a inscrição é registrada como ativa com o papel "([^"]*)"$"#)]
async fn then_a_inscricao_e_registrada_como_ativa_com_o_papel(world: &mut AppWorld, label: String) {
    let enrolled = match world.mentorship.enrollment.as_ref() {
        Some(Ok(participant)) => participant.clone(),
        other => panic!("esperava inscrição aceita, mas obteve {other:?}"),
    };
    assert_eq!(enrolled.role(), role(&label));
    assert_eq!(enrolled.status(), MentorshipParticipantStatus::Active);
    assert_eq!(enrolled.left_at(), None);
    assert!(!enrolled.include_other_courses_in_quiz());

    let stored = world
        .mentorship
        .stored_participation(world.database_pool(), world.mentorship.candidate())
        .await
        .expect("a inscrição deveria estar gravada");
    assert_eq!(stored.id(), enrolled.id());
    assert_eq!(stored.role(), role(&label));
    assert_eq!(stored.status(), MentorshipParticipantStatus::Active);
}

/// O vínculo acadêmico gravado tem o curso comprovado pela verificação.
#[then(regex = r#"^o vínculo acadêmico da pessoa é registrado no curso "([^"]*)"$"#)]
async fn then_o_vinculo_academico_da_pessoa_e_registrado_no_curso(
    world: &mut AppWorld,
    course: String,
) {
    let stored = world
        .mentorship
        .stored_participation(world.database_pool(), world.mentorship.candidate())
        .await
        .expect("a inscrição deveria estar gravada");

    assert_eq!(
        world
            .mentorship
            .enrollment_course(world.database_pool(), &stored)
            .await,
        course
    );
}

/// Veterano fora do alcance do programa.
#[then(regex = r#"^a inscrição é recusada porque o curso da pessoa não é aceito no programa$"#)]
async fn then_a_inscricao_e_recusada_porque_o_curso_nao_e_aceito(world: &mut AppWorld) {
    assert_refused(
        world.mentorship.enrollment.as_ref(),
        |error| {
            matches!(
                error,
                ProgramError::NotEligible(NotEligibleReason::CourseNotAllowed)
            )
        },
        "recusa por curso fora do alcance do programa",
    );
}

/// Sem verificação estudantil vigente na instituição do CA.
#[then(regex = r#"^a inscrição é recusada porque a pessoa não tem verificação estudantil válida$"#)]
async fn then_a_inscricao_e_recusada_porque_nao_ha_verificacao_estudantil(world: &mut AppWorld) {
    assert_refused(
        world.mentorship.enrollment.as_ref(),
        |error| {
            matches!(
                error,
                ProgramError::NotEligible(NotEligibleReason::NotVerifiedStudent)
            )
        },
        "recusa por falta de verificação estudantil",
    );
}

/// Rascunho, encerrado ou fora da vigência.
#[then(regex = r#"^a inscrição é recusada porque o programa não está aceitando inscrições$"#)]
async fn then_a_inscricao_e_recusada_porque_o_programa_nao_aceita_inscricoes(world: &mut AppWorld) {
    assert_refused(
        world.mentorship.enrollment.as_ref(),
        |error| matches!(error, ProgramError::EnrollmentClosed),
        "recusa porque o programa não aceita inscrições",
    );
}

/// Já existe inscrição da pessoa, de qualquer papel.
#[then(regex = r#"^a inscrição é recusada porque a pessoa já está inscrita$"#)]
async fn then_a_inscricao_e_recusada_porque_a_pessoa_ja_esta_inscrita(world: &mut AppWorld) {
    assert_refused(
        world.mentorship.enrollment.as_ref(),
        |error| matches!(error, ProgramError::AlreadyEnrolled),
        "recusa por inscrição duplicada",
    );
}

/// Recusas não gravam inscrição.
#[then(regex = r#"^nenhuma inscrição da pessoa é registrada$"#)]
async fn then_nenhuma_inscricao_da_pessoa_e_registrada(world: &mut AppWorld) {
    let stored = world
        .mentorship
        .stored_participation(world.database_pool(), world.mentorship.candidate())
        .await;

    assert!(stored.is_none(), "não deveria haver inscrição: {stored:?}");
    assert_eq!(
        world
            .mentorship
            .participant_count(world.database_pool())
            .await,
        0
    );
}

/// A inscrição duplicada não criou uma segunda linha e manteve o papel original.
#[then(regex = r#"^continua existindo uma única inscrição da pessoa no programa$"#)]
async fn then_continua_existindo_uma_unica_inscricao_da_pessoa_no_programa(world: &mut AppWorld) {
    let stored = world
        .mentorship
        .stored_participation(world.database_pool(), world.mentorship.candidate())
        .await
        .expect("a inscrição original deveria continuar gravada");

    assert_eq!(stored.role(), MentorshipParticipantRole::Calouro);
    assert_eq!(stored.status(), MentorshipParticipantStatus::Active);
    assert_eq!(
        world
            .mentorship
            .participant_count(world.database_pool())
            .await,
        1
    );
}

/// A saída mantém a linha, agora inativa e com data de saída.
#[then(regex = r#"^a inscrição da pessoa fica inativa e permanece no histórico$"#)]
async fn then_a_inscricao_da_pessoa_fica_inativa_e_permanece_no_historico(world: &mut AppWorld) {
    let left = match world.mentorship.leaving.as_ref() {
        Some(Ok(participant)) => participant.clone(),
        other => panic!("esperava saída aceita, mas obteve {other:?}"),
    };
    assert_eq!(left.status(), MentorshipParticipantStatus::Inactive);
    assert!(left.left_at().is_some());

    let stored = world
        .mentorship
        .stored_participation(world.database_pool(), world.mentorship.candidate())
        .await
        .expect("a inscrição deveria permanecer como histórico");
    assert_eq!(stored.id(), left.id());
    assert_eq!(stored.status(), MentorshipParticipantStatus::Inactive);
    assert_eq!(stored.left_at(), left.left_at());
}

/// O papel é imutável e a unicidade vale após a saída: não há nova inscrição.
#[then(regex = r#"^a pessoa não consegue se inscrever novamente neste programa$"#)]
async fn then_a_pessoa_nao_consegue_se_inscrever_novamente_neste_programa(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    for role in [
        MentorshipParticipantRole::Calouro,
        MentorshipParticipantRole::Veterano,
    ] {
        world.mentorship.enroll_candidate(&pool, role).await;
        assert_refused(
            world.mentorship.enrollment.as_ref(),
            |error| matches!(error, ProgramError::AlreadyEnrolled),
            "recusa por inscrição existente após a saída",
        );
    }
}

/// O programa aberto aparece para a pessoa verificada.
#[then(regex = r#"^o programa aparece entre os programas abertos da pessoa$"#)]
async fn then_o_programa_aparece_entre_os_programas_abertos_da_pessoa(world: &mut AppWorld) {
    let programs = match world.mentorship.open_programs.as_ref() {
        Some(Ok(programs)) => programs,
        other => panic!("esperava a lista de programas abertos, mas obteve {other:?}"),
    };

    assert_eq!(programs.len(), 1);
    assert_eq!(programs[0].id(), world.mentorship.program_id());
}

/// Sem verificação estudantil a lista de programas não é exposta.
#[then(regex = r#"^a consulta é recusada porque a pessoa não tem verificação estudantil válida$"#)]
async fn then_a_consulta_e_recusada_porque_a_pessoa_nao_tem_verificacao_estudantil(
    world: &mut AppWorld,
) {
    assert_refused(
        world.mentorship.open_programs.as_ref(),
        |error| {
            matches!(
                error,
                ProgramError::NotEligible(NotEligibleReason::NotVerifiedStudent)
            )
        },
        "recusa da consulta por falta de verificação estudantil",
    );
}

/// A listagem do gestor traz os dois participantes com o curso do vínculo.
#[then(regex = r#"^a lista traz o calouro e o veterano com o curso de cada um$"#)]
async fn then_a_lista_traz_o_calouro_e_o_veterano_com_o_curso_de_cada_um(world: &mut AppWorld) {
    let listing = match world.mentorship.listing.as_ref() {
        Some(Ok(listing)) => listing,
        other => panic!("esperava a listagem de participantes, mas obteve {other:?}"),
    };
    let mentee = world.mentorship.mentee.as_ref().expect("calouro inscrito");
    let mentor = world.mentorship.mentor.as_ref().expect("veterano inscrito");

    assert_eq!(listing.len(), 2);
    let course_of = |id| {
        listing
            .iter()
            .find(|row| row.participant.id() == id)
            .map(|row| (row.participant.role(), row.course_name.as_str()))
    };
    assert_eq!(
        course_of(mentee.id()),
        Some((MentorshipParticipantRole::Calouro, "Medicina"))
    );
    assert_eq!(
        course_of(mentor.id()),
        Some((MentorshipParticipantRole::Veterano, REPRESENTED_COURSES[0]))
    );
}

/// O filtro por papel não deixa passar o outro papel.
#[then(regex = r#"^a lista traz somente participantes com o papel "([^"]*)"$"#)]
async fn then_a_lista_traz_somente_participantes_com_o_papel(world: &mut AppWorld, label: String) {
    let listing = match world.mentorship.listing.as_ref() {
        Some(Ok(listing)) => listing,
        other => panic!("esperava a listagem de participantes, mas obteve {other:?}"),
    };

    assert_eq!(listing.len(), 1);
    assert!(
        listing
            .iter()
            .all(|row| row.participant.role() == role(&label))
    );
}

/// A retirada mantém a linha como histórico.
#[then(regex = r#"^a inscrição do veterano fica inativa e permanece no histórico$"#)]
async fn then_a_inscricao_do_veterano_fica_inativa_e_permanece_no_historico(world: &mut AppWorld) {
    let removed = match world.mentorship.removal.as_ref() {
        Some(Ok(participant)) => participant.clone(),
        other => panic!("esperava retirada aceita, mas obteve {other:?}"),
    };
    let mentor = world.mentorship.mentor.as_ref().expect("veterano inscrito");
    assert_eq!(removed.id(), mentor.id());
    assert_eq!(removed.status(), MentorshipParticipantStatus::Inactive);
    assert!(removed.left_at().is_some());

    let stored = world
        .mentorship
        .stored_participation(world.database_pool(), mentor.user_id())
        .await
        .expect("a inscrição deveria permanecer como histórico");
    assert_eq!(stored.status(), MentorshipParticipantStatus::Inactive);
    assert_eq!(stored.left_at(), removed.left_at());
}

/// A retirada de um participante não afeta os demais.
#[then(regex = r#"^a inscrição do calouro continua ativa$"#)]
async fn then_a_inscricao_do_calouro_continua_ativa(world: &mut AppWorld) {
    let mentee = world.mentorship.mentee.as_ref().expect("calouro inscrito");
    let stored = world
        .mentorship
        .stored_participation(world.database_pool(), mentee.user_id())
        .await
        .expect("a inscrição do calouro deveria existir");

    assert_eq!(stored.status(), MentorshipParticipantStatus::Active);
}

/// A autorização provisória recusou a listagem.
#[then(regex = r#"^a listagem é recusada por falta de permissão no CA do programa$"#)]
async fn then_a_listagem_e_recusada_por_falta_de_permissao_no_ca_do_programa(world: &mut AppWorld) {
    assert_refused(
        world.mentorship.listing.as_ref(),
        |error| matches!(error, ProgramError::Forbidden),
        "recusa da listagem por falta de permissão",
    );
}

/// A autorização provisória recusou a retirada.
#[then(regex = r#"^a retirada é recusada por falta de permissão no CA do programa$"#)]
async fn then_a_retirada_e_recusada_por_falta_de_permissao_no_ca_do_programa(world: &mut AppWorld) {
    assert_refused(
        world.mentorship.removal.as_ref(),
        |error| matches!(error, ProgramError::Forbidden),
        "recusa da retirada por falta de permissão",
    );
}

/// Recusas não alteram nenhuma inscrição.
#[then(regex = r#"^as duas inscrições continuam ativas$"#)]
async fn then_as_duas_inscricoes_continuam_ativas(world: &mut AppWorld) {
    for participant in [
        world.mentorship.mentee.as_ref().expect("calouro inscrito"),
        world.mentorship.mentor.as_ref().expect("veterano inscrito"),
    ] {
        let stored = world
            .mentorship
            .stored_participation(world.database_pool(), participant.user_id())
            .await
            .expect("a inscrição deveria existir");

        assert_eq!(stored.status(), MentorshipParticipantStatus::Active);
        assert_eq!(stored.left_at(), None);
    }
}

// --- Pareamento manual (§ 9.2) -----------------------------------------------------

/// Todas as tentativas de pareamento do cenário, com ao menos uma feita.
#[track_caller]
fn attempts(world: &AppWorld) -> &[Result<MentorshipMatch, ProgramError>] {
    let attempts = world.mentorship.pairings.as_slice();
    assert!(
        !attempts.is_empty(),
        "o cenário deveria ter tentado confirmar um pareamento"
    );
    attempts
}

/// Toda tentativa precisa ter sido recusada por um erro que satisfaça `expected`.
#[track_caller]
fn assert_all_refused(world: &AppWorld, expected: impl Fn(&ProgramError) -> bool, what: &str) {
    for attempt in attempts(world) {
        match attempt {
            Err(error) if expected(error) => {}
            other => panic!("esperava {what}, mas obteve {other:?}"),
        }
    }
}

/// Nenhum vínculo foi gravado no programa do cenário.
async fn assert_no_pairing_stored(world: &AppWorld) {
    assert_eq!(
        world.mentorship.pairing_count(world.database_pool()).await,
        0,
        "recusas não podem gravar vínculos"
    );
}

/// Uma pessoa com verificação estudantil válida, sem inscrição no programa.
#[given(regex = r#"^existe uma pessoa que não está inscrita no programa$"#)]
async fn given_existe_uma_pessoa_que_nao_esta_inscrita_no_programa(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.program_id();
    let person = world.mentorship.insert_student(&pool, "Medicina").await;
    world.mentorship.candidate = Some(person);
}

/// Abre o programa e inscreve um calouro e um veterano válidos.
#[given(regex = r#"^existem participantes com inscrição válida no programa$"#)]
async fn given_existem_participantes_com_inscricao_valida_no_programa(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.ensure_enrolled_pair(&pool).await;
}

/// O gestor escolhe a inscrição do veterano como padrinho.
#[when(regex = r#"^ele seleciona um participante como padrinho$"#)]
async fn when_ele_seleciona_um_participante_como_padrinho(world: &mut AppWorld) {
    world.mentorship.selected_mentor = Some(world.mentorship.mentor_id());
}

/// O gestor escolhe a inscrição do calouro como afilhado e confirma o par.
#[when(regex = r#"^associa outro participante como afilhado$"#)]
async fn when_associa_outro_participante_como_afilhado(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    let mentor = world.mentorship.selected_mentor;
    let mentee = world.mentorship.mentee_id();
    assert_ne!(
        mentor,
        Some(mentee),
        "o afilhado deve ser outro participante"
    );
    world
        .mentorship
        .assign_as_actor(&pool, mentor, Some(mentee))
        .await;
}

/// Seleção incompleta: nenhum dos lados, só o padrinho e só o afilhado.
#[when(regex = r#"^ele tenta confirmar o pareamento sem selecionar um padrinho ou um afilhado$"#)]
async fn when_ele_tenta_confirmar_o_pareamento_sem_selecionar_um_padrinho_ou_um_afilhado(
    world: &mut AppWorld,
) {
    let pool = world.database_pool().clone();
    world.mentorship.ensure_enrolled_pair(&pool).await;
    let mentor = world.mentorship.mentor_id();
    let mentee = world.mentorship.mentee_id();
    for (mentor_id, mentee_id) in [(None, None), (Some(mentor), None), (None, Some(mentee))] {
        world
            .mentorship
            .assign_as_actor(&pool, mentor_id, mentee_id)
            .await;
    }
}

/// A pessoa sem inscrição não tem identificador de participante no programa.
/// Tenta-se como padrinho e como afilhado, cada vez com um par inscrito do outro
/// lado, para que a recusa seja só por causa dela.
#[when(regex = r#"^ele tenta selecionar essa pessoa como padrinho ou afilhado$"#)]
async fn when_ele_tenta_selecionar_essa_pessoa_como_padrinho_ou_afilhado(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.ensure_enrolled_pair(&pool).await;
    let mentor = world.mentorship.mentor_id();
    let mentee = world.mentorship.mentee_id();
    let outsider = Uuid::new_v4();
    for (mentor_id, mentee_id) in [(outsider, mentee), (mentor, outsider)] {
        world
            .mentorship
            .assign_as_actor(&pool, Some(mentor_id), Some(mentee_id))
            .await;
    }
}

/// Quem não pode gerir tenta confirmar um par válido na identidade do ator.
#[when(regex = r#"^tenta confirmar um pareamento manual$"#)]
async fn when_tenta_confirmar_um_pareamento_manual(world: &mut AppWorld) {
    confirm_valid_pair_as_actor(world).await;
}

/// Quem gere apenas outro CA tenta confirmar um par válido neste programa.
#[when(regex = r#"^tenta confirmar um pareamento manual neste programa$"#)]
async fn when_tenta_confirmar_um_pareamento_manual_neste_programa(world: &mut AppWorld) {
    confirm_valid_pair_as_actor(world).await;
}

/// Prepara um par inscrito, para a recusa vir só da permissão, e o confirma.
async fn confirm_valid_pair_as_actor(world: &mut AppWorld) {
    let pool = world.database_pool().clone();
    world.mentorship.ensure_enrolled_pair(&pool).await;
    let mentor = world.mentorship.mentor_id();
    let mentee = world.mentorship.mentee_id();
    world
        .mentorship
        .assign_as_actor(&pool, Some(mentor), Some(mentee))
        .await;
}

/// O vínculo foi criado pela gestão, vigente, e está gravado entre os dois.
#[then(regex = r#"^a associação entre os dois participantes é registrada$"#)]
async fn then_a_associacao_entre_os_dois_participantes_e_registrada(world: &mut AppWorld) {
    let created = match attempts(world) {
        [Ok(pairing)] => pairing.clone(),
        other => panic!("esperava um único pareamento aceito, mas obteve {other:?}"),
    };

    assert!(created.is_active());
    assert_eq!(created.program_id(), world.mentorship.program_id());
    assert_eq!(created.mentor_id(), world.mentorship.mentor_id());
    assert_eq!(created.mentee_id(), world.mentorship.mentee_id());
    assert_eq!(created.confirmed_by_id(), world.mentorship.owner());
    assert!(created.suggestion_id().is_none());
    assert!(created.ends_at().is_none());

    let stored = world
        .mentorship
        .list_pairings_as_owner(world.database_pool())
        .await;
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].pairing.id(), created.id());
    assert_eq!(stored[0].pairing.starts_at(), created.starts_at());
}

/// A consulta do programa traz o par com o nome e o curso de cada lado.
#[then(regex = r#"^o pareamento fica disponível na organização do programa$"#)]
async fn then_o_pareamento_fica_disponivel_na_organizacao_do_programa(world: &mut AppWorld) {
    let listing = world
        .mentorship
        .list_pairings_as_owner(world.database_pool())
        .await;

    assert_eq!(listing.len(), 1);
    let row = &listing[0];
    assert_eq!(row.pairing.mentor_id(), world.mentorship.mentor_id());
    assert_eq!(row.pairing.mentee_id(), world.mentorship.mentee_id());
    assert!(row.pairing.is_active());
    assert_eq!(row.mentor_course_name, REPRESENTED_COURSES[0]);
    assert_eq!(row.mentee_course_name, "Medicina");
}

/// Participante fora do programa não é pareado.
#[then(regex = r#"^a seleção é recusada$"#)]
async fn then_a_selecao_e_recusada(world: &mut AppWorld) {
    assert_all_refused(
        world,
        |error| matches!(error, ProgramError::ParticipantNotFound),
        "recusa porque o participante não está inscrito no programa",
    );
}

/// Recusas não gravam vínculo algum.
#[then(regex = r#"^nenhum pareamento é registrado$"#)]
async fn then_nenhum_pareamento_e_registrado(world: &mut AppWorld) {
    assert!(attempts(world).iter().all(Result::is_err));
    assert_no_pairing_stored(world).await;
}

/// Nenhum vínculo envolve a pessoa sem inscrição.
#[then(regex = r#"^nenhum pareamento é registrado com essa pessoa$"#)]
async fn then_nenhum_pareamento_e_registrado_com_essa_pessoa(world: &mut AppWorld) {
    assert!(attempts(world).iter().all(Result::is_err));
    assert_eq!(
        world
            .mentorship
            .pairing_count_of_user(world.database_pool(), world.mentorship.candidate())
            .await,
        0
    );
    assert_no_pairing_stored(world).await;
}

/// A seleção incompleta é recusada e nada é gravado.
#[then(regex = r#"^o pareamento não é registrado$"#)]
async fn then_o_pareamento_nao_e_registrado(world: &mut AppWorld) {
    assert!(attempts(world).iter().all(Result::is_err));
    assert_no_pairing_stored(world).await;
}

/// A recusa orienta a gestão a selecionar padrinho e afilhado.
#[then(regex = r#"^o gestor é informado de que precisa selecionar os dois participantes$"#)]
async fn then_o_gestor_e_informado_de_que_precisa_selecionar_os_dois_participantes(
    world: &mut AppWorld,
) {
    assert_all_refused(
        world,
        |error| {
            matches!(
                error,
                ProgramError::PairingRefused(PairingRefusal::IncompleteSelection)
            ) && error.to_string() == "Selecione um padrinho e um afilhado para formar o par."
        },
        "recusa informando que os dois participantes devem ser selecionados",
    );
}

/// Os vínculos do programa são os mesmos de antes da tentativa recusada.
#[then(regex = r#"^os pareamentos do programa permanecem inalterados$"#)]
async fn then_os_pareamentos_do_programa_permanecem_inalterados(world: &mut AppWorld) {
    assert!(attempts(world).iter().all(Result::is_err));
    let before = world
        .mentorship
        .pairings_before
        .expect("deveria haver uma contagem anterior à tentativa");

    assert_eq!(
        world.mentorship.pairing_count(world.database_pool()).await,
        before
    );
}
