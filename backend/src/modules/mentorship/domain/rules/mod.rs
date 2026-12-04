//! Regras do módulo de apadrinhamento, independentes de transporte e persistência.
//!
//! [`ParticipationPolicy`] consolida limite de padrinhos por calouro, alcance
//! entre cursos e elegibilidade de pares, compartilhada pelo pareamento manual e
//! pelas estratégias automáticas.

pub mod participation;

pub use participation::ParticipationPolicy;
