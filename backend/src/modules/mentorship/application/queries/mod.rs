//! Consultas do módulo de apadrinhamento.
//!
//! [`program`] reúne a leitura da configuração do programa; [`participant`] a
//! leitura da inscrição, dos participantes e dos programas abertos. Os casos de
//! uso que as executam estão em [`services`](super::services).

pub mod participant;
pub mod program;

pub use participant::{GetOwnParticipation, ListOpenPrograms, ListParticipants};
pub use program::GetProgramConfiguration;
