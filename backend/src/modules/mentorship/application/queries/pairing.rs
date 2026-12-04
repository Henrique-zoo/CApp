//! Consulta dos pareamentos de um programa (§ 9.2).

use uuid::Uuid;

use crate::modules::mentorship::domain::MentorshipMatchStatus;

/// Lista os vínculos de um programa, com filtro opcional de situação.
///
/// Restrita a quem pode gerir o apadrinhamento.
#[derive(Debug, Clone, Copy)]
pub struct ListPairings {
    /// Gestor que consulta.
    pub actor: Uuid,
    /// Programa consultado.
    pub program_id: Uuid,
    /// Mantém só a situação informada; `None` lista vigentes e encerrados.
    pub status: Option<MentorshipMatchStatus>,
}
