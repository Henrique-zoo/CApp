//! Serviços de aplicação do módulo de apadrinhamento.
//!
//! [`program_configuration`] coordena regras de domínio, autorização e
//! persistência nos casos de uso de configuração do programa (§ 9.4).

pub mod program_configuration;

pub use program_configuration::{ConfiguredProgram, ProgramConfigurationService};
