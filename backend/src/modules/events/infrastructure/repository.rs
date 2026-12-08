//! Persiste eventos e controla a concorrência nas inscrições.
//!
//! Registrar e cancelar uma inscrição adquirem o mesmo bloqueio do evento.
//! A inscrição reavalia o estado do evento, o escopo do CA e as vagas depois
//! de adquirir esse bloqueio. Isso evita confirmar simultaneamente duas
//! pessoas para a última vaga. O adaptador de autorização consulta as
//! concessões de gestão de eventos no par de CA e conta.

use async_trait::async_trait;
use chrono::Utc;
use sqlx::{PgPool, types::Json};
use uuid::Uuid;

use crate::modules::ca::{domain::entities::Permission, infrastructure::repository};
use crate::modules::events::{
    application::{EventApplicationError, EventAuthorizationPort, EventRepository},
    domain::{Event, EventDomainError, EventPublicationStatus, EventRegistration, EventReview},
};

/// Adaptador PostgreSQL para persistência de eventos na tabela `event`.
#[derive(Debug, Clone)]
pub struct PostgresEventRepository {
    pool: PgPool,
}
impl PostgresEventRepository {
    /// Cria uma nova instância do repositório PostgreSQL para o módulo de eventos.
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}
#[async_trait]
impl EventRepository for PostgresEventRepository {
    async fn create(&self, event: &Event) -> Result<Event, EventApplicationError> {
        let row = sqlx::query_as::<_, Event>(
            "INSERT INTO event (
                id,
                ca_id,
                author_id,
                title,
                description,
                location,
                starts_at,
                ends_at,
                capacity,
                status,
                revision,
                registration_policy
             )
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
             RETURNING
                id,
                ca_id,
                author_id,
                title,
                description,
                location,
                starts_at,
                ends_at,
                capacity,
                status,
                revision,
                registration_policy",
        )
        .bind(event.id())
        .bind(event.ca_id())
        .bind(event.author_id())
        .bind(event.title())
        .bind(event.description())
        .bind(event.location())
        .bind(event.starts_at())
        .bind(event.ends_at())
        .bind(event.capacity())
        .bind(event.status())
        .bind(event.revision())
        .bind(Json(event.registration().clone()))
        .fetch_one(&self.pool)
        .await
        .map_err(|error| EventApplicationError::Repository(error.to_string()))?;

        Ok(row)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Event>, EventApplicationError> {
        sqlx::query_as::<_, Event>(
            "SELECT
                id,
                ca_id,
                author_id,
                title,
                description,
                location,
                starts_at,
                ends_at,
                capacity,
                status,
                revision,
                registration_policy
             FROM event
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| EventApplicationError::Repository(error.to_string()))
    }

    async fn list_by_academic_center(
        &self,
        academic_center_id: Uuid,
        only_published: bool,
    ) -> Result<Vec<Event>, EventApplicationError> {
        if only_published {
            sqlx::query_as::<_, Event>(
                "SELECT
                    id,
                    ca_id,
                    author_id,
                    title,
                    description,
                    location,
                    starts_at,
                    ends_at,
                    capacity,
                    status,
                    revision,
                    registration_policy
                 FROM event
                 WHERE ca_id = $1 AND status = $2
                 ORDER BY starts_at ASC",
            )
            .bind(academic_center_id)
            .bind(EventPublicationStatus::Published)
            .fetch_all(&self.pool)
            .await
            .map_err(|error| EventApplicationError::Repository(error.to_string()))
        } else {
            sqlx::query_as::<_, Event>(
                "SELECT
                    id,
                    ca_id,
                    author_id,
                    title,
                    description,
                    location,
                    starts_at,
                    ends_at,
                    capacity,
                    status,
                    revision,
                    registration_policy
                 FROM event
                 WHERE ca_id = $1
                 ORDER BY starts_at ASC",
            )
            .bind(academic_center_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|error| EventApplicationError::Repository(error.to_string()))
        }
    }

    async fn update(&self, event: &Event) -> Result<Event, EventApplicationError> {
        let row = sqlx::query_as::<_, Event>(
            "UPDATE event SET
                 title = $2,
                 description = $3,
                 location = $4,
                 starts_at = $5,
                 ends_at = $6,
                 capacity = $7,
                 status = $8,
                 revision = $9,
                 registration_policy = $10
             WHERE id = $1
             RETURNING
                id,
                ca_id,
                author_id,
                title,
                description,
                location,
                starts_at,
                ends_at,
                capacity,
                status,
                revision,
                registration_policy",
        )
        .bind(event.id())
        .bind(event.title())
        .bind(event.description())
        .bind(event.location())
        .bind(event.starts_at())
        .bind(event.ends_at())
        .bind(event.capacity())
        .bind(event.status())
        .bind(event.revision())
        .bind(Json(event.registration().clone()))
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| EventApplicationError::Repository(error.to_string()))?
        .ok_or(EventApplicationError::NotFound(event.id()))?;

        Ok(row)
    }

    async fn record_review(
        &self,
        event: &Event,
        review: &EventReview,
    ) -> Result<Event, EventApplicationError> {
        let row = sqlx::query_as::<_, Event>(
            "WITH reviewed AS (
                UPDATE event
                SET status = $3
                WHERE id = $1 AND revision = $2 AND status = 'pending_review'
                RETURNING *
             ), decision AS (
                INSERT INTO event_review
                    (id, event_id, reviewer_id, reviewed_revision, decision, reason, decided_at)
                SELECT $4, id, $5, revision, $6, $7, $8 FROM reviewed
             )
             SELECT id, ca_id, author_id, title, description, location, starts_at, ends_at,
                    capacity, status, revision, registration_policy
             FROM reviewed",
        )
        .bind(event.id())
        .bind(review.reviewed_revision())
        .bind(event.status())
        .bind(review.id())
        .bind(review.reviewer_id())
        .bind(review.decision())
        .bind(review.reason())
        .bind(review.decided_at())
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| EventApplicationError::Repository(error.to_string()))?;

        row.ok_or(EventApplicationError::ReviewConflict)
    }

    async fn find_registration(
        &self,
        event_id: Uuid,
        participant_id: Uuid,
    ) -> Result<Option<EventRegistration>, EventApplicationError> {
        let row: Option<EventRegistration> = sqlx::query_as(
            "SELECT
                id,
                event_id,
                user_id,
                status,
                registered_at,
                cancelled_at, queue_sequence, invitation_expires_at
             FROM event_registration
             WHERE event_id = $1 AND user_id = $2",
        )
        .bind(event_id)
        .bind(participant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        Ok(row)
    }

    async fn save_registration(
        &self,
        registration: &EventRegistration,
    ) -> Result<EventRegistration, EventApplicationError> {
        let row: EventRegistration = sqlx::query_as(
            "INSERT INTO event_registration (
                id,
                event_id,
                user_id,
                status,
                registered_at,
                cancelled_at
             )
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (event_id, user_id)
             DO UPDATE SET
                status = EXCLUDED.status,
                registered_at = EXCLUDED.registered_at,
                cancelled_at = EXCLUDED.cancelled_at
             RETURNING
                id,
                event_id,
                user_id,
                status,
                registered_at,
                cancelled_at, queue_sequence, invitation_expires_at",
        )
        .bind(registration.id())
        .bind(registration.event_id())
        .bind(registration.participant_id())
        .bind(registration.status())
        .bind(registration.registered_at())
        .bind(registration.cancelled_at())
        .fetch_one(&self.pool)
        .await
        .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        Ok(row)
    }

    async fn list_registrations_by_event(
        &self,
        event_id: Uuid,
    ) -> Result<Vec<EventRegistration>, EventApplicationError> {
        let rows: Vec<EventRegistration> = sqlx::query_as(
            "SELECT
                id,
                event_id,
                user_id,
                status,
                registered_at,
                cancelled_at, queue_sequence, invitation_expires_at
             FROM event_registration
             WHERE event_id = $1
             ORDER BY registered_at ASC",
        )
        .bind(event_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        Ok(rows)
    }

    /// Confirma ou reativa a inscrição quando ainda há vaga no evento.
    ///
    /// `academic_center_id`, quando fornecido, restringe o evento ao CA da rota.
    /// O bloqueio do evento serializa a avaliação de capacidade e inscrições
    /// existentes. Erros de estado, inscrição duplicada e falhas de persistência
    /// impedem a confirmação.
    async fn register_participant_atomically(
        &self,
        event_id: Uuid,
        participant_id: Uuid,
        academic_center_id: Option<Uuid>,
    ) -> Result<EventRegistration, EventApplicationError> {
        if participant_id.is_nil() {
            return Err(EventApplicationError::Domain(
                EventDomainError::InvalidParticipantId,
            ));
        }

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        let row: Option<Event> = sqlx::query_as(
            "SELECT id, ca_id, author_id, title, description, location, starts_at, ends_at,
                    capacity, status, revision, registration_policy
             FROM event
             WHERE id = $1
             FOR UPDATE",
        )
        .bind(event_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        let event = row.ok_or(EventApplicationError::NotFound(event_id))?;

        if let Some(active_ca_id) = academic_center_id
            && event.academic_center_id() != active_ca_id
        {
            return Err(EventApplicationError::NotFound(event_id));
        }

        if !event.is_published() {
            return Err(EventApplicationError::EventNotAvailableForRegistration(
                event_id,
            ));
        }

        let existing: Option<EventRegistration> = sqlx::query_as(
            "SELECT
                id,
                event_id,
                user_id,
                status,
                registered_at,
                cancelled_at, queue_sequence, invitation_expires_at
             FROM event_registration
             WHERE event_id = $1 AND user_id = $2
             FOR UPDATE",
        )
        .bind(event_id)
        .bind(participant_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        let registration = match existing {
            Some(reg) if reg.is_active() => {
                return Err(EventApplicationError::AlreadyRegistered {
                    event_id,
                    participant_id,
                });
            }
            Some(mut cancelled_reg) => {
                cancelled_reg.reactivate_registered(Utc::now())?;
                cancelled_reg
            }
            None => EventRegistration::new_confirmed(event_id, participant_id)?,
        };

        let active_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)::BIGINT
             FROM event_registration
             WHERE event_id = $1 AND status = 'registered'",
        )
        .bind(event_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        let registered_count = u32::try_from(active_count).unwrap_or(u32::MAX);
        event
            .register_participant(Utc::now(), registered_count)
            .map_err(|err| match err {
                EventDomainError::CapacityExceeded { max_capacity, .. } => {
                    EventApplicationError::EventFull {
                        event_id,
                        max_capacity,
                    }
                }
                other => EventApplicationError::Domain(other),
            })?;

        let saved: EventRegistration = sqlx::query_as(
            "INSERT INTO event_registration (
                id,
                event_id,
                user_id,
                status,
                registered_at,
                cancelled_at
             )
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (event_id, user_id)
             DO UPDATE SET
                status = EXCLUDED.status,
                registered_at = EXCLUDED.registered_at,
                cancelled_at = EXCLUDED.cancelled_at
             RETURNING
                id,
                event_id,
                user_id,
                status,
                registered_at,
                cancelled_at, queue_sequence, invitation_expires_at",
        )
        .bind(registration.id())
        .bind(registration.event_id())
        .bind(registration.participant_id())
        .bind(registration.status())
        .bind(registration.registered_at())
        .bind(registration.cancelled_at())
        .fetch_one(&mut *tx)
        .await
        .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        tx.commit()
            .await
            .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        Ok(saved)
    }

    /// Cancela a inscrição ativa e libera sua vaga no evento.
    ///
    /// Trava o evento antes de consultar o vínculo para manter inscrição e
    /// cancelamento consistentes com operações concorrentes. Um evento fora do
    /// CA informado ou um vínculo ausente recebem o erro correspondente.
    async fn cancel_registration_atomically(
        &self,
        event_id: Uuid,
        participant_id: Uuid,
        academic_center_id: Option<Uuid>,
    ) -> Result<EventRegistration, EventApplicationError> {
        if participant_id.is_nil() {
            return Err(EventApplicationError::Domain(
                EventDomainError::InvalidParticipantId,
            ));
        }

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        let row: Option<Event> = sqlx::query_as(
            "SELECT id, ca_id, author_id, title, description, location, starts_at, ends_at,
                    capacity, status, revision, registration_policy
             FROM event
             WHERE id = $1
             FOR UPDATE",
        )
        .bind(event_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        let event = row.ok_or(EventApplicationError::NotFound(event_id))?;

        if let Some(active_ca_id) = academic_center_id
            && event.academic_center_id() != active_ca_id
        {
            return Err(EventApplicationError::NotFound(event_id));
        }

        let mut registration = sqlx::query_as::<_, EventRegistration>(
            "SELECT
                id,
                event_id,
                user_id,
                status,
                registered_at,
                cancelled_at, queue_sequence, invitation_expires_at
             FROM event_registration
             WHERE event_id = $1 AND user_id = $2
             FOR UPDATE",
        )
        .bind(event_id)
        .bind(participant_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|err| EventApplicationError::Repository(err.to_string()))?
        .filter(EventRegistration::is_active)
        .ok_or(EventApplicationError::ActiveRegistrationNotFound {
            event_id,
            participant_id,
        })?;

        registration.cancel();

        let saved: EventRegistration = sqlx::query_as(
            "UPDATE event_registration
             SET status = $3,
                 cancelled_at = $4
             WHERE event_id = $1 AND user_id = $2
             RETURNING
                id,
                event_id,
                user_id,
                status,
                registered_at,
                cancelled_at, queue_sequence, invitation_expires_at",
        )
        .bind(event_id)
        .bind(participant_id)
        .bind(registration.status())
        .bind(registration.cancelled_at())
        .fetch_one(&mut *tx)
        .await
        .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        tx.commit()
            .await
            .map_err(|err| EventApplicationError::Repository(err.to_string()))?;

        Ok(saved)
    }
}
/// Adaptador PostgreSQL de controle de acesso e autorização administrativa sobre eventos do CA.
#[derive(Debug, Clone)]
pub struct PostgresEventAuthorizationService {
    pool: PgPool,
}
impl PostgresEventAuthorizationService {
    /// Constrói o serviço PostgreSQL de autorização de eventos baseado em [`PgPool`].
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl EventAuthorizationPort for PostgresEventAuthorizationService {
    async fn can_propose(
        &self,
        user_id: Uuid,
        academic_center_id: Uuid,
    ) -> Result<bool, EventApplicationError> {
        sqlx::query_scalar(
            "SELECT EXISTS (
                SELECT 1 FROM academic_center c
                JOIN institution i ON i.id = c.institution_id
                JOIN institutional_verification v ON v.institution_id = i.id
                JOIN app_user u ON u.id = v.user_id
                WHERE c.id = $1 AND c.status = 'active'
                  AND u.id = $2 AND u.status = 'active'
                  AND v.student_membership_confirmed
                  AND v.microsoft_tenant_id = i.microsoft_tenant_id
                  AND v.microsoft_student_group_id = i.microsoft_student_group_id
                  AND v.checked_at <= clock_timestamp()
                  AND v.expires_at > clock_timestamp()
            )",
        )
        .bind(academic_center_id)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| EventApplicationError::Repository(error.to_string()))
    }

    /// Confere a concessão de gestão de eventos do usuário no CA indicado pelo caso de uso.
    async fn can_manage_and_publish_directly(
        &self,
        user_id: Uuid,
        academic_center_id: Uuid,
    ) -> Result<bool, EventApplicationError> {
        self.has_permission(user_id, academic_center_id, Permission::PublishEventsDirect)
            .await
    }

    async fn can_approve(
        &self,
        user_id: Uuid,
        academic_center_id: Uuid,
    ) -> Result<bool, EventApplicationError> {
        self.has_permission(user_id, academic_center_id, Permission::ApproveEvents)
            .await
    }
}

impl PostgresEventAuthorizationService {
    async fn has_permission(
        &self,
        user_id: Uuid,
        academic_center_id: Uuid,
        permission: Permission,
    ) -> Result<bool, EventApplicationError> {
        repository::has_management_permission(&self.pool, academic_center_id, user_id, permission)
            .await
            .map_err(|error| EventApplicationError::Repository(error.to_string()))
    }
}
