//! Casos de uso eleitorais que coordenam o domínio e as portas de aplicação.
//!
//! Consultas usadas pelo aplicativo também pertencem a este módulo, onde
//! recebem as dependências de leitura e aplicam as regras de acesso do caso de uso.

pub mod administration;
pub mod board;
pub mod catalog;
pub mod cycle;
pub mod preparation;
pub mod setup;
pub mod slates;
pub mod tally;
pub mod voter_registration;
