//! Erros dos casos de uso e das portas de configuração do programa.
//!
//! Os erros não dependem de HTTP nem de detalhes de persistência. A camada API
//! decide o código de status e a mensagem apresentada ao cliente.

use crate::modules::mentorship::domain::MatchingStrategy;
use crate::modules::mentorship::domain::entities::program::{
    InvalidProgram, ReconfigurationError, UnavailableStrategy,
};

/// Recusas e falhas dos casos de uso de configuração do programa (§ 9.4).
#[derive(Debug, thiserror::Error)]
pub enum ProgramError {
    /// O programa, ou o CA ao criar um programa, não existe.
    #[error("Programa de apadrinhamento inexistente")]
    NotFound,

    /// O ator não tem permissão para gerir o apadrinhamento.
    #[error("Sem permissão para gerenciar o apadrinhamento")]
    Forbidden,

    /// Nome vazio, limite de padrinhos não positivo ou janela de datas inválida.
    #[error("Configuração do programa inválida")]
    InvalidConfiguration,

    /// A estratégia existe no tipo, mas ainda não está habilitada no MVP.
    #[error("Estratégia de matching indisponível: {}", .0.as_str())]
    StrategyUnavailable(MatchingStrategy),

    /// A operação não cabe no estado atual do programa (por exemplo, abrir um
    /// programa já aberto ou reconfigurar um encerrado).
    #[error("O estado atual do programa não permite esta operação")]
    InvalidState,

    /// Falha técnica sem confirmação da operação.
    #[error("Falha no armazenamento do programa de apadrinhamento")]
    Storage(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl From<UnavailableStrategy> for ProgramError {
    fn from(unavailable: UnavailableStrategy) -> Self {
        Self::StrategyUnavailable(unavailable.0)
    }
}

impl From<ReconfigurationError> for ProgramError {
    fn from(error: ReconfigurationError) -> Self {
        match error {
            ReconfigurationError::Invalid(InvalidProgram) => Self::InvalidConfiguration,
            ReconfigurationError::StrategyUnavailable(unavailable) => unavailable.into(),
        }
    }
}
