//! Invariantes e regras de negócio do módulo de notícias.
//!
//! Centraliza as definições de erros de domínio e restrições sobre
//! artigos, ciclo de vida e operações editoriais.

use uuid::Uuid;

use crate::modules::news::domain::entities::NewsStatus;

/// Erros decorrentes da violação de regras e invariantes de domínio de notícias.
#[derive(Debug, thiserror::Error, PartialEq, Eq, Clone)]
pub enum NewsDomainError {
    /// A transição de estado solicitada não é válida para o ciclo editorial.
    #[error("Transição de status inválida de '{current}' para '{target}'.")]
    InvalidStatusTransition {
        /// Estado atual da notícia.
        current: NewsStatus,
        /// Estado de destino pretendido.
        target: NewsStatus,
    },

    /// A notícia já se encontra arquivada e não admite novas transições ou arquivamento repetido.
    #[error("A notícia com ID '{id}' já se encontra arquivada.")]
    ArticleAlreadyArchived {
        /// Identificador da notícia.
        id: Uuid,
    },

    /// Tentativa de modificar o conteúdo de um artigo arquivado.
    #[error("Não é permitido alterar o conteúdo de uma notícia já arquivada.")]
    ArchivedArticleCannotBeModified,

    /// O título fornecido é vazio ou composto apenas de espaços em branco.
    #[error("O título da notícia não pode ser vazio.")]
    EmptyTitle,

    /// O corpo fornecido é vazio ou composto apenas de espaços em branco.
    #[error("O corpo da notícia não pode ser vazio.")]
    EmptyBody,

    /// Representação textual de status não reconhecida pelo sistema.
    #[error("O valor '{0}' não corresponde a um status de notícia válido.")]
    UnknownStatus(String),

    /// Revisões começam em 1.
    #[error("Revisão de notícia inválida: {0} (mínimo 1).")]
    InvalidRevision(i32),

    /// A decisão de homologação avaliou outra revisão da notícia.
    #[error(
        "A revisão avaliada ({reviewed_revision}) não corresponde à revisão atual da notícia ({current_revision})."
    )]
    RevisionMismatch {
        /// Revisão atual da notícia.
        current_revision: i32,
        /// Revisão avaliada pelo homologador.
        reviewed_revision: i32,
    },

    /// A decisão de homologação pertence a outra notícia.
    #[error("A decisão de homologação pertence a outra notícia.")]
    ReviewForAnotherArticle,

    /// O motivo de uma decisão, quando informado, não pode ser vazio.
    #[error("O motivo da decisão não pode ser vazio.")]
    EmptyReviewReason,

    /// Uma notícia não pode ser compartilhada com o próprio CA autor.
    #[error("A notícia não pode ser compartilhada com o próprio Centro Acadêmico autor.")]
    ShareWithOwnAcademicCenter,

    /// Somente notícias publicadas podem ser compartilhadas.
    #[error("Somente notícias publicadas podem ser compartilhadas com outros Centros Acadêmicos.")]
    CannotShareUnpublishedArticle,

    /// O compartilhamento já recebeu decisão do CA destinatário.
    #[error("O compartilhamento já foi aceito ou rejeitado.")]
    ShareAlreadyDecided,

    /// A decisão não pode ser anterior ao pedido de compartilhamento.
    #[error("A decisão do compartilhamento não pode ser anterior à solicitação.")]
    InconsistentShareDecisionDate,

    /// O valor não corresponde a um status de compartilhamento válido.
    #[error("O valor '{0}' não corresponde a um status de compartilhamento válido.")]
    UnknownShareStatus(String),
}
