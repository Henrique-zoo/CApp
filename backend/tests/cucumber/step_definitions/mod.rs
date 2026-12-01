//! Registro dos steps do backend para as features de produto do monorepo.
//!
//! Submódulos implementam a tradução dos passos em linguagem de domínio
//! para ações e verificações sobre [`AppWorld`](crate::support::AppWorld).
//!
//! Steps técnicos de prontidão e isolamento pertencem ao alvo
//! `bdd_infrastructure`, sem serem registrados nesta suíte.

mod apadrinhamento;
mod associacao_dados_academicos;
mod autenticacao_institucional;
mod cadastro_participantes;
mod cargos_padrao_ca;
mod comunicacao_demandas;
mod consulta_faq;
mod consulta_governanca;
mod consulta_inscricao_eventos;
mod consultas_estudantis;
mod contas_e_sessoes;
mod contexto_multi_ca;
mod controle_vagas_eventos;
mod criacao_centro_academico;
mod criacao_demandas;
mod criacao_edicao_eventos;
mod demandas_espaco_fisico;
mod eleicoes;
mod eleicoes_apuracao;
mod exclusao_de_cargos;
mod gerenciamento_demandas_ca;
mod integrantes_da_gestao;
mod organizacao_materiais;
mod prestacao_de_contas;
mod provisionamento_usuario;
mod publicacao_institucional;
mod publicacao_materiais;
mod publicacao_noticias;
mod registro_ocorrencias;
mod shared_steps;
mod sincronizacao_academica;
mod visualizacao_materiais;
mod visualizacao_noticias;
mod votacao;

/// Sinaliza que uma step registrada ainda aguarda a implementação real.
///
/// # Panics
///
/// Sempre falha com o texto da step. O Cucumber registra a falha e a suíte
/// permanece reprovada até que o comportamento seja automatizado.
#[track_caller]
pub(super) fn pending_step(step: &str) -> ! {
    unimplemented!("Step pendente: {step}");
}
