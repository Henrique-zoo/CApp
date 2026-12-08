//! Separa a indicação da comissão da configuração da eleição confidencial.
//!
//! A gestão usa o CA ativo para designar o representante. Só a conta
//! designada pode definir o calendário e cadastrar as chapas nessa eleição.
//! O quadro e as autoridades criptográficas são preparados nas etapas seguintes.

use std::collections::HashSet;

use chrono::{DateTime, Timelike, Utc};
use thiserror::Error;
use uuid::Uuid;

/// Credenciais institucionais já autenticadas pelo adaptador HTTP.
#[derive(Clone, Copy)]
pub struct SetupActor {
    /// UUID interno da conta autenticada.
    pub account: Uuid,
    /// Instituição da confirmação vigente.
    pub institution: Uuid,
}

/// Designação ainda sem calendário, visível para a gestão e o representante.
pub struct PendingSetup {
    /// Identificador reservado para a futura eleição.
    pub id: Uuid,
    /// Apelido ou nome do representante indicado.
    pub representative: String,
    /// Se a própria conta é a representante indicada.
    pub can_configure: bool,
}

/// Dados de uma chapa para preparar sua autoridade eleitoral.
pub struct Slate {
    /// Nome da chapa para o manifesto.
    pub name: String,
    /// Conta que representa a chapa na cerimônia de chaves.
    pub account: Uuid,
}

/// Dados definidos pela comissão antes da cerimônia de chaves.
pub struct Configuration {
    /// Horário planejado de abertura.
    pub starts_at: DateTime<Utc>,
    /// Horário planejado de encerramento.
    pub ends_at: DateTime<Utc>,
    /// Chapas na ordem definida pela comissão.
    pub slates: Vec<Slate>,
}

/// Falhas da designação ou da configuração da eleição.
#[derive(Debug, Error)]
pub enum SetupError {
    /// O CA ou a designação está fora do contexto institucional ou indisponível.
    #[error("Centro Acadêmico ou designação indisponível.")]
    NotFound,
    /// A conta autenticada não representa a comissão da eleição.
    #[error("Apenas o representante da comissão pode configurar esta eleição.")]
    Forbidden,
    /// Os dados informados violam uma regra de preparação.
    #[error("{0}")]
    Invalid(&'static str),
    /// O identificador já foi usado para iniciar ou efetivar a eleição.
    #[error("O cadastro desta eleição já foi recebido. Atualize o catálogo.")]
    Conflict,
    /// O banco não reuniu as condições para confirmar a operação.
    #[error("Falha ao armazenar a preparação eleitoral.")]
    Storage(#[source] Box<dyn std::error::Error + Send + Sync>),
}

/// Persiste a designação e efetiva a configuração em operações atômicas.
#[async_trait::async_trait]
pub trait ElectionSetupRepository: Send + Sync {
    /// Confirma instituição e disponibilidade do CA e da conta indicada.
    async fn designate(
        &self,
        actor: SetupActor,
        center: Uuid,
        id: Uuid,
        commission: Uuid,
    ) -> Result<(), SetupError>;

    /// Revela uma preparação somente à gestão do CA ou ao seu representante.
    async fn list_pending(
        &self,
        actor: SetupActor,
        center: Uuid,
        manages_commission: bool,
    ) -> Result<Vec<PendingSetup>, SetupError>;

    /// Confere a designação e grava eleição, comissão e chapas juntas.
    async fn configure(
        &self,
        actor: SetupActor,
        id: Uuid,
        settings: Configuration,
    ) -> Result<(), SetupError>;
}

/// Valida a indicação feita pela gestão e guarda o UUID que será usado no pleito.
pub async fn designate(
    repository: &impl ElectionSetupRepository,
    actor: SetupActor,
    center: Uuid,
    id: Uuid,
    commission: Uuid,
) -> Result<(), SetupError> {
    if center.is_nil() || id.is_nil() || commission.is_nil() {
        return Err(SetupError::Invalid(
            "Informe o CA, a eleição e a conta indicada.",
        ));
    }

    repository.designate(actor, center, id, commission).await
}

/// Consulta as designações cujo calendário ainda precisa ser configurado.
pub async fn list_pending(
    repository: &impl ElectionSetupRepository,
    actor: SetupActor,
    center: Uuid,
    manages_commission: bool,
) -> Result<Vec<PendingSetup>, SetupError> {
    repository
        .list_pending(actor, center, manages_commission)
        .await
}

/// Valida o período e as chapas. A persistência confere a conta responsável
/// e só efetiva a eleição inteira se as designações forem compatíveis.
pub async fn configure(
    repository: &impl ElectionSetupRepository,
    actor: SetupActor,
    id: Uuid,
    mut settings: Configuration,
    now: DateTime<Utc>,
) -> Result<(), SetupError> {
    if settings.starts_at <= now
        || settings.ends_at <= settings.starts_at
        || settings.starts_at.nanosecond() != 0
        || settings.ends_at.nanosecond() != 0
    {
        return Err(SetupError::Invalid(
            "Informe um início futuro e um encerramento posterior, com segundos inteiros.",
        ));
    }
    if !(1..=50).contains(&settings.slates.len()) {
        return Err(SetupError::Invalid("Informe entre uma e cinquenta chapas."));
    }

    let mut names = HashSet::new();
    let mut representatives = HashSet::from([actor.account]);
    for slate in &mut settings.slates {
        let name = slate.name.trim();
        if name.is_empty()
            || name.chars().count() > 200
            || !names.insert(name.to_lowercase())
            || slate.account.is_nil()
            || !representatives.insert(slate.account)
        {
            return Err(SetupError::Invalid(
                "Use nomes únicos e separe as contas da comissão e das chapas.",
            ));
        }
        slate.name = name.to_owned();
    }

    repository.configure(actor, id, settings).await
}
