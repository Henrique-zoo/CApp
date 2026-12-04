//! Resolve o acesso editorial usando o CA e as permissões dos cargos.
//!
//! Ao criar uma notícia, o adaptador confere CA ativo da instituição confirmada.
//! Para publicação direta, também confere a capacidade correspondente. A
//! homologação, edição e arquivamento usam o controle de gestão da operação.
//! As permissões são solicitadas para o mesmo CA da notícia.

use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    infrastructure::database::PgDatabase,
    modules::{
        ca::{
            application::ports::{AcademicCenterRepository, AuthorizationServicePort},
            domain::entities::{AcademicCenter, AcademicCenterStatus, Permission},
            infrastructure::repository::has_management_permission,
        },
        news::application::ports::{NewsAuthorizationError, NewsAuthorizationPort},
    },
};

/// Liga o contexto da instituição e as permissões efetivas à porta de notícias.
pub(crate) struct AcademicCenterNewsAuthorization {
    pub db: PgDatabase,
    pub roles: Arc<dyn AuthorizationServicePort>,
}

impl AcademicCenterNewsAuthorization {
    /// Recupera o CA com tratamento uniforme de erro técnico para a autorização.
    async fn find_center(
        &self,
        actor: Uuid,
        ca: Uuid,
    ) -> Result<Option<AcademicCenter>, NewsAuthorizationError> {
        self.db
            .find_by_id(ca)
            .await
            .map_err(|error| NewsAuthorizationError::TechnicalFailure {
                user_id: actor,
                reason: error.to_string(),
            })
    }

    /// Verifica a permissão de gestão para um CA ativo.
    async fn permits(
        &self,
        actor: Uuid,
        ca: Uuid,
        permission: Permission,
    ) -> Result<bool, NewsAuthorizationError> {
        has_management_permission(&self.db.pool, ca, actor, permission)
            .await
            .map_err(|error| NewsAuthorizationError::TechnicalFailure {
                user_id: actor,
                reason: error.to_string(),
            })
    }
}

#[async_trait]
impl NewsAuthorizationPort for AcademicCenterNewsAuthorization {
    /// Permite propor notícia no CA ativo da instituição e exige publicação direta quando solicitada.
    async fn can_create_news(
        &self,
        actor: Uuid,
        institution_id: Uuid,
        ca: Uuid,
        direct: bool,
    ) -> Result<bool, NewsAuthorizationError> {
        let Some(center) = self.find_center(actor, ca).await? else {
            return Ok(false);
        };
        if center.status() != AcademicCenterStatus::Active
            || center.institution_id() != institution_id
        {
            return Ok(false);
        }

        if !direct {
            return Ok(true);
        }

        self.roles
            .has_permission(actor, ca, &Permission::PublishNewsDirect)
            .await
            .map_err(|error| NewsAuthorizationError::TechnicalFailure {
                user_id: actor,
                reason: error.to_string(),
            })
    }

    /// Exige a capacidade de homologação usada pelas operações editoriais de gestão.
    async fn can_publish_news(
        &self,
        actor: Uuid,
        ca: Uuid,
    ) -> Result<bool, NewsAuthorizationError> {
        self.permits(actor, ca, Permission::ApproveNews).await
    }

    async fn can_archive_news(
        &self,
        actor: Uuid,
        ca: Uuid,
    ) -> Result<bool, NewsAuthorizationError> {
        self.permits(actor, ca, Permission::ApproveNews).await
    }

    async fn can_submit_news(
        &self,
        actor: Uuid,
        ca: Uuid,
        author: Uuid,
    ) -> Result<bool, NewsAuthorizationError> {
        if actor == author {
            return Ok(true);
        }
        self.permits(actor, ca, Permission::PublishNewsDirect).await
    }
}
