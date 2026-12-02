//! Consultas sobre o programa de apadrinhamento.

use uuid::Uuid;

/// Lê a configuração e o estado de um programa.
///
/// Restrita a quem pode gerir o apadrinhamento.
#[derive(Debug, Clone, Copy)]
pub struct GetProgramConfiguration {
    /// Usuário que consulta.
    pub actor: Uuid,
    /// Programa consultado.
    pub program_id: Uuid,
}
