//! Proposta de compartilhamento de notícia entre Centros Acadêmicos.
//!
//! Espelha a tabela `news_share`. O CA autor propõe o compartilhamento de uma
//! revisão publicada; o CA destinatário mantém autonomia para aceitar ou rejeitar.

use std::{fmt, str::FromStr};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{NewsArticle, NewsStatus};
use crate::modules::news::domain::rules::NewsDomainError;

/// Situação da proposta de compartilhamento no CA destinatário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NewsShareStatus {
    /// Aguardando decisão do CA destinatário.
    #[default]
    Pending,
    /// Aceito: a notícia pode aparecer no mural do CA destinatário.
    Accepted,
    /// Rejeitado pelo CA destinatário.
    Rejected,
}

impl NewsShareStatus {
    /// Representação textual canônica, igual ao enum PostgreSQL `news_share_status`.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
        }
    }
}

impl fmt::Display for NewsShareStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for NewsShareStatus {
    type Err = NewsDomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "pending" => Ok(Self::Pending),
            "accepted" => Ok(Self::Accepted),
            "rejected" => Ok(Self::Rejected),
            other => Err(NewsDomainError::UnknownShareStatus(other.to_string())),
        }
    }
}

/// Proposta de compartilhamento de uma revisão de notícia com outro CA.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewsShare {
    id: Uuid,
    news_id: Uuid,
    target_ca_id: Uuid,
    shared_revision: i32,
    status: NewsShareStatus,
    requested_by: Uuid,
    requested_at: DateTime<Utc>,
    decided_by: Option<Uuid>,
    decided_at: Option<DateTime<Utc>>,
}

impl NewsShare {
    /// Propõe o compartilhamento da revisão atual de uma notícia publicada.
    ///
    /// # Erros
    ///
    /// - [`NewsDomainError::CannotShareUnpublishedArticle`] se a notícia não estiver publicada.
    /// - [`NewsDomainError::ShareWithOwnAcademicCenter`] se o destino for o próprio CA autor.
    pub fn propose(
        article: &NewsArticle,
        target_ca_id: Uuid,
        requested_by: Uuid,
        requested_at: DateTime<Utc>,
    ) -> Result<Self, NewsDomainError> {
        if article.status != NewsStatus::Published {
            return Err(NewsDomainError::CannotShareUnpublishedArticle);
        }
        if article.ca_id == target_ca_id {
            return Err(NewsDomainError::ShareWithOwnAcademicCenter);
        }

        Ok(Self {
            id: Uuid::new_v4(),
            news_id: article.id,
            target_ca_id,
            shared_revision: article.revision,
            status: NewsShareStatus::Pending,
            requested_by,
            requested_at,
            decided_by: None,
            decided_at: None,
        })
    }

    /// Reconstrói um compartilhamento já persistido.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn reconstruct(
        id: Uuid,
        news_id: Uuid,
        target_ca_id: Uuid,
        shared_revision: i32,
        status: NewsShareStatus,
        requested_by: Uuid,
        requested_at: DateTime<Utc>,
        decided_by: Option<Uuid>,
        decided_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            news_id,
            target_ca_id,
            shared_revision,
            status,
            requested_by,
            requested_at,
            decided_by,
            decided_at,
        }
    }

    /// Registra o aceite pelo CA destinatário.
    ///
    /// # Erros
    ///
    /// - [`NewsDomainError::ShareAlreadyDecided`] se a proposta não estiver pendente.
    /// - [`NewsDomainError::InconsistentShareDecisionDate`] se `decided_at` for anterior ao pedido.
    pub fn accept(
        &mut self,
        decided_by: Uuid,
        decided_at: DateTime<Utc>,
    ) -> Result<(), NewsDomainError> {
        self.decide(NewsShareStatus::Accepted, decided_by, decided_at)
    }

    /// Registra a rejeição pelo CA destinatário.
    ///
    /// # Erros
    ///
    /// Os mesmos de [`NewsShare::accept`].
    pub fn reject(
        &mut self,
        decided_by: Uuid,
        decided_at: DateTime<Utc>,
    ) -> Result<(), NewsDomainError> {
        self.decide(NewsShareStatus::Rejected, decided_by, decided_at)
    }

    fn decide(
        &mut self,
        status: NewsShareStatus,
        decided_by: Uuid,
        decided_at: DateTime<Utc>,
    ) -> Result<(), NewsDomainError> {
        if self.status != NewsShareStatus::Pending {
            return Err(NewsDomainError::ShareAlreadyDecided);
        }
        if decided_at < self.requested_at {
            return Err(NewsDomainError::InconsistentShareDecisionDate);
        }
        self.status = status;
        self.decided_by = Some(decided_by);
        self.decided_at = Some(decided_at);
        Ok(())
    }

    /// Identificador do compartilhamento.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// Notícia compartilhada.
    #[must_use]
    pub const fn news_id(&self) -> Uuid {
        self.news_id
    }

    /// CA destinatário.
    #[must_use]
    pub const fn target_ca_id(&self) -> Uuid {
        self.target_ca_id
    }

    /// Revisão compartilhada.
    #[must_use]
    pub const fn shared_revision(&self) -> i32 {
        self.shared_revision
    }

    /// Situação atual.
    #[must_use]
    pub const fn status(&self) -> NewsShareStatus {
        self.status
    }

    /// Usuário que propôs o compartilhamento.
    #[must_use]
    pub const fn requested_by(&self) -> Uuid {
        self.requested_by
    }

    /// Instante da proposta.
    #[must_use]
    pub const fn requested_at(&self) -> DateTime<Utc> {
        self.requested_at
    }

    /// Usuário do CA destinatário que decidiu, se houver.
    #[must_use]
    pub const fn decided_by(&self) -> Option<Uuid> {
        self.decided_by
    }

    /// Instante da decisão, se houver.
    #[must_use]
    pub const fn decided_at(&self) -> Option<DateTime<Utc>> {
        self.decided_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noticia_publicada() -> NewsArticle {
        let mut artigo = NewsArticle::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            "Calourada".to_string(),
            "Programação da calourada".to_string(),
            Utc::now(),
        )
        .unwrap();
        artigo.publish(Utc::now()).unwrap();
        artigo
    }

    #[test]
    fn deve_propor_compartilhamento_da_revisao_publicada() {
        let artigo = noticia_publicada();
        let destino = Uuid::new_v4();
        let share = NewsShare::propose(&artigo, destino, artigo.author_id, Utc::now()).unwrap();

        assert_eq!(share.status(), NewsShareStatus::Pending);
        assert_eq!(share.news_id(), artigo.id);
        assert_eq!(share.target_ca_id(), destino);
        assert_eq!(share.shared_revision(), artigo.revision);
    }

    #[test]
    fn deve_recusar_compartilhar_noticia_nao_publicada() {
        let artigo = NewsArticle::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            "Rascunho".to_string(),
            "Ainda não publicada".to_string(),
            Utc::now(),
        )
        .unwrap();
        let erro =
            NewsShare::propose(&artigo, Uuid::new_v4(), artigo.author_id, Utc::now()).unwrap_err();
        assert_eq!(erro, NewsDomainError::CannotShareUnpublishedArticle);
    }

    #[test]
    fn deve_recusar_compartilhar_com_o_proprio_ca() {
        let artigo = noticia_publicada();
        let erro =
            NewsShare::propose(&artigo, artigo.ca_id, artigo.author_id, Utc::now()).unwrap_err();
        assert_eq!(erro, NewsDomainError::ShareWithOwnAcademicCenter);
    }

    #[test]
    fn deve_aceitar_uma_vez_e_recusar_nova_decisao() {
        let artigo = noticia_publicada();
        let mut share =
            NewsShare::propose(&artigo, Uuid::new_v4(), artigo.author_id, Utc::now()).unwrap();
        let gestor_destino = Uuid::new_v4();

        share.accept(gestor_destino, Utc::now()).unwrap();
        assert_eq!(share.status(), NewsShareStatus::Accepted);
        assert_eq!(share.decided_by(), Some(gestor_destino));

        let erro = share.reject(gestor_destino, Utc::now()).unwrap_err();
        assert_eq!(erro, NewsDomainError::ShareAlreadyDecided);
    }

    #[test]
    fn deve_recusar_decisao_anterior_ao_pedido() {
        let artigo = noticia_publicada();
        let pedido = Utc::now();
        let mut share =
            NewsShare::propose(&artigo, Uuid::new_v4(), artigo.author_id, pedido).unwrap();

        let erro = share
            .reject(Uuid::new_v4(), pedido - chrono::Duration::minutes(1))
            .unwrap_err();
        assert_eq!(erro, NewsDomainError::InconsistentShareDecisionDate);
    }

    #[test]
    fn deve_converter_status_de_texto() {
        assert_eq!("accepted".parse(), Ok(NewsShareStatus::Accepted));
        assert!("outro".parse::<NewsShareStatus>().is_err());
    }
}
