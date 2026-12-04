//! Camada de persistência e autorização do módulo de eventos.
//!
//! [`repository`] disponibiliza os adaptadores PostgreSQL [`PostgresEventRepository`]
//! e [`PostgresEventAuthorizationService`], além do repositório em memória
//! [`InMemoryEventRepository`].

pub mod repository;

pub use repository::{PostgresEventAuthorizationService, PostgresEventRepository};

pub use crate::modules::events::application::InMemoryEventRepository;
