//! Comandos do módulo de apadrinhamento.
//!
//! [`program`] reúne os comandos de criação, configuração, abertura e encerramento
//! do programa; [`participant`] os de inscrição, saída e remoção de participantes.
//! Os casos de uso que os executam estão em [`services`](super::services).

pub mod participant;
pub mod program;

pub use participant::{EnrollParticipant, LeaveProgram, RemoveParticipant};
pub use program::{CloseProgram, ConfigureProgram, CreateProgram, OpenProgram};
