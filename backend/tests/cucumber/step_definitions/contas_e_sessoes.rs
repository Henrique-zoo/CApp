//! Valida a conclusão do perfil e a reutilização da confirmação institucional.
//!
//! A API recebe credenciais Firebase locais e usa PostgreSQL para recuperar
//! o perfil. O serviço Graph simulado permite verificar que a restauração não
//! consulta o diretório e que a renovação não altera o e-mail interno.

use cucumber::{given, then, when};

use axum::http::StatusCode;
use chrono::{DateTime, Duration};
use serde_json::json;

use crate::support::{
    AppWorld,
    identity::{self as support_identity, EMAIL},
};

#[given("que seu perfil interno está completo e possui uma credencial de e-mail e senha vinculada")]
async fn existing_profile_with_password(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.verify().await;
    let evidence = scenario.success().clone();

    scenario.authenticate("password", "interno@example.test", false);
    scenario.complete(support_identity::profile_fields()).await;

    let account = scenario.success().clone();
    assert_eq!(account["status"], "active");
    scenario.original = evidence;
    scenario.original["user"] = account;
}

/// Pendente: o sistema provisiona uma única conta interna com status Incomplete.
#[then(regex = r#"^o sistema provisiona uma única conta interna com status Incomplete$"#)]
fn then_o_sistema_provisiona_uma_unica_conta_interna_com_status_incomplete(_world: &mut AppWorld) {
    super::pending_step("o sistema provisiona uma única conta interna com status Incomplete");
}

/// Pendente: a primeira etapa da conclusão pede apelido, período atual do curso e semestre de ingresso na instituição.
#[then(
    regex = r#"^a primeira etapa da conclusão pede apelido, período atual do curso e semestre de ingresso na instituição$"#
)]
fn then_a_primeira_etapa_da_conclusao_pede_apelido_periodo_atual_do_curso_e_semestre_de_ingresso_na_instituicao(
    _world: &mut AppWorld,
) {
    super::pending_step(
        "a primeira etapa da conclusão pede apelido, período atual do curso e semestre de ingresso na instituição",
    );
}

/// Pendente: a segunda etapa pede e-mail de entrada, senha e confirmação da senha.
#[then(regex = r#"^a segunda etapa pede e-mail de entrada, senha e confirmação da senha$"#)]
fn then_a_segunda_etapa_pede_e_mail_de_entrada_senha_e_confirmacao_da_senha(_world: &mut AppWorld) {
    super::pending_step("a segunda etapa pede e-mail de entrada, senha e confirmação da senha");
}

/// Pendente: o acesso à área principal aguarda a conclusão do perfil.
#[then(regex = r#"^o acesso à área principal aguarda a conclusão do perfil$"#)]
fn then_o_acesso_a_area_principal_aguarda_a_conclusao_do_perfil(_world: &mut AppWorld) {
    super::pending_step("o acesso à área principal aguarda a conclusão do perfil");
}

/// Pendente: que a conta foi provisionada como Incomplete após a confirmação institucional.
#[given(
    regex = r#"^que a conta foi provisionada como Incomplete após a confirmação institucional$"#
)]
fn given_que_a_conta_foi_provisionada_como_incomplete_apos_a_confirmacao_institucional(
    _world: &mut AppWorld,
) {
    super::pending_step(
        "que a conta foi provisionada como Incomplete após a confirmação institucional",
    );
}

/// Pendente: o usuário abre o formulário de conclusão do cadastro.
#[when(regex = r#"^o usuário abre o formulário de conclusão do cadastro$"#)]
fn when_o_usuario_abre_o_formulario_de_conclusao_do_cadastro(_world: &mut AppWorld) {
    super::pending_step("o usuário abre o formulário de conclusão do cadastro");
}

/// Pendente: a primeira etapa pede apelido, período atual do curso e semestre de ingresso na instituição.
#[then(
    regex = r#"^a primeira etapa pede apelido, período atual do curso e semestre de ingresso na instituição$"#
)]
fn then_a_primeira_etapa_pede_apelido_periodo_atual_do_curso_e_semestre_de_ingresso_na_instituicao(
    _world: &mut AppWorld,
) {
    super::pending_step(
        "a primeira etapa pede apelido, período atual do curso e semestre de ingresso na instituição",
    );
}

/// Pendente: apresenta nome e curso confirmados pelo Graph em campos de texto.
#[then(regex = r#"^apresenta nome e curso confirmados pelo Graph em campos de texto$"#)]
fn then_apresenta_os_dados_do_graph_em_campos_de_texto(_world: &mut AppWorld) {
    super::pending_step("apresenta nome e curso confirmados pelo Graph em campos de texto");
}

/// Pendente: só permite completar o nome quando o Graph não o informou.
#[then(regex = r#"^só permite completar o nome quando o Graph não o informou$"#)]
fn then_so_permite_completar_os_campos_cujo_valor_no_graph_e_nulo(_world: &mut AppWorld) {
    super::pending_step("só permite completar o nome quando o Graph não o informou");
}

/// Pendente: não pede as credenciais internas.
#[then(regex = r#"^não pede as credenciais internas$"#)]
fn then_nao_pede_as_credenciais_internas(_world: &mut AppWorld) {
    super::pending_step("não pede as credenciais internas");
}

/// Pendente: ele informa dados acadêmicos válidos e avança.
#[when(regex = r#"^ele informa dados acadêmicos válidos e avança$"#)]
fn when_ele_informa_dados_academicos_validos_e_avanca(_world: &mut AppWorld) {
    super::pending_step("ele informa dados acadêmicos válidos e avança");
}

/// Pendente: o mesmo formulário muda para a segunda etapa sem abrir outra tela.
#[then(regex = r#"^o mesmo formulário muda para a segunda etapa sem abrir outra tela$"#)]
fn then_o_mesmo_formulario_muda_para_a_segunda_etapa_sem_abrir_outra_tela(_world: &mut AppWorld) {
    super::pending_step("o mesmo formulário muda para a segunda etapa sem abrir outra tela");
}

/// Pendente: passa a pedir e-mail de entrada, senha e confirmação da senha.
#[then(regex = r#"^passa a pedir e-mail de entrada, senha e confirmação da senha$"#)]
fn then_passa_a_pedir_e_mail_de_entrada_senha_e_confirmacao_da_senha(_world: &mut AppWorld) {
    super::pending_step("passa a pedir e-mail de entrada, senha e confirmação da senha");
}

/// Pendente: o e-mail institucional aparece como sugestão editável.
#[then(regex = r#"^o e-mail institucional aparece como sugestão editável$"#)]
fn then_o_e_mail_institucional_aparece_como_sugestao_editavel(_world: &mut AppWorld) {
    super::pending_step("o e-mail institucional aparece como sugestão editável");
}

/// Pendente: a conta permanece Incomplete até concluir a segunda etapa.
#[then(regex = r#"^a conta permanece Incomplete até concluir a segunda etapa$"#)]
fn then_a_conta_permanece_incomplete_ate_concluir_a_segunda_etapa(_world: &mut AppWorld) {
    super::pending_step("a conta permanece Incomplete até concluir a segunda etapa");
}

/// Pendente: ele escolhe outro e-mail e define sua senha interna.
#[when(regex = r#"^ele escolhe outro e-mail e define sua senha interna$"#)]
fn when_ele_escolhe_outro_e_mail_e_define_sua_senha_interna(_world: &mut AppWorld) {
    super::pending_step("ele escolhe outro e-mail e define sua senha interna");
}

/// Pendente: confirma a conclusão do cadastro.
#[when(regex = r#"^confirma a conclusão do cadastro$"#)]
fn when_confirma_a_conclusao_do_cadastro(_world: &mut AppWorld) {
    super::pending_step("confirma a conclusão do cadastro");
}

/// Pendente: a credencial interna é vinculada ao mesmo usuário Firebase.
#[then(regex = r#"^a credencial interna é vinculada ao mesmo usuário Firebase$"#)]
fn then_a_credencial_interna_e_vinculada_ao_mesmo_usuario_firebase(_world: &mut AppWorld) {
    super::pending_step("a credencial interna é vinculada ao mesmo usuário Firebase");
}

/// Pendente: o backend ativa a conta após validar os dados obrigatórios.
#[then(regex = r#"^o backend ativa a conta após validar os dados obrigatórios$"#)]
fn then_o_backend_ativa_a_conta_apos_validar_os_dados_obrigatorios(_world: &mut AppWorld) {
    super::pending_step("o backend ativa a conta após validar os dados obrigatórios");
}

/// Pendente: o usuário pode entrar na área principal.
#[then(regex = r#"^o usuário pode entrar na área principal$"#)]
fn then_o_usuario_pode_entrar_na_area_principal(_world: &mut AppWorld) {
    super::pending_step("o usuário pode entrar na área principal");
}

#[given(regex = r#"^que o Graph retornou nome nulo e curso válido para um estudante confirmado$"#)]
async fn graph_without_name(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.graph_name = None;
    support_identity::provision(world, false).await;
}

#[when(regex = r#"^ele informa seu nome e conclui seu cadastro$"#)]
async fn complete_missing_name(world: &mut AppWorld) {
    let mut profile = support_identity::profile_fields();
    profile["name"] = json!("Nome declarado");
    support_identity::identity(world)
        .await
        .complete(profile)
        .await;
}

#[then(regex = r#"^os complementos são guardados em seu perfil CApp$"#)]
async fn supplied_name_is_in_account(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.success()["name"], "Nome declarado");
    assert_eq!(scenario.users().await[0]["name"], "Nome declarado");
}

#[then(regex = r#"^a evidência institucional preserva os valores nulos do Graph$"#)]
async fn institutional_name_remains_null(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert!(scenario.verification().await.unwrap()["profile_name"].is_null());
}

#[then(regex = r#"^os complementos são apresentados como informados pelo usuário$"#)]
async fn restored_profile_distinguishes_declared_and_verified_name(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.restore().await;
    let restored = scenario.success();
    assert_eq!(restored["user"]["name"], "Nome declarado");
    assert!(restored["verification"]["profile"]["name"].is_null());
}

#[given(regex = r#"^que o Graph retornou nome e curso não nulos$"#)]
async fn graph_confirms_name_and_course(world: &mut AppWorld) {
    support_identity::provision(world, false).await;
    let scenario = support_identity::identity(world).await;
    let evidence = scenario.verification().await.unwrap();
    assert!(evidence["profile_name"].is_string());
    assert!(evidence["course_name"].is_string());
    scenario.prior_verification = Some(evidence);
}

#[when(regex = r#"^uma requisição tenta substituir esses dados por complementos$"#)]
async fn attempt_override_verified_data(world: &mut AppWorld) {
    let mut profile = support_identity::profile_fields();
    profile["name"] = json!("Outro nome");
    profile["courseName"] = json!("Outro curso");
    support_identity::identity(world)
        .await
        .complete(profile)
        .await;
}

#[then(regex = r#"^a atualização é recusada$"#)]
async fn override_is_rejected(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.last.0,
        StatusCode::BAD_REQUEST,
        "{}",
        scenario.last.1
    );
    assert_eq!(scenario.users().await[0]["status"], "incomplete");
}

#[then(regex = r#"^os dados institucionais são preservados$"#)]
async fn evidence_survives_invalid_request(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.verification().await, scenario.prior_verification);
}

/// Pendente: que o usuário adiou a conclusão do cadastro.
#[given(regex = r#"^que o usuário adiou a conclusão do cadastro$"#)]
fn given_que_o_usuario_adiou_a_conclusao_do_cadastro(_world: &mut AppWorld) {
    super::pending_step("que o usuário adiou a conclusão do cadastro");
}

/// Pendente: sua conta incompleta e sua confirmação institucional vigente foram preservadas.
#[given(
    regex = r#"^sua conta incompleta e sua confirmação institucional vigente foram preservadas$"#
)]
fn given_sua_conta_incompleta_e_sua_confirmacao_institucional_vigente_foram_preservadas(
    _world: &mut AppWorld,
) {
    super::pending_step(
        "sua conta incompleta e sua confirmação institucional vigente foram preservadas",
    );
}

/// Pendente: ele seleciona sua conta salva com sessão utilizável.
#[when(regex = r#"^ele seleciona sua conta salva com sessão utilizável$"#)]
fn when_ele_seleciona_sua_conta_salva_com_sessao_utilizavel(_world: &mut AppWorld) {
    super::pending_step("ele seleciona sua conta salva com sessão utilizável");
}

/// Pendente: a conclusão do cadastro é apresentada novamente.
#[then(regex = r#"^a conclusão do cadastro é apresentada novamente$"#)]
fn then_a_conclusao_do_cadastro_e_apresentada_novamente(_world: &mut AppWorld) {
    super::pending_step("a conclusão do cadastro é apresentada novamente");
}

/// Pendente: não é necessária uma nova autenticação Microsoft.
#[then(regex = r#"^não é necessária uma nova autenticação Microsoft$"#)]
fn then_nao_e_necessaria_uma_nova_autenticacao_microsoft(_world: &mut AppWorld) {
    super::pending_step("não é necessária uma nova autenticação Microsoft");
}

#[given(regex = r#"^que a conta está Incomplete$"#)]
async fn account_is_incomplete(world: &mut AppWorld) {
    support_identity::provision(world, false).await;
}

#[when(regex = r#"^faltam apelido, período atual ou semestre de ingresso no perfil enviado$"#)]
async fn send_incomplete_profile(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    for field in ["nickname", "currentSemester", "institutionEntrySemester"] {
        let mut profile = support_identity::profile_fields();
        profile.as_object_mut().unwrap().remove(field);
        scenario.complete(profile).await;
        assert_eq!(
            scenario.last.0,
            StatusCode::BAD_REQUEST,
            "campo ausente: {field}, {}",
            scenario.last.1
        );
    }
}

#[then(regex = r#"^a conclusão é recusada$"#)]
async fn incomplete_profile_is_rejected(world: &mut AppWorld) {
    assert_eq!(
        support_identity::identity(world).await.last.0,
        StatusCode::BAD_REQUEST
    );
}

#[then(regex = r#"^a conta permanece Incomplete$"#)]
async fn incomplete_account_stays_incomplete(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.restore().await;
    assert_eq!(scenario.success()["user"], scenario.original["user"]);
    assert_eq!(scenario.success()["user"]["status"], "incomplete");
}

#[given(regex = r#"^que uma conta interna possui confirmação institucional ainda vigente$"#)]
async fn account_with_current_verification(world: &mut AppWorld) {
    support_identity::provision(world, true).await;
    let scenario = support_identity::identity(world).await;
    scenario.prior_verification = scenario.verification().await;
}

#[when(regex = r#"^o usuário entra com sua credencial interna ou sessão salva utilizável$"#)]
async fn restore_with_password_token(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.authenticate("password", "interno@example.test", false);
    scenario.restore().await;
}

#[then(regex = r#"^o backend restaura o perfil sem consultar o Microsoft Graph$"#)]
async fn restored_without_graph(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.success()["user"], scenario.original["user"]);
    assert!(scenario.success()["verification"].is_object());
    assert_eq!(scenario.graph_calls().await, 0);
}

#[then(regex = r#"^não é solicitado login Microsoft$"#)]
async fn restored_verification_is_current(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(scenario.verification().await, scenario.prior_verification);
}

#[given(regex = r#"^que os 120 dias da confirmação institucional venceram$"#)]
async fn expire_institutional_verification(world: &mut AppWorld) {
    support_identity::provision(world, true).await;
    let scenario = support_identity::identity(world).await;
    scenario.expire_verification().await;
    scenario.prior_verification = scenario.verification().await;
}

#[given(regex = r#"^o MSAL consegue autorizar silenciosamente a mesma identidade Microsoft$"#)]
async fn firebase_identity_can_obtain_graph_token(world: &mut AppWorld) {
    support_identity::identity(world)
        .await
        .authenticate("password", EMAIL, false);
}

#[when(regex = r#"^a conta é retomada$"#)]
async fn resume_expired_account(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    scenario.restore().await;
    assert!(scenario.success()["verification"].is_null());
    scenario.verify().await;
}

#[then(regex = r#"^o aplicativo sincroniza seu vínculo institucional$"#)]
async fn verification_reused_for_original_account(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert_eq!(
        scenario.success()["user"]["id"],
        scenario.original["user"]["id"]
    );
    assert!(scenario.success()["verification"].is_object());
}

#[then(regex = r#"^o backend atribui uma nova validade de 120 dias$"#)]
async fn renewal_extends_evidence_by_120_days(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    let evidence = scenario.verification().await.unwrap();
    let parse = |key| DateTime::parse_from_rfc3339(evidence[key].as_str().unwrap()).unwrap();
    assert_eq!(
        parse("expires_at") - parse("checked_at"),
        Duration::days(120)
    );
    assert_ne!(Some(evidence), scenario.prior_verification);
}

/// Pendente: o usuário autentica novamente pela opção Microsoft.
#[when(regex = r#"^o usuário autentica novamente pela opção Microsoft$"#)]
fn when_o_usuario_autentica_novamente_pela_opcao_microsoft(_world: &mut AppWorld) {
    super::pending_step("o usuário autentica novamente pela opção Microsoft");
}

/// Pendente: o aplicativo não solicita uma credencial Graph ao MSAL.
#[then(regex = r#"^o aplicativo não solicita uma credencial Graph ao MSAL$"#)]
fn then_o_aplicativo_nao_solicita_uma_credencial_graph_ao_msal(_world: &mut AppWorld) {
    super::pending_step("o aplicativo não solicita uma credencial Graph ao MSAL");
}

/// Pendente: o prazo original da confirmação institucional é preservado.
#[then(regex = r#"^o prazo original da confirmação institucional é preservado$"#)]
fn then_o_prazo_original_da_confirmacao_institucional_e_preservado(_world: &mut AppWorld) {
    super::pending_step("o prazo original da confirmação institucional é preservado");
}

/// Pendente: um perfil incompleto retoma o cadastro e um perfil ativo permite a entrada.
#[then(regex = r#"^um perfil incompleto retoma o cadastro e um perfil ativo permite a entrada$"#)]
fn then_um_perfil_incompleto_retoma_o_cadastro_e_um_perfil_ativo_permite_a_entrada(
    _world: &mut AppWorld,
) {
    super::pending_step(
        "um perfil incompleto retoma o cadastro e um perfil ativo permite a entrada",
    );
}

/// Pendente: que o login Microsoft estabeleceu a identidade Firebase.
#[given(regex = r#"^que o login Microsoft estabeleceu a identidade Firebase$"#)]
fn given_que_o_login_microsoft_estabeleceu_a_identidade_firebase(_world: &mut AppWorld) {
    super::pending_step("que o login Microsoft estabeleceu a identidade Firebase");
}

/// Pendente: a consulta da conta no backend falhou por indisponibilidade temporária.
#[given(regex = r#"^a consulta da conta no backend falhou por indisponibilidade temporária$"#)]
fn given_a_consulta_da_conta_no_backend_falhou_por_indisponibilidade_temporaria(
    _world: &mut AppWorld,
) {
    super::pending_step("a consulta da conta no backend falhou por indisponibilidade temporária");
}

/// Pendente: repetem a consulta da conta antes de decidir se é necessário sincronizar.
#[then(regex = r#"^repetem a consulta da conta antes de decidir se é necessário sincronizar$"#)]
fn then_repetem_a_consulta_da_conta_antes_de_decidir_se_e_necessario_sincronizar(
    _world: &mut AppWorld,
) {
    super::pending_step("repetem a consulta da conta antes de decidir se é necessário sincronizar");
}

/// Pendente: uma falha de rede não é interpretada como conta ainda não provisionada.
#[then(regex = r#"^uma falha de rede não é interpretada como conta ainda não provisionada$"#)]
fn then_uma_falha_de_rede_nao_e_interpretada_como_conta_ainda_nao_provisionada(
    _world: &mut AppWorld,
) {
    super::pending_step("uma falha de rede não é interpretada como conta ainda não provisionada");
}

#[given("a instituição passou a informar outro e-mail para essa identidade")]
async fn graph_email_changes(world: &mut AppWorld) {
    support_identity::identity(world).await.graph_email = "novo@institucional.example".into();
}

#[when("uma nova sincronização institucional é concluída")]
async fn institutional_sync_finishes(world: &mut AppWorld) {
    support_identity::identity(world).await.verify().await;
}

#[then("o novo endereço institucional não é persistido no perfil")]
async fn graph_address_stays_out_of_profile(world: &mut AppWorld) {
    let scenario = support_identity::identity(world).await;
    assert!(scenario.success().get("suggestedEmail").is_none());
    assert!(
        scenario.success()["verification"]["profile"]
            .get("email")
            .is_none()
    );
    assert!(scenario.users().await[0]["email"].is_null());
}

/// Pendente: conclui o perfil com a sessão Microsoft e sem cadastrar senha.
#[when("escolhe concluir o cadastro sem vincular e-mail e senha")]
fn finish_profile_without_password(_world: &mut AppWorld) {
    super::pending_step("escolhe concluir o cadastro sem vincular e-mail e senha");
}

/// Pendente: o perfil é ativado sem adicionar uma credencial de acesso interna.
#[then("nenhuma credencial interna é vinculada")]
fn no_internal_credential_is_linked(_world: &mut AppWorld) {
    super::pending_step("nenhuma credencial interna é vinculada");
}

#[given("que o usuário concluiu a entrada com perfil ativo e confirmação institucional vigente")]
async fn active_account_has_current_verification(world: &mut AppWorld) {
    support_identity::provision(world, false).await;
    let scenario = support_identity::identity(world).await;
    scenario.authenticate("password", "interno@example.test", false);
    scenario.complete(support_identity::profile_fields()).await;
    assert_eq!(scenario.success()["status"], "active");
    assert!(scenario.success()["email"].is_null());
}
