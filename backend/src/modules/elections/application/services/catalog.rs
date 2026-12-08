//! Descoberta de eleições pelo Centro Acadêmico ativo da navegação.
//!
//! A listagem permite chegar aos recursos eleitorais pelo CA escolhido. A
//! consulta recebe o vínculo institucional já autenticado e usa o UID ao
//! distinguir eleições publicadas das que ainda estão sendo preparadas.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::elections::{
    application::{board::BoardError, ports::ElectionCatalogRepository},
    domain::identifiers::{AcademicCenterId, ElectionId},
};

/// Identificação, calendário e estado exibidos na lista de eleições do CA.
pub struct ElectionSummary {
    /// Eleição que pode ser aberta pelo aplicativo.
    pub id: ElectionId,
    /// Início planejado.
    pub starts_at: DateTime<Utc>,
    /// Encerramento planejado.
    pub ends_at: DateTime<Utc>,
    /// Estado persistido, como `preparing` ou `published`.
    pub status: String,
}

/// Lista as eleições do CA da instituição autenticada, a partir das mais recentes.
///
/// `center` identifica o CA selecionado e `institution` vem da evidência
/// institucional. `firebase_uid` permite ao repositório verificar a designação
/// da sessão. A gestão eleitoral também pode consultar os pleitos em preparação.
/// Devolve lista vazia para CA indisponível ou de outra instituição.
///
/// # Erros
///
/// Propaga falhas de consulta ao catálogo.
pub async fn list_elections(
    repository: &impl ElectionCatalogRepository,
    center: AcademicCenterId,
    institution: Uuid,
    firebase_uid: &str,
    manages_commission: bool,
) -> Result<Vec<ElectionSummary>, BoardError> {
    repository
        .list_visible(center, institution, firebase_uid, manages_commission)
        .await
}
