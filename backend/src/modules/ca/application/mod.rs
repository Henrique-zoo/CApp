//! Casos de uso e fronteiras da gestão dos Centros Acadêmicos.
//!
//! [`services`] coordena o catálogo, o cadastro e a avaliação de permissões.
//! [`commands`] contém as alterações de estado e os dados que as coordenam.
//! [`queries`] reúne as leituras de mandatos e enquetes usadas pela API.
//! [`ports`] define o acesso a persistência e autorização para que esses fluxos
//! independam de Axum e PostgreSQL. [`error`] distingue falhas de validação,
//! acesso e persistência antes da conversão para o contrato HTTP.

pub mod commands;
pub mod error;
pub mod ports;
pub mod queries;
pub mod services;
#[cfg(test)]
mod tests;
pub use error::*;
pub use ports::*;
pub use services::ActiveContextService;
pub use services::*;
