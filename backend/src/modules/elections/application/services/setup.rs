//! Separa a indicação da comissão da configuração da eleição confidencial.
//!
//! A gestão usa o CA ativo para designar o representante. Só a conta
//! designada pode criar a eleição e definir o calendário de inscrições e votação.
//! O quadro e as autoridades criptográficas são preparados nas etapas seguintes.

use chrono::{DateTime, NaiveDate, Timelike, Utc};
use serde_json::Value;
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

/// Dados definidos pela comissão antes da cerimônia de chaves.
pub struct Configuration {
    /// Horário planejado de abertura.
    pub starts_at: DateTime<Utc>,
    /// Horário planejado de encerramento.
    pub ends_at: DateTime<Utc>,
    /// Encerramento das inscrições, antes da abertura da votação.
    pub slate_registration_ends_at: DateTime<Utc>,
}

/// Escopo adicional de uma eleição com abertura e sucessão automatizadas.
pub struct AutomatedConfiguration {
    /// Verdadeiro quando os votos precisam da cerimônia de chaves.
    pub confidential: bool,
    /// Data civil em Brasília a partir da qual a vencedora pode assumir.
    pub takeover_date: NaiveDate,
    /// Credencial pública já verificada da comissão, na modalidade confidencial.
    pub credential: Option<Value>,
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

    /// Confere a designação e grava a eleição e sua comissão.
    async fn configure(
        &self,
        actor: SetupActor,
        id: Uuid,
        settings: Configuration,
    ) -> Result<(), SetupError>;

    /// Grava o ciclo com a duração vigente no CA e a chave pública, se aplicável.
    async fn configure_automated(
        &self,
        actor: SetupActor,
        id: Uuid,
        settings: Configuration,
        automated: AutomatedConfiguration,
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

/// Valida os prazos e cria a eleição para a comissão designada. A inscrição
/// de chapas é uma operação independente de cada estudante elegível.
pub async fn configure(
    repository: &impl ElectionSetupRepository,
    actor: SetupActor,
    id: Uuid,
    settings: Configuration,
    now: DateTime<Utc>,
) -> Result<(), SetupError> {
    if settings.slate_registration_ends_at <= now
        || settings.starts_at <= settings.slate_registration_ends_at
        || settings.slate_registration_ends_at.nanosecond() != 0
        || settings.ends_at <= settings.starts_at
        || settings.starts_at.nanosecond() != 0
        || settings.ends_at.nanosecond() != 0
    {
        return Err(SetupError::Invalid(
            "O prazo de inscrição deve ser futuro e vir antes do início e do fim da votação.",
        ));
    }

    repository.configure(actor, id, settings).await
}

/// Cria o ciclo de inscrições, votação e posse definido pela comissão.
pub async fn configure_automated(
    repository: &impl ElectionSetupRepository,
    actor: SetupActor,
    id: Uuid,
    settings: Configuration,
    automated: AutomatedConfiguration,
    now: DateTime<Utc>,
) -> Result<(), SetupError> {
    let br = chrono::FixedOffset::west_opt(3 * 3600).expect("UTC-03 válido");
    if settings.starts_at <= now
        || settings.ends_at <= settings.starts_at
        || settings.starts_at.nanosecond() != 0
        || settings.ends_at.nanosecond() != 0
        || automated.takeover_date < settings.ends_at.with_timezone(&br).date_naive()
        || (automated.confidential != automated.credential.is_some())
    {
        return Err(SetupError::Invalid(
            "Informe início futuro, encerramento posterior e uma data de posse a partir do encerramento.",
        ));
    }
    repository
        .configure_automated(actor, id, settings, automated)
        .await
}
