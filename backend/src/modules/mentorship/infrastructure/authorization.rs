//! Consulta a permissão de apadrinhamento nos cargos da gestão do CA.
//!
//! A criação usa o CA da operação. A configuração, os participantes e os
//! pareamentos usam o CA registrado no programa, inclusive após troca de gestão.

use uuid::Uuid;

use crate::{
    infrastructure::database::PgDatabase,
    modules::{
        ca::{domain::entities::Permission, infrastructure::repository},
        mentorship::{
            application::{error::ProgramError, ports::MentorshipAuthorization},
            domain::entities::MentorshipProgram,
        },
    },
};

/// Adaptador PostgreSQL que usa a autorização compartilhada pelo módulo de CAs.
#[derive(Debug, Clone)]
pub struct AcademicCenterMentorshipAuthorization {
    database: PgDatabase,
}

impl AcademicCenterMentorshipAuthorization {
    /// Usa o mesmo banco consultado pelas operações de gestão do CA.
    pub fn new(database: PgDatabase) -> Self {
        Self { database }
    }
}

#[async_trait::async_trait]
impl MentorshipAuthorization for AcademicCenterMentorshipAuthorization {
    async fn can_create_program(&self, actor: Uuid, ca_id: Uuid) -> Result<bool, ProgramError> {
        repository::has_management_permission(
            &self.database.pool,
            ca_id,
            actor,
            Permission::ManageMentorship,
        )
        .await
        .map_err(|error| ProgramError::Storage(Box::new(error)))
    }

    async fn can_manage_program(
        &self,
        actor: Uuid,
        program: &MentorshipProgram,
    ) -> Result<bool, ProgramError> {
        self.can_create_program(actor, program.ca_id()).await
    }
}
