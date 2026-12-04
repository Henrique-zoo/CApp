//! Camada de persistência para o módulo de Centros Acadêmicos.
//!
//! [`repository`] reúne os adaptadores de cadastro e catálogo de CAs, gestão,
//! mandatos, consultas e contexto de navegação.

pub mod repository;
pub use repository::{
    AcademicCenterRow, ActiveContextSessionStore, InMemoryAcademicCenterRepository,
    InMemoryActiveContextSessionStore, InMemoryContextCenterRepository, InMemoryMandateRepository,
    InMemoryPollRepository, MandateMemberRow, MandateRow, PollOptionRow, PollVoteRow,
    StudentPollRow,
};
