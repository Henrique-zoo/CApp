//! Decisão de homologação de uma revisão específica de notícia.
//!
//! Espelha a tabela `news_review` e segue o padrão de `EventReview`: a decisão
//! vale apenas para `reviewed_revision`, de modo que uma edição posterior
//! exige nova homologação.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Decisão de homologação, mapeada ao enum PostgreSQL `publication_review_decision`.
///
/// Reaproveita o tipo do módulo de eventos, que já é dono do enum no banco.
pub use crate::modules::events::domain::entities::PublicationReviewDecision;
use crate::modules::news::domain::rules::NewsDomainError;

/// Registro imutável da decisão de um homologador sobre uma revisão de notícia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewsReview {
    id: Uuid,
    news_id: Uuid,
    reviewer_id: Uuid,
    reviewed_revision: i32,
    decision: PublicationReviewDecision,
    reason: Option<String>,
    decided_at: DateTime<Utc>,
}

impl NewsReview {
    /// Cria ou reconstrói uma decisão validando suas invariantes.
    ///
    /// # Erros
    ///
    /// - [`NewsDomainError::InvalidRevision`] se `reviewed_revision < 1`.
    /// - [`NewsDomainError::EmptyReviewReason`] se `reason` for informado em branco.
    pub fn new(
        id: Uuid,
        news_id: Uuid,
        reviewer_id: Uuid,
        reviewed_revision: i32,
        decision: PublicationReviewDecision,
        reason: Option<String>,
        decided_at: DateTime<Utc>,
    ) -> Result<Self, NewsDomainError> {
        if reviewed_revision < 1 {
            return Err(NewsDomainError::InvalidRevision(reviewed_revision));
        }
        let reason = match reason {
            Some(text) if text.trim().is_empty() => {
                return Err(NewsDomainError::EmptyReviewReason);
            }
            Some(text) => Some(text.trim().to_string()),
            None => None,
        };

        Ok(Self {
            id,
            news_id,
            reviewer_id,
            reviewed_revision,
            decision,
            reason,
            decided_at,
        })
    }

    /// Cria uma aprovação da revisão informada.
    ///
    /// # Erros
    ///
    /// Os mesmos de [`NewsReview::new`].
    pub fn approve(
        news_id: Uuid,
        reviewer_id: Uuid,
        reviewed_revision: i32,
        decided_at: DateTime<Utc>,
    ) -> Result<Self, NewsDomainError> {
        Self::new(
            Uuid::new_v4(),
            news_id,
            reviewer_id,
            reviewed_revision,
            PublicationReviewDecision::Approved,
            None,
            decided_at,
        )
    }

    /// Cria uma rejeição da revisão informada.
    ///
    /// # Erros
    ///
    /// Os mesmos de [`NewsReview::new`].
    pub fn reject(
        news_id: Uuid,
        reviewer_id: Uuid,
        reviewed_revision: i32,
        reason: Option<String>,
        decided_at: DateTime<Utc>,
    ) -> Result<Self, NewsDomainError> {
        Self::new(
            Uuid::new_v4(),
            news_id,
            reviewer_id,
            reviewed_revision,
            PublicationReviewDecision::Rejected,
            reason,
            decided_at,
        )
    }

    /// Identificador da decisão.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// Notícia avaliada.
    #[must_use]
    pub const fn news_id(&self) -> Uuid {
        self.news_id
    }

    /// Usuário homologador.
    #[must_use]
    pub const fn reviewer_id(&self) -> Uuid {
        self.reviewer_id
    }

    /// Revisão da notícia à qual a decisão se aplica.
    #[must_use]
    pub const fn reviewed_revision(&self) -> i32 {
        self.reviewed_revision
    }

    /// Decisão registrada.
    #[must_use]
    pub const fn decision(&self) -> PublicationReviewDecision {
        self.decision
    }

    /// Motivo informado, se houver.
    #[must_use]
    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }

    /// Instante da decisão.
    #[must_use]
    pub const fn decided_at(&self) -> DateTime<Utc> {
        self.decided_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deve_recusar_revisao_menor_que_um() {
        let erro = NewsReview::approve(Uuid::new_v4(), Uuid::new_v4(), 0, Utc::now()).unwrap_err();
        assert_eq!(erro, NewsDomainError::InvalidRevision(0));
    }

    #[test]
    fn deve_recusar_motivo_em_branco() {
        let erro = NewsReview::reject(
            Uuid::new_v4(),
            Uuid::new_v4(),
            1,
            Some("   ".to_string()),
            Utc::now(),
        )
        .unwrap_err();
        assert_eq!(erro, NewsDomainError::EmptyReviewReason);
    }

    #[test]
    fn deve_registrar_rejeicao_com_motivo_normalizado() {
        let review = NewsReview::reject(
            Uuid::new_v4(),
            Uuid::new_v4(),
            3,
            Some("  Faltou a pauta  ".to_string()),
            Utc::now(),
        )
        .unwrap();
        assert_eq!(review.decision(), PublicationReviewDecision::Rejected);
        assert_eq!(review.reviewed_revision(), 3);
        assert_eq!(review.reason(), Some("Faltou a pauta"));
    }
}
