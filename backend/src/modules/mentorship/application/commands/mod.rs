//! Comandos do módulo de apadrinhamento.
//!
//! [`program`] reúne os comandos de criação, configuração, abertura e encerramento
//! do programa. Os casos de uso que os executam estão em
//! [`services`](super::services).

pub mod program;

pub use program::{CloseProgram, ConfigureProgram, CreateProgram, OpenProgram};
