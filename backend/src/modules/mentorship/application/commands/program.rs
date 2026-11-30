//! Comandos que alteram o programa de apadrinhamento.
//!
//! São dados de entrada tipados, sem HTTP. `actor` é o usuário autenticado; a
//! permissão é conferida pelo serviço, não pelo comando.

use uuid::Uuid;

use crate::modules::mentorship::domain::entities::program::ProgramConfig;

/// Cria um programa em rascunho com a configuração inicial.
#[derive(Debug, Clone)]
pub struct CreateProgram {
    /// Usuário que cria o programa; passa a ser o criador registrado.
    pub actor: Uuid,
    /// CA dono do programa.
    pub ca_id: Uuid,
    /// Configuração inicial (nome, estratégia, padrinhos, cursos e vigência).
    pub config: ProgramConfig,
}

/// Substitui a configuração de um programa que ainda não foi encerrado.
///
/// A mudança não retroage sobre participantes nem vínculos existentes.
#[derive(Debug, Clone)]
pub struct ConfigureProgram {
    /// Usuário que configura.
    pub actor: Uuid,
    /// Programa a reconfigurar.
    pub program_id: Uuid,
    /// Nova configuração completa.
    pub config: ProgramConfig,
}

/// Abre um programa em rascunho.
#[derive(Debug, Clone, Copy)]
pub struct OpenProgram {
    /// Usuário que abre.
    pub actor: Uuid,
    /// Programa a abrir.
    pub program_id: Uuid,
}

/// Encerra um programa aberto.
#[derive(Debug, Clone, Copy)]
pub struct CloseProgram {
    /// Usuário que encerra.
    pub actor: Uuid,
    /// Programa a encerrar.
    pub program_id: Uuid,
}
