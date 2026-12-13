//! Inscrição de chapas pelos estudantes dos cursos representados pelo CA.
//!
//! A comissão define o calendário ao criar a eleição. Durante o prazo, a conta
//! que registra uma chapa também passa a representá-la na cerimônia de chaves.
//! Os cargos registrados descrevem a candidatura, sem conceder permissões de gestão.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

use crate::modules::elections::{
    application::{ports::ElectionSlateRepository, services::setup::SetupActor},
    domain::identifiers::ElectionId,
};

/// Um estudante indicado para ocupar um cargo na gestão proposta pela chapa.
#[derive(PartialEq, Eq, Hash)]
pub struct SlateMember {
    /// Cargo ativo do CA a que o estudante concorre.
    pub role_id: Uuid,
    /// Conta CApp do estudante integrante da chapa.
    pub account_id: Uuid,
}

/// Nome público e composição enviados por quem representa a chapa.
pub struct SlateRegistration {
    /// Nome público que aparecerá na cédula.
    pub name: String,
    /// Cargos ocupados na composição proposta, incluindo o do representante.
    pub members: Vec<SlateMember>,
}

/// Cargo preenchível na candidatura, conforme o catálogo ativo do CA.
pub struct SlateRole {
    /// Identificador do cargo no catálogo do CA.
    pub id: Uuid,
    /// Nome do cargo exibido no formulário.
    pub name: String,
    /// Se a chapa precisa preencher o cargo para concorrer.
    pub required: bool,
    /// Máximo de integrantes indicados para este cargo na chapa.
    pub max_members: i32,
}

/// Candidatura apresentada na lista de chapas da eleição.
pub struct RegisteredSlate {
    /// Identificador da candidatura, usado no manifesto.
    pub id: Uuid,
    /// Nome público escolhido na inscrição.
    pub name: String,
    /// Se a conta que consultou a lista representa esta chapa.
    pub representative: bool,
}

/// Informações para listar chapas e montar o formulário durante o prazo.
pub struct SlateOptions {
    /// Prazo vigente das candidaturas, ausente em eleições sem janela de inscrição.
    pub registration_ends_at: Option<DateTime<Utc>>,
    /// Se a conta pode iniciar uma candidatura neste instante.
    pub can_register: bool,
    /// Cargos ativos oferecidos à conta elegível para montar a chapa.
    pub roles: Vec<SlateRole>,
    /// Chapas inscritas na ordem em que foram recebidas.
    pub slates: Vec<RegisteredSlate>,
}

/// Falhas da consulta ou da inscrição de uma candidatura.
#[derive(Debug, Error)]
pub enum SlateError {
    /// A eleição não está no contexto institucional da conta.
    #[error("Eleição indisponível neste Centro Acadêmico.")]
    NotFound,
    /// O prazo terminou ou a eleição deixou de estar em preparação.
    #[error("A eleição não está recebendo inscrições de chapas.")]
    RegistrationClosed,
    /// Um integrante não tem vínculo elegível ou integra a comissão.
    #[error(
        "Todos os integrantes devem ser estudantes de cursos representados pelo CA e estar fora da comissão."
    )]
    Ineligible,
    /// O nome já está em uso ou a conta já representa uma chapa.
    #[error("Já existe uma chapa com esse nome ou esta conta já representa uma chapa.")]
    Conflict,
    /// A cédula já tem a quantidade máxima de chapas.
    #[error("A eleição já atingiu o limite de cinquenta chapas.")]
    LimitReached,
    /// O nome ou a composição não satisfaz as regras da candidatura.
    #[error("{0}")]
    Invalid(&'static str),
    /// Uma falha de armazenamento impediu a operação.
    #[error("Falha ao consultar ou registrar a chapa.")]
    Storage(#[source] Box<dyn std::error::Error + Send + Sync>),
}

/// Recupera as chapas inscritas e indica se a conta pode abrir o formulário.
pub async fn options(
    repository: &impl ElectionSlateRepository,
    actor: SetupActor,
    election: ElectionId,
) -> Result<SlateOptions, SlateError> {
    repository.slate_options(actor, election).await
}

/// Valida a composição básica e registra a chapa em uma única operação.
///
/// O representante vem da sessão e deve ocupar um dos cargos. A persistência
/// confere os cargos ativos, a elegibilidade e o prazo sob bloqueio da eleição.
pub async fn register(
    repository: &impl ElectionSlateRepository,
    actor: SetupActor,
    election: ElectionId,
    draft: SlateRegistration,
) -> Result<Uuid, SlateError> {
    register_with_credential(repository, actor, election, draft, None).await
}

/// Inscreve a chapa com sua prova pública já validada na mesma transação.
pub async fn register_with_credential(
    repository: &impl ElectionSlateRepository,
    actor: SetupActor,
    election: ElectionId,
    mut draft: SlateRegistration,
    credential: Option<(Uuid, serde_json::Value)>,
) -> Result<Uuid, SlateError> {
    let name = draft.name.trim();
    if name.is_empty() || name.chars().count() > 200 || name.eq_ignore_ascii_case("nulo") {
        return Err(SlateError::Invalid("Informe um nome de chapa válido."));
    }
    draft.name = name.to_owned();

    let unique: HashSet<_> = draft.members.iter().collect();
    if unique.len() != draft.members.len()
        || !draft
            .members
            .iter()
            .any(|member| member.account_id == actor.account)
        || draft
            .members
            .iter()
            .any(|member| member.role_id.is_nil() || member.account_id.is_nil())
    {
        return Err(SlateError::Invalid(
            "Inclua sua conta na chapa e evite repetir o mesmo integrante em um cargo.",
        ));
    }

    repository
        .register_slate(actor, election, draft, credential)
        .await
}
