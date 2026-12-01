//! Serviços de aplicação do módulo de apadrinhamento.
//!
//! [`program_configuration`] coordena regras de domínio, autorização e
//! persistência nos casos de uso de configuração do programa (§ 9.4).
//! [`participant_enrollment`] faz o mesmo para a inscrição, a saída e o
//! gerenciamento de participantes (§ 9.1). [`manual_pairing`] forma e lista os
//! vínculos de padrinho e afilhado definidos pela gestão (§ 9.2).

pub mod manual_pairing;
pub mod participant_enrollment;
pub mod program_configuration;

pub use manual_pairing::ManualPairingService;
pub use participant_enrollment::ParticipantEnrollmentService;
pub use program_configuration::{ConfiguredProgram, ProgramConfigurationService};
