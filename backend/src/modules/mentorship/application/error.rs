//! Erros dos casos de uso e das portas de configuração do programa.
//!
//! Os erros não dependem de HTTP nem de detalhes de persistência. A camada API
//! decide o código de status e a mensagem apresentada ao cliente.

use crate::modules::mentorship::domain::MatchingStrategy;
use crate::modules::mentorship::domain::entities::program::{
    InvalidProgram, ReconfigurationError, UnavailableStrategy,
};

/// Motivo pelo qual um usuário não pode se inscrever no programa (§ 9.1 e § 9.6).
///
/// Distingue as duas recusas de elegibilidade para a interface orientar o
/// usuário: comprovar a condição de estudante ou escolher outro papel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotEligibleReason {
    /// Sem verificação estudantil válida perante a instituição do CA.
    NotVerifiedStudent,
    /// Veterano de curso fora do alcance do programa (`allow_other_courses` desligado).
    CourseNotAllowed,
}

impl NotEligibleReason {
    /// Código estável usado nos contratos textuais (`details.reason`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotVerifiedStudent => "not_verified_student",
            Self::CourseNotAllowed => "course_not_allowed",
        }
    }
}

/// Recusas e falhas dos casos de uso do programa: configuração (§ 9.4) e
/// inscrição de participantes (§ 9.1).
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

    /// O usuário não atende às condições para se inscrever; o motivo orienta a UI.
    #[error("Usuário não elegível para o programa")]
    NotEligible(NotEligibleReason),

    /// O usuário já tem inscrição neste programa, inclusive depois de sair.
    #[error("Usuário já inscrito neste programa")]
    AlreadyEnrolled,

    /// O programa não aceita inscrições: rascunho, encerrado ou fora da vigência.
    #[error("O programa não está aceitando inscrições")]
    EnrollmentClosed,

    /// A inscrição procurada não existe no programa.
    #[error("Participante não encontrado no programa")]
    ParticipantNotFound,

    /// A operação não cabe no estado da inscrição (por exemplo, sair duas vezes).
    #[error("O estado atual da inscrição não permite esta operação")]
    InvalidParticipant,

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
