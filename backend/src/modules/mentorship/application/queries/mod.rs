//! Consultas do módulo de apadrinhamento.
//!
//! [`program`] reúne a leitura da configuração do programa. O caso de uso que a
//! executa está em [`services`](super::services).

pub mod program;

pub use program::GetProgramConfiguration;
