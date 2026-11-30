//! Autorização provisória de "Gerenciar o apadrinhamento".
//!
//! **Isto não é RBAC.** Ainda não existem tabelas de cargos e permissões, então
//! a regra vigente é uma aproximação deliberadamente simples:
//!
//! - criar programa no CA: apenas quem criou o CA (`academic_center.created_by_id`);
//! - ler, configurar, abrir e encerrar um programa: quem criou o programa ou quem
//!   criou o CA do programa.
//!
//! A regra fica inteira neste arquivo, atrás de [`MentorshipAuthorization`]. Quando
//! o RBAC existir, basta uma nova implementação da porta que consulte o cargo do
//! usuário no CA; serviço, API e testes de aplicação não mudam. Um CA sem
//! `created_by_id` (nulo) não autoriza ninguém a criar programas.

use uuid::Uuid;

use crate::infrastructure::database::PgDatabase;

use super::super::{
    application::{error::ProgramError, ports::MentorshipAuthorization},
    domain::entities::MentorshipProgram,
};

/// Implementação provisória da porta [`MentorshipAuthorization`] sobre PostgreSQL.
///
/// Clonar compartilha o pool de [`PgDatabase`].
#[derive(Debug, Clone)]
pub struct ProvisionalMentorshipAuthorization {
    database: PgDatabase,
}

impl ProvisionalMentorshipAuthorization {
    /// Cria o adaptador sobre o acesso PostgreSQL compartilhado.
    pub fn new(database: PgDatabase) -> Self {
        Self { database }
    }

    /// Indica se `actor` criou o CA `ca_id`. CA inexistente ou sem criador é `false`.
    async fn created_academic_center(
        &self,
        actor: Uuid,
        ca_id: Uuid,
    ) -> Result<bool, ProgramError> {
        let created: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT 1 FROM academic_center WHERE id = $1 AND created_by_id = $2
             )",
        )
        .bind(ca_id)
        .bind(actor)
        .fetch_one(&self.database.pool)
        .await?;
        Ok(created)
    }
}

#[async_trait::async_trait]
impl MentorshipAuthorization for ProvisionalMentorshipAuthorization {
    async fn can_create_program(&self, actor: Uuid, ca_id: Uuid) -> Result<bool, ProgramError> {
        self.created_academic_center(actor, ca_id).await
    }

    async fn can_manage_program(
        &self,
        actor: Uuid,
        program: &MentorshipProgram,
    ) -> Result<bool, ProgramError> {
        if program.created_by_id() == actor {
            return Ok(true);
        }
        self.created_academic_center(actor, program.ca_id()).await
    }
}
