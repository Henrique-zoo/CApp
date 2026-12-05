//! Adaptadores de persistência dos Centros Acadêmicos.
//!
//! As implementações usam a mesma base PostgreSQL. O cadastro combina a
//! escrita dos cursos, cargos, gestão e mandato na mesma transação. Os
//! adaptadores em memória atendem testes e o contexto ativo de navegação.

mod academic_centers;
mod active_context;
mod mandates;
mod polls;
mod roles;

pub use academic_centers::{AcademicCenterRow, InMemoryAcademicCenterRepository};
pub use active_context::{
    ActiveContextSessionStore, ContextCenterRepository, InMemoryActiveContextSessionStore,
    InMemoryContextCenterRepository,
};
pub use mandates::InMemoryMandateRepository;
pub use polls::{InMemoryPollRepository, PollOptionRow, PollVoteRow, StudentPollRow};
pub(crate) use roles::has_management_permission;
pub use roles::{InMemoryRoleAssignmentRepository, InMemoryRoleRepository};
