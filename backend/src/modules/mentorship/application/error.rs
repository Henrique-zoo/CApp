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

/// Motivo pelo qual o pareamento manual foi recusado (§ 9.2).
///
/// Cada motivo é uma regra do vínculo, distinguida para a gestão corrigir a
/// seleção. A recusa por permissão ou por participante fora do programa não
/// está aqui: são [`ProgramError::Forbidden`] e [`ProgramError::ParticipantNotFound`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairingRefusal {
    /// Faltou selecionar o padrinho, o afilhado ou os dois.
    IncompleteSelection,
    /// Padrinho e afilhado são a mesma inscrição.
    SameParticipant,
    /// O padrinho não é veterano ou o afilhado não é calouro.
    RoleMismatch,
    /// Uma das inscrições já foi encerrada.
    InactiveParticipant,
    /// O programa não aceita vínculo: rascunho, encerrado ou fora da vigência.
    ProgramNotAcceptingPairings,
    /// O par já tem vínculo vigente.
    AlreadyPaired,
    /// O afilhado já tem o número de padrinhos vigentes que o programa permite.
    MentorCapacityReached,
}

impl PairingRefusal {
    /// Código estável usado nos contratos textuais (`details.reason`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::IncompleteSelection => "incomplete_selection",
            Self::SameParticipant => "same_participant",
            Self::RoleMismatch => "role_mismatch",
            Self::InactiveParticipant => "inactive_participant",
            Self::ProgramNotAcceptingPairings => "program_not_accepting_pairings",
            Self::AlreadyPaired => "already_paired",
            Self::MentorCapacityReached => "mentor_capacity_reached",
        }
    }

    /// Mensagem em português apresentada ao cliente.
    pub fn message(self) -> &'static str {
        match self {
            Self::IncompleteSelection => "Selecione um padrinho e um afilhado para formar o par.",
            Self::SameParticipant => "Padrinho e afilhado devem ser participantes diferentes.",
            Self::RoleMismatch => "O padrinho deve ser veterano e o afilhado, calouro.",
            Self::InactiveParticipant => "Um dos participantes já saiu do programa.",
            Self::ProgramNotAcceptingPairings => "O programa não está aceitando pareamentos.",
            Self::AlreadyPaired => "Este padrinho e este afilhado já estão pareados.",
            Self::MentorCapacityReached => {
                "O afilhado já tem o número máximo de padrinhos do programa."
            }
        }
    }

    /// Indica recusa por seleção malformada (mesmo participante ou papéis
    /// trocados), distinta de um conflito com o estado do programa.
    pub fn is_invalid_selection(self) -> bool {
        matches!(self, Self::SameParticipant | Self::RoleMismatch)
    }

    /// Indica seleção ausente, tratada como requisição incompleta.
    pub fn is_incomplete(self) -> bool {
        self == Self::IncompleteSelection
    }
}

/// Recusas e falhas dos casos de uso do programa: configuração (§ 9.4),
/// inscrição de participantes (§ 9.1) e pareamento manual (§ 9.2).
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

    /// O pareamento viola uma regra do vínculo; o motivo orienta a gestão.
    #[error("{}", .0.message())]
    PairingRefused(PairingRefusal),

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

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [PairingRefusal; 7] = [
        PairingRefusal::IncompleteSelection,
        PairingRefusal::SameParticipant,
        PairingRefusal::RoleMismatch,
        PairingRefusal::InactiveParticipant,
        PairingRefusal::ProgramNotAcceptingPairings,
        PairingRefusal::AlreadyPaired,
        PairingRefusal::MentorCapacityReached,
    ];

    #[test]
    fn pairing_refusal_codes_are_unique_and_messages_filled() {
        let mut codes: Vec<_> = ALL.iter().map(|r| r.as_str()).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), ALL.len());
        assert!(ALL.iter().all(|r| !r.message().is_empty()));
    }

    #[test]
    fn only_selection_problems_are_incomplete_or_invalid() {
        let incomplete: Vec<_> = ALL.iter().filter(|r| r.is_incomplete()).collect();
        let invalid: Vec<_> = ALL.iter().filter(|r| r.is_invalid_selection()).collect();

        assert_eq!(incomplete, [&PairingRefusal::IncompleteSelection]);
        assert_eq!(
            invalid,
            [
                &PairingRefusal::SameParticipant,
                &PairingRefusal::RoleMismatch
            ]
        );
    }

    #[test]
    fn pairing_refused_displays_the_refusal_message() {
        let error = ProgramError::PairingRefused(PairingRefusal::AlreadyPaired);

        assert_eq!(error.to_string(), PairingRefusal::AlreadyPaired.message());
    }
}
