//! Steps da especificação de criação e gerenciamento de eventos pela gestão (#82 / #101).
//!
//! Implementa o `Contexto` e todas as regras do MVP de
//! `features/eventos_ca/criacao_edicao_eventos.feature` sobre o banco PostgreSQL
//! isolado fornecido por [`AppWorld`], executando o serviço de aplicação real
//! ([`EventService`]), o repositório PostgreSQL ([`PostgresEventRepository`]) e o
//! serviço de autorização ([`PostgresEventAuthorizationService`]).
//!
//! Os passos das regras pós-MVP (homologação e ambiente físico do próprio CA),
//! marcados com `@pending_backend` na feature, permanecem registrados com
//! `pending_step` para validação do registro de steps.

use backend::modules::events::{
    application::{
        CreateEventCommand, EventApplicationError, EventRepository, EventService,
        ListPublishedEventsByCaQuery, PublishEventCommand, UpdateEventCommand,
    },
    domain::{
        DIRECT_EVENT_MANAGEMENT_PERMISSION, Event, EventDomainError, EventPublicationStatus,
        EventRegistrationPolicy,
    },
    infrastructure::{PostgresEventAuthorizationService, PostgresEventRepository},
};
use chrono::{DateTime, NaiveDateTime, Utc};
use cucumber::{gherkin::Step, given, then, when};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{
    consulta_inscricao_eventos::{ca_uuid_from_name, ensure_academic_center_exists},
    pending_step,
};
use crate::support::AppWorld;

/// Permissão exigida para publicar e gerenciar eventos diretamente no CA.
const MANAGE_EVENTS_PERMISSION: &str = DIRECT_EVENT_MANAGEMENT_PERMISSION;

/// Identificador de local especial reservado ao ambiente físico do próprio CA.
const PHYSICAL_CA_LOCATION: &str = "o ambiente físico do próprio CA";

/// Dados de entrada extraídos das tabelas Gherkin de criação/edição de eventos.
#[derive(Debug, Default, Clone)]
struct EventFormInput {
    title: String,
    description: String,
    starts_at: String,
    ends_at: String,
    location: String,
}

impl EventFormInput {
    /// Extrai os campos de uma tabela Gherkin de duas colunas (`campo | valor`).
    fn from_step(step: &Step) -> Self {
        let mut input = Self::default();
        let table = step
            .table
            .as_ref()
            .expect("o step deve conter uma tabela de dados do evento");

        for row in &table.rows {
            if row.len() >= 2 {
                let key = row[0].trim();
                let value = row[1].trim().to_owned();
                match key {
                    "título" => input.title = value,
                    "descrição" => input.description = value,
                    "início" => input.starts_at = value,
                    "término" => input.ends_at = value,
                    "local" => input.location = value,
                    other => panic!("campo desconhecido na tabela de evento: {other}"),
                }
            }
        }
        input
    }
}

/// Constrói o serviço real de eventos conectado ao banco isolado do cenário.
fn build_event_service(
    pool: &PgPool,
) -> EventService<PostgresEventRepository, PostgresEventAuthorizationService> {
    EventService::with_authorizer(
        PostgresEventRepository::new(pool.clone()),
        PostgresEventAuthorizationService::new(pool.clone()),
    )
}

/// Converte uma data/hora textual do Gherkin (`YYYY-MM-DD HH:MM`) para `DateTime<Utc>`.
fn parse_event_datetime(raw: &str) -> DateTime<Utc> {
    let trimmed = raw.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return dt.with_timezone(&Utc);
    }
    NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%d %H:%M")
        .unwrap_or_else(|err| panic!("data/hora inválida '{trimmed}': {err}"))
        .and_utc()
}

/// Deriva um UUID determinístico e estável a partir de um endereço de e-mail.
fn user_uuid_from_email(email: &str) -> Uuid {
    let mut acc: u128 = 0xcbf2_9ce4_8422_2325;
    for byte in email.trim().to_ascii_lowercase().as_bytes() {
        acc ^= u128::from(*byte);
        acc = acc.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let high = 0x770e_8400_e29b_41d4_u128 << 64;
    let low = (acc & 0x3fff_ffff_ffff_ffff) | 0x8000_0000_0000_0000;
    Uuid::from_u128(high | low)
}

/// Extrai a sigla entre parênteses do nome do CA, ou usa o próprio identificador.
fn extract_ca_acronym(ca_label: &str) -> String {
    if let Some((_, tail)) = ca_label.rsplit_once('(')
        && let Some((acronym, _)) = tail.split_once(')')
    {
        let trimmed = acronym.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    ca_label.trim().to_owned()
}

/// Garante as tabelas auxiliares usadas pelos cenários de gestão de eventos no banco isolado.
async fn ensure_bdd_event_tables(pool: &PgPool) {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS bdd_event_role (
            id BIGSERIAL PRIMARY KEY,
            ca_id UUID NOT NULL REFERENCES academic_center(id) ON DELETE CASCADE,
            name TEXT NOT NULL,
            UNIQUE (ca_id, name)
        )",
    )
    .execute(pool)
    .await
    .expect("deve criar tabela bdd_event_role no banco do cenário");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS bdd_event_role_permission (
            ca_role_id BIGINT NOT NULL REFERENCES bdd_event_role(id) ON DELETE CASCADE,
            permission TEXT NOT NULL,
            PRIMARY KEY (ca_role_id, permission)
        )",
    )
    .execute(pool)
    .await
    .expect("deve criar tabela bdd_event_role_permission no banco do cenário");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS bdd_event_management_member (
            ca_id UUID NOT NULL REFERENCES academic_center(id) ON DELETE CASCADE,
            user_id UUID NOT NULL REFERENCES app_user(id) ON DELETE CASCADE,
            ca_role_id BIGINT NOT NULL REFERENCES bdd_event_role(id) ON DELETE RESTRICT,
            PRIMARY KEY (ca_id, user_id)
        )",
    )
    .execute(pool)
    .await
    .expect("deve criar tabela bdd_event_management_member no banco do cenário");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS bdd_event_operation_outcome (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            status TEXT NOT NULL,
            reason TEXT
        )",
    )
    .execute(pool)
    .await
    .expect("deve criar tabela bdd_event_operation_outcome no banco do cenário");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS bdd_last_affected_event (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            event_id UUID NOT NULL
        )",
    )
    .execute(pool)
    .await
    .expect("deve criar tabela bdd_last_affected_event no banco do cenário");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS bdd_event_snapshot (
            event_id UUID PRIMARY KEY,
            ca_id UUID NOT NULL,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            starts_at TIMESTAMPTZ NOT NULL,
            ends_at TIMESTAMPTZ NOT NULL,
            location TEXT NOT NULL,
            status event_status NOT NULL
        )",
    )
    .execute(pool)
    .await
    .expect("deve criar tabela bdd_event_snapshot no banco do cenário");
}

/// Garante que o usuário com o e-mail informado exista em `app_user` satisfazendo `app_user_check`.
async fn ensure_user_by_email(pool: &PgPool, email: &str) -> Uuid {
    let normalized = email.trim().to_ascii_lowercase();
    if let Some(existing) =
        sqlx::query_scalar::<_, Uuid>("SELECT id FROM app_user WHERE lower(email) = $1 LIMIT 1")
            .bind(&normalized)
            .fetch_optional(pool)
            .await
            .expect("deve consultar usuário por e-mail em app_user")
    {
        return existing;
    }

    let user_id = user_uuid_from_email(&normalized);
    let nickname = normalized
        .split('@')
        .next()
        .filter(|part| !part.is_empty())
        .unwrap_or("estudante");
    sqlx::query(
        "INSERT INTO app_user (
            id,
            firebase_uid,
            name,
            nickname,
            email,
            current_semester,
            institution_entry_semester,
            status,
            profile_completed_at
         )
         VALUES ($1, $2, $3, $4, $5, 4, '2024.1', 'active', CURRENT_TIMESTAMP)
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(user_id)
    .bind(format!("bdd-{user_id}"))
    .bind(format!("Estudante {nickname}"))
    .bind(nickname)
    .bind(&normalized)
    .execute(pool)
    .await
    .expect("deve garantir existência do usuário em app_user");

    user_id
}

/// Obtém o identificador interno de um CA pelo nome completo ou pela sigla.
async fn find_ca_id(pool: &PgPool, ca_identifier: &str) -> Uuid {
    let acronym = extract_ca_acronym(ca_identifier);
    sqlx::query_scalar::<_, Uuid>(
        "SELECT id
         FROM academic_center
         WHERE acronym = $1 OR name = $2
         ORDER BY created_at ASC
         LIMIT 1",
    )
    .bind(&acronym)
    .bind(ca_identifier.trim())
    .fetch_one(pool)
    .await
    .unwrap_or_else(|err| {
        panic!("o Centro Acadêmico '{ca_identifier}' deve estar cadastrado: {err}")
    })
}

/// Garante que o cargo exista no CA e retorna seu identificador.
async fn ensure_role_in_ca(pool: &PgPool, ca_id: Uuid, role_name: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(
        "INSERT INTO bdd_event_role (ca_id, name)
         VALUES ($1, $2)
         ON CONFLICT (ca_id, name) DO UPDATE SET name = EXCLUDED.name
         RETURNING id",
    )
    .bind(ca_id)
    .bind(role_name.trim())
    .fetch_one(pool)
    .await
    .expect("deve registrar ou localizar o cargo no CA")
}

/// Sincroniza a tabela real `ca_event_permissions` a partir dos cargos e permissões configurados no cenário.
async fn sync_ca_event_permissions(pool: &PgPool) {
    sqlx::query("DELETE FROM ca_event_permissions WHERE permission = $1")
        .bind(MANAGE_EVENTS_PERMISSION)
        .execute(pool)
        .await
        .expect("deve limpar permissões diretas de eventos antes da sincronização");

    sqlx::query(
        "INSERT INTO ca_event_permissions (academic_center_id, user_id, permission)
         SELECT DISTINCT m.ca_id, m.user_id, $1
         FROM bdd_event_management_member m
         JOIN bdd_event_role_permission p ON p.ca_role_id = m.ca_role_id
         WHERE p.permission = $1
         ON CONFLICT (academic_center_id, user_id, permission) DO NOTHING",
    )
    .bind(MANAGE_EVENTS_PERMISSION)
    .execute(pool)
    .await
    .expect("deve sincronizar permissões diretas de eventos em ca_event_permissions");
}

/// Registra o resultado da última operação sobre eventos no cenário.
async fn record_event_operation_outcome(pool: &PgPool, status: &str, reason: Option<&str>) {
    sqlx::query(
        "INSERT INTO bdd_event_operation_outcome (id, status, reason)
         VALUES (1, $1, $2)
         ON CONFLICT (id) DO UPDATE SET status = EXCLUDED.status, reason = EXCLUDED.reason",
    )
    .bind(status)
    .bind(reason)
    .execute(pool)
    .await
    .expect("deve registrar resultado da operação de evento");
}

/// Consulta o resultado da última operação sobre eventos no cenário.
async fn fetch_last_event_operation_outcome(pool: &PgPool) -> (String, Option<String>) {
    sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT status, reason FROM bdd_event_operation_outcome WHERE id = 1",
    )
    .fetch_one(pool)
    .await
    .expect("uma operação de evento deve ter sido executada antes da verificação")
}

/// Registra o identificador do último evento manipulado no cenário.
async fn record_last_affected_event(pool: &PgPool, event_id: Uuid) {
    sqlx::query(
        "INSERT INTO bdd_last_affected_event (id, event_id)
         VALUES (1, $1)
         ON CONFLICT (id) DO UPDATE SET event_id = EXCLUDED.event_id",
    )
    .bind(event_id)
    .execute(pool)
    .await
    .expect("deve registrar o último evento manipulado");
}

/// Obtém o identificador do último evento manipulado no cenário.
async fn fetch_last_affected_event_id(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("SELECT event_id FROM bdd_last_affected_event WHERE id = 1")
        .fetch_one(pool)
        .await
        .expect("um evento deve ter sido manipulado antes da verificação")
}

/// Localiza o identificador de um evento no CA a partir do título.
async fn find_event_id_by_title(pool: &PgPool, ca_id: Uuid, title: &str) -> Uuid {
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM event WHERE ca_id = $1 AND title = $2 LIMIT 1")
        .bind(ca_id)
        .bind(title.trim())
        .fetch_one(pool)
        .await
        .unwrap_or_else(|err| panic!("evento '{title}' não encontrado no CA {ca_id}: {err}"))
}

/// Mapeia erros da camada de aplicação/domínio para motivos verificáveis nos steps.
fn map_application_error_reason(error: &EventApplicationError) -> &'static str {
    match error {
        EventApplicationError::PermissionDenied => "permission_denied",
        EventApplicationError::Domain(EventDomainError::EmptyTitle) => "missing:título",
        EventApplicationError::Domain(EventDomainError::EmptyDescription) => "missing:descrição",
        EventApplicationError::Domain(EventDomainError::EmptyLocation) => "missing:local",
        EventApplicationError::Domain(EventDomainError::InvalidEventPeriod { .. }) => {
            "invalid_period"
        }
        other => panic!("erro inesperado na operação de evento: {other}"),
    }
}

/// Captura um retrato do evento no CA antes de uma tentativa de edição.
async fn snapshot_event_before_edit(pool: &PgPool, ca_id: Uuid, event_title: &str) {
    sqlx::query(
        "INSERT INTO bdd_event_snapshot (
            event_id, ca_id, title, description, starts_at, ends_at, location, status
         )
         SELECT id, ca_id, title, description, starts_at, ends_at, location, status
         FROM event
         WHERE ca_id = $1 AND title = $2
         ON CONFLICT (event_id) DO UPDATE SET
            ca_id = EXCLUDED.ca_id,
            title = EXCLUDED.title,
            description = EXCLUDED.description,
            starts_at = EXCLUDED.starts_at,
            ends_at = EXCLUDED.ends_at,
            location = EXCLUDED.location,
            status = EXCLUDED.status",
    )
    .bind(ca_id)
    .bind(event_title.trim())
    .execute(pool)
    .await
    .expect("deve capturar retrato do evento antes da edição");
}

/// Valida e executa a criação de um evento (como publicado ou rascunho) no CA via [`EventService`].
async fn attempt_event_creation(
    pool: &PgPool,
    actor_email: &str,
    ca_identifier: &str,
    input: &EventFormInput,
    publish_directly: bool,
) -> Result<Uuid, &'static str> {
    let ca_id = find_ca_id(pool, ca_identifier).await;
    let actor_id = ensure_user_by_email(pool, actor_email).await;

    if input.starts_at.trim().is_empty() {
        record_event_operation_outcome(pool, "rejected", Some("missing:início")).await;
        return Err("missing:início");
    }
    if input.ends_at.trim().is_empty() {
        record_event_operation_outcome(pool, "rejected", Some("missing:término")).await;
        return Err("missing:término");
    }

    let starts_at = parse_event_datetime(&input.starts_at);
    let ends_at = parse_event_datetime(&input.ends_at);
    let service = build_event_service(pool);

    match service
        .create_event(CreateEventCommand {
            academic_center_id: ca_id,
            author_id: actor_id,
            title: input.title.clone(),
            description: input.description.clone(),
            location: input.location.clone(),
            starts_at,
            ends_at,
            publish_directly,
            capacity: None,
            registration: EventRegistrationPolicy::default(),
        })
        .await
    {
        Ok(event) => {
            record_last_affected_event(pool, event.id()).await;
            record_event_operation_outcome(pool, "accepted", None).await;
            Ok(event.id())
        }
        Err(error) => {
            let reason = map_application_error_reason(&error);
            record_event_operation_outcome(pool, "rejected", Some(reason)).await;
            Err(reason)
        }
    }
}

/// Valida e executa a publicação direta de um evento salvo em rascunho no CA via [`EventService`].
async fn attempt_direct_publication(
    pool: &PgPool,
    actor_email: &str,
    event_title: &str,
    ca_identifier: &str,
) -> Result<Uuid, &'static str> {
    let ca_id = find_ca_id(pool, ca_identifier).await;
    let actor_id = ensure_user_by_email(pool, actor_email).await;
    let event_id = find_event_id_by_title(pool, ca_id, event_title).await;
    let service = build_event_service(pool);

    match service
        .publish_event_directly(PublishEventCommand {
            event_id,
            academic_center_id: Some(ca_id),
            actor_id: Some(actor_id),
        })
        .await
    {
        Ok(event) => {
            record_last_affected_event(pool, event.id()).await;
            record_event_operation_outcome(pool, "accepted", None).await;
            Ok(event.id())
        }
        Err(error) => {
            let reason = map_application_error_reason(&error);
            record_event_operation_outcome(pool, "rejected", Some(reason)).await;
            Err(reason)
        }
    }
}

/// Valida e executa a edição de um evento existente no CA via [`EventService`].
async fn attempt_event_edit(
    pool: &PgPool,
    actor_email: &str,
    ca_identifier: &str,
    original_title: &str,
    input: &EventFormInput,
) -> Result<Uuid, &'static str> {
    let ca_id = find_ca_id(pool, ca_identifier).await;
    let actor_id = ensure_user_by_email(pool, actor_email).await;
    let event_id = find_event_id_by_title(pool, ca_id, original_title).await;
    snapshot_event_before_edit(pool, ca_id, original_title).await;

    if input.starts_at.trim().is_empty() {
        record_event_operation_outcome(pool, "rejected", Some("missing:início")).await;
        return Err("missing:início");
    }
    if input.ends_at.trim().is_empty() {
        record_event_operation_outcome(pool, "rejected", Some("missing:término")).await;
        return Err("missing:término");
    }

    let starts_at = parse_event_datetime(&input.starts_at);
    let ends_at = parse_event_datetime(&input.ends_at);
    let service = build_event_service(pool);

    match service
        .update_event(UpdateEventCommand {
            event_id,
            academic_center_id: Some(ca_id),
            actor_id: Some(actor_id),
            title: input.title.clone(),
            description: input.description.clone(),
            location: input.location.clone(),
            starts_at,
            ends_at,
            capacity: None,
            registration: None,
        })
        .await
    {
        Ok(event) => {
            record_last_affected_event(pool, event.id()).await;
            record_event_operation_outcome(pool, "accepted", None).await;
            Ok(event.id())
        }
        Err(error) => {
            let reason = map_application_error_reason(&error);
            record_event_operation_outcome(pool, "rejected", Some(reason)).await;
            Err(reason)
        }
    }
}

// ============================================================================
// Contexto compartilhado (delegado por `shared_steps.rs` para evitar duplicação)
// ============================================================================

/// Cadastra o Centro Acadêmico informado no banco isolado do cenário.
pub(super) async fn academic_center_is_registered(world: &mut AppWorld, ca_name: String) {
    let pool = world.database_pool();
    ensure_bdd_event_tables(pool).await;

    let acronym = extract_ca_acronym(&ca_name);
    let ca_id = ca_uuid_from_name(&acronym);
    ensure_academic_center_exists(pool, ca_id, &ca_name).await;

    sqlx::query("UPDATE academic_center SET name = $2, acronym = $3 WHERE id = $1")
        .bind(ca_id)
        .bind(ca_name.trim())
        .bind(&acronym)
        .execute(pool)
        .await
        .expect("deve atualizar nome e sigla do Centro Acadêmico no banco do cenário");
}

/// Registra os três cargos iniciais no Centro Acadêmico informado.
pub(super) async fn academic_center_has_roles(
    world: &mut AppWorld,
    ca: String,
    first_role: String,
    second_role: String,
    third_role: String,
) {
    let pool = world.database_pool();
    ensure_bdd_event_tables(pool).await;
    let ca_id = find_ca_id(pool, &ca).await;

    for role in [&first_role, &second_role, &third_role] {
        ensure_role_in_ca(pool, ca_id, role).await;
    }
}

/// Associa a permissão informada ao cargo nos Centros Acadêmicos cadastrados.
pub(super) async fn role_has_permission(world: &mut AppWorld, role: String, permission: String) {
    let pool = world.database_pool();
    ensure_bdd_event_tables(pool).await;

    sqlx::query(
        "INSERT INTO bdd_event_role_permission (ca_role_id, permission)
         SELECT id, $2 FROM bdd_event_role WHERE name = $1
         ON CONFLICT (ca_role_id, permission) DO NOTHING",
    )
    .bind(role.trim())
    .bind(permission.trim())
    .execute(pool)
    .await
    .expect("deve associar a permissão ao cargo");

    sync_ca_event_permissions(pool).await;
}

/// Remove a permissão informada do cargo nos Centros Acadêmicos cadastrados.
pub(super) async fn role_does_not_have_permission(
    world: &mut AppWorld,
    role: String,
    permission: String,
) {
    let pool = world.database_pool();
    ensure_bdd_event_tables(pool).await;

    sqlx::query(
        "DELETE FROM bdd_event_role_permission
         WHERE permission = $2
           AND ca_role_id IN (SELECT id FROM bdd_event_role WHERE name = $1)",
    )
    .bind(role.trim())
    .bind(permission.trim())
    .execute(pool)
    .await
    .expect("deve remover a permissão do cargo");

    sync_ca_event_permissions(pool).await;
}

/// Vincula o estudante ao cargo indicado no Centro Acadêmico.
pub(super) async fn student_holds_role_in_ca(
    world: &mut AppWorld,
    student_email: String,
    role: String,
    ca: String,
) {
    let pool = world.database_pool();
    ensure_bdd_event_tables(pool).await;

    let ca_id = find_ca_id(pool, &ca).await;
    let role_id = ensure_role_in_ca(pool, ca_id, &role).await;
    let user_id = ensure_user_by_email(pool, &student_email).await;

    sqlx::query(
        "INSERT INTO bdd_event_management_member (ca_id, user_id, ca_role_id)
         VALUES ($1, $2, $3)
         ON CONFLICT (ca_id, user_id) DO UPDATE SET ca_role_id = EXCLUDED.ca_role_id",
    )
    .bind(ca_id)
    .bind(user_id)
    .bind(role_id)
    .execute(pool)
    .await
    .expect("deve vincular o estudante ao cargo no CA");

    sync_ca_event_permissions(pool).await;
}

/// Garante que o estudante não possua cargo de gestão no CA indicado.
pub(super) async fn student_has_no_management_role_in_ca(
    world: &mut AppWorld,
    student_email: String,
    ca: String,
) {
    student_has_profile_and_not_in_management(world, student_email, ca).await;
}

/// Verifica que a operação foi recusada devido à ausência da permissão exigida no CA.
pub(super) async fn operation_is_rejected_for_lack_of_permission(world: &mut AppWorld) {
    let (status, reason) = fetch_last_event_operation_outcome(world.database_pool()).await;
    assert_eq!(status, "rejected");
    assert_eq!(reason.as_deref(), Some("permission_denied"));
}

// ============================================================================
// Contexto específico de criação/edição de eventos
// ============================================================================

/// Garante que o estudante possua perfil no CApp e não integre a gestão do CA informado.
#[given(expr = "o estudante {string} possui perfil no CApp e não integra a gestão de {string}")]
async fn student_has_profile_and_not_in_management(
    world: &mut AppWorld,
    student_email: String,
    ca: String,
) {
    let pool = world.database_pool();
    ensure_bdd_event_tables(pool).await;

    let ca_id = find_ca_id(pool, &ca).await;
    let user_id = ensure_user_by_email(pool, &student_email).await;

    sqlx::query("DELETE FROM bdd_event_management_member WHERE ca_id = $1 AND user_id = $2")
        .bind(ca_id)
        .bind(user_id)
        .execute(pool)
        .await
        .expect("deve garantir que o estudante não integre a gestão do CA");

    sync_ca_event_permissions(pool).await;
}

/// Prepara um evento em rascunho no CA criado pelo autor informado.
#[given(expr = "que existe em {string} o evento em rascunho {string} criado por {string}")]
async fn draft_event_exists_in_ca(
    world: &mut AppWorld,
    ca: String,
    event_title: String,
    author_email: String,
) {
    let pool = world.database_pool();
    ensure_bdd_event_tables(pool).await;
    let ca_id = find_ca_id(pool, &ca).await;
    let author_id = ensure_user_by_email(pool, &author_email).await;
    let repo = PostgresEventRepository::new(pool.clone());

    let event = Event::create_draft(
        ca_id,
        author_id,
        event_title,
        "Descrição em rascunho",
        "Laboratório de Redes - Bloco B",
        parse_event_datetime("2026-11-18 10:00"),
        parse_event_datetime("2026-11-18 12:00"),
        None,
        EventRegistrationPolicy::default(),
    )
    .expect("deve construir evento em rascunho válido");

    let saved = repo
        .create(&event)
        .await
        .expect("deve preparar evento em rascunho no CA");
    record_last_affected_event(pool, saved.id()).await;
}

/// Garante que o local do último evento preparado não seja o ambiente físico do próprio CA.
#[given("o local desse evento não é o ambiente físico do próprio CA")]
async fn event_location_is_not_physical_ca_space(world: &mut AppWorld) {
    let pool = world.database_pool();
    let event_id = fetch_last_affected_event_id(pool).await;

    let location: String = sqlx::query_scalar("SELECT location FROM event WHERE id = $1")
        .bind(event_id)
        .fetch_one(pool)
        .await
        .expect("deve consultar local do evento preparado");

    assert_ne!(
        location.trim().to_ascii_lowercase(),
        PHYSICAL_CA_LOCATION,
        "o evento do cenário não deveria usar o ambiente físico do próprio CA",
    );
}

/// Prepara um evento publicado no CA com os dados fornecidos na tabela Gherkin.
#[given(expr = "que existe em {string} o evento publicado {string} com os seguintes dados:")]
async fn published_event_exists_with_data(
    world: &mut AppWorld,
    ca: String,
    event_title: String,
    step: &Step,
) {
    let pool = world.database_pool();
    ensure_bdd_event_tables(pool).await;
    let ca_id = find_ca_id(pool, &ca).await;
    let author_id = ensure_user_by_email(pool, "231012345@aluno.unb.br").await;
    let input = EventFormInput::from_step(step);
    let repo = PostgresEventRepository::new(pool.clone());

    let event = Event::create_published(
        ca_id,
        author_id,
        event_title,
        input.description,
        input.location,
        parse_event_datetime(&input.starts_at),
        parse_event_datetime(&input.ends_at),
        None,
        EventRegistrationPolicy::default(),
    )
    .expect("deve construir evento publicado válido");

    let saved = repo
        .create(&event)
        .await
        .expect("deve preparar evento publicado com dados iniciais no CA");
    record_last_affected_event(pool, saved.id()).await;
}

/// Prepara um evento em rascunho no CA com os dados fornecidos na tabela Gherkin.
#[given(expr = "que existe em {string} o evento em rascunho {string} com os seguintes dados:")]
async fn draft_event_exists_with_data(
    world: &mut AppWorld,
    ca: String,
    event_title: String,
    step: &Step,
) {
    let pool = world.database_pool();
    ensure_bdd_event_tables(pool).await;
    let ca_id = find_ca_id(pool, &ca).await;
    let author_id = ensure_user_by_email(pool, "231012345@aluno.unb.br").await;
    let input = EventFormInput::from_step(step);
    let repo = PostgresEventRepository::new(pool.clone());

    let event = Event::create_draft(
        ca_id,
        author_id,
        event_title,
        input.description,
        input.location,
        parse_event_datetime(&input.starts_at),
        parse_event_datetime(&input.ends_at),
        None,
        EventRegistrationPolicy::default(),
    )
    .expect("deve construir evento em rascunho válido");

    let saved = repo
        .create(&event)
        .await
        .expect("deve preparar evento em rascunho com dados iniciais no CA");
    record_last_affected_event(pool, saved.id()).await;
}

/// Prepara um evento publicado preexistente no CA informado.
#[given(expr = "existe em {string} o evento publicado {string}")]
async fn published_event_exists_in_ca(world: &mut AppWorld, ca: String, event_title: String) {
    let pool = world.database_pool();
    ensure_bdd_event_tables(pool).await;
    let ca_id = find_ca_id(pool, &ca).await;
    let author_id = ensure_user_by_email(pool, "gestao@cacc.unb.br").await;
    let repo = PostgresEventRepository::new(pool.clone());

    let event = Event::create_published(
        ca_id,
        author_id,
        event_title,
        "Competição oficial de programação da UnB",
        "Laboratório de Informática - CIC",
        parse_event_datetime("2026-12-01 09:00"),
        parse_event_datetime("2026-12-01 18:00"),
        None,
        EventRegistrationPolicy::default(),
    )
    .expect("deve construir evento publicado no outro CA");

    let saved = repo
        .create(&event)
        .await
        .expect("deve preparar evento publicado no outro CA");
    record_last_affected_event(pool, saved.id()).await;
}

// ============================================================================
// Ações (Criação, publicação direta e edição de eventos)
// ============================================================================

/// Executa a criação e publicação direta de um evento por um gestor autorizado.
#[when(
    expr = "o gestor {string} cria e publica diretamente em {string} um evento com os seguintes dados:"
)]
async fn manager_creates_and_publishes_event_directly(
    world: &mut AppWorld,
    manager_email: String,
    ca: String,
    step: &Step,
) {
    let pool = world.database_pool();
    let input = EventFormInput::from_step(step);
    attempt_event_creation(pool, &manager_email, &ca, &input, true)
        .await
        .expect("o gestor autorizado deve criar e publicar diretamente o evento com sucesso");
}

/// Executa a criação de um evento como rascunho por um gestor autorizado.
#[when(expr = "o gestor {string} cria como rascunho em {string} um evento com os seguintes dados:")]
async fn manager_creates_draft_event(
    world: &mut AppWorld,
    manager_email: String,
    ca: String,
    step: &Step,
) {
    let pool = world.database_pool();
    let input = EventFormInput::from_step(step);
    attempt_event_creation(pool, &manager_email, &ca, &input, false)
        .await
        .expect("o gestor autorizado deve salvar o evento como rascunho com sucesso");
}

/// Executa a publicação direta de um evento salvo em rascunho por um gestor autorizado.
#[when(expr = "o gestor {string} publica diretamente o evento {string} em {string}")]
async fn manager_publishes_draft_event_directly(
    world: &mut AppWorld,
    manager_email: String,
    event_title: String,
    ca: String,
) {
    let pool = world.database_pool();
    attempt_direct_publication(pool, &manager_email, &event_title, &ca)
        .await
        .expect("o gestor autorizado deve publicar diretamente o rascunho com sucesso");
}

/// Executa uma tentativa de criar um evento sujeita às validações de campos obrigatórios e período.
#[when(expr = "o gestor {string} tenta criar em {string} um evento com os seguintes dados:")]
async fn manager_attempts_to_create_event(
    world: &mut AppWorld,
    manager_email: String,
    ca: String,
    step: &Step,
) {
    let pool = world.database_pool();
    let input = EventFormInput::from_step(step);
    let _ = attempt_event_creation(pool, &manager_email, &ca, &input, true).await;
}

/// Executa uma tentativa de criar um evento válido omitindo o horário de término.
#[when(
    expr = "o gestor {string} tenta criar em {string} um evento com título, descrição, início e local válidos sem informar o término"
)]
async fn manager_attempts_to_create_event_without_end(
    world: &mut AppWorld,
    manager_email: String,
    ca: String,
) {
    let pool = world.database_pool();
    let input = EventFormInput {
        title: "Seminário de Redes".to_string(),
        description: "Apresentação técnica aberta ao curso".to_string(),
        starts_at: "2026-11-10 14:00".to_string(),
        ends_at: String::new(),
        location: "Auditório FT".to_string(),
    };
    let _ = attempt_event_creation(pool, &manager_email, &ca, &input, true).await;
}

/// Executa uma tentativa de criar um evento com início e término exatamente iguais.
#[when(
    expr = "o gestor {string} tenta criar em {string} um evento com início e término em {string}"
)]
async fn manager_attempts_to_create_event_with_equal_start_and_end(
    world: &mut AppWorld,
    manager_email: String,
    ca: String,
    timestamp: String,
) {
    let pool = world.database_pool();
    let input = EventFormInput {
        title: "Encontro de Redes".to_string(),
        description: "Evento com período degenerado".to_string(),
        starts_at: timestamp.clone(),
        ends_at: timestamp,
        location: "Auditório FT".to_string(),
    };
    let _ = attempt_event_creation(pool, &manager_email, &ca, &input, true).await;
}

/// Executa uma tentativa de criar e publicar diretamente um evento por um usuário sem permissão.
#[when(
    expr = "o estudante {string} tenta criar e publicar diretamente em {string} um evento com os seguintes dados:"
)]
#[when(
    expr = "{string} tenta criar e publicar diretamente em {string} um evento com os seguintes dados:"
)]
async fn actor_attempts_to_create_and_publish_event_directly(
    world: &mut AppWorld,
    actor_email: String,
    ca: String,
    step: &Step,
) {
    let pool = world.database_pool();
    let input = EventFormInput::from_step(step);
    let _ = attempt_event_creation(pool, &actor_email, &ca, &input, true).await;
}

/// Executa uma tentativa de publicar diretamente um rascunho por um usuário sem permissão.
#[when(expr = "{string} tenta publicar diretamente o evento {string} em {string}")]
async fn actor_attempts_to_publish_draft_directly(
    world: &mut AppWorld,
    actor_email: String,
    event_title: String,
    ca: String,
) {
    let pool = world.database_pool();
    let _ = attempt_direct_publication(pool, &actor_email, &event_title, &ca).await;
}

/// Executa a edição de informações de um evento existente por um gestor autorizado.
#[when(expr = "o gestor {string} edita o evento {string} em {string} para:")]
async fn manager_edits_event(
    world: &mut AppWorld,
    manager_email: String,
    event_title: String,
    ca: String,
    step: &Step,
) {
    let pool = world.database_pool();
    let input = EventFormInput::from_step(step);
    attempt_event_edit(pool, &manager_email, &ca, &event_title, &input)
        .await
        .expect("o gestor autorizado deve editar o evento com sucesso");
}

/// Executa uma tentativa de editar um evento sujeita às validações de permissão, campos e período.
#[when(expr = "o gestor {string} tenta editar o evento {string} em {string} para:")]
#[when(expr = "{string} tenta editar o evento {string} em {string} para:")]
async fn actor_attempts_to_edit_event_with_table(
    world: &mut AppWorld,
    actor_email: String,
    event_title: String,
    ca: String,
    step: &Step,
) {
    let pool = world.database_pool();
    let input = EventFormInput::from_step(step);
    let _ = attempt_event_edit(pool, &actor_email, &ca, &event_title, &input).await;
}

/// Executa uma tentativa de editar um evento pertencente a outro CA sem permissão naquela gestão.
#[when(expr = "o gestor {string} tenta editar o evento {string} em {string}")]
async fn manager_attempts_to_edit_event_in_other_ca(
    world: &mut AppWorld,
    manager_email: String,
    event_title: String,
    ca: String,
) {
    let pool = world.database_pool();
    let attempted_input = EventFormInput {
        title: format!("{event_title} (Alterado Indevidamente)"),
        description: "Tentativa de edição sem vínculo no outro CA".to_string(),
        starts_at: "2026-12-01 10:00".to_string(),
        ends_at: "2026-12-01 19:00".to_string(),
        location: "Outro Local".to_string(),
    };
    let _ = attempt_event_edit(pool, &manager_email, &ca, &event_title, &attempted_input).await;
}

// ============================================================================
// Verificações (Situação de publicação, agenda do CA, autoria e recusas)
// ============================================================================

/// Verifica que o evento indicado está com situação publicada no CA.
#[then(expr = "o evento {string} passa a estar publicado em {string}")]
async fn event_becomes_published_in_ca(world: &mut AppWorld, event_title: String, ca: String) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;

    let status: Option<EventPublicationStatus> =
        sqlx::query_scalar("SELECT status FROM event WHERE ca_id = $1 AND title = $2")
            .bind(ca_id)
            .bind(event_title.trim())
            .fetch_optional(pool)
            .await
            .expect("deve consultar situação do evento no CA");

    assert_eq!(
        status,
        Some(EventPublicationStatus::Published),
        "o evento '{event_title}' deveria estar publicado em {ca}",
    );
}

/// Verifica que o último evento manipulado registra o gestor esperado como autor responsável no CA.
#[then(expr = "o evento registra {string} como autor responsável em {string}")]
async fn event_records_responsible_author_in_ca(
    world: &mut AppWorld,
    author_email: String,
    ca: String,
) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;
    let event_id = fetch_last_affected_event_id(pool).await;

    let recorded_author: Option<String> = sqlx::query_scalar(
        "SELECT lower(u.email)
         FROM event e
         JOIN app_user u ON u.id = e.author_id
         WHERE e.id = $1 AND e.ca_id = $2",
    )
    .bind(event_id)
    .bind(ca_id)
    .fetch_optional(pool)
    .await
    .expect("deve consultar o autor responsável do evento no CA");

    assert_eq!(
        recorded_author.as_deref(),
        Some(author_email.trim().to_ascii_lowercase().as_str()),
        "o evento deveria registrar {author_email} como autor responsável em {ca}",
    );
}

/// Verifica que o evento está publicado na agenda do CA e não requer homologação.
#[then(
    expr = "o evento fica visível na agenda de eventos publicados de {string} sem exigir homologação"
)]
async fn event_is_visible_in_published_schedule_without_approval(world: &mut AppWorld, ca: String) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;
    let event_id = fetch_last_affected_event_id(pool).await;
    let service = build_event_service(pool);

    let published = service
        .list_published_events_by_ca(ListPublishedEventsByCaQuery {
            academic_center_id: ca_id,
        })
        .await
        .expect("deve listar agenda de eventos publicados do CA");

    assert!(
        published
            .iter()
            .any(|event| event.id() == event_id
                && event.status() == EventPublicationStatus::Published),
        "o evento deveria estar visível na agenda publicada de {ca} sem exigir homologação",
    );
}

/// Verifica que o evento está registrado com situação de rascunho no CA.
#[then(expr = "o evento {string} fica registrado como rascunho em {string}")]
#[then(expr = "o evento {string} mantém a situação de rascunho em {string}")]
#[then(expr = "o evento {string} permanece como rascunho em {string}")]
async fn event_is_registered_as_draft_in_ca(world: &mut AppWorld, event_title: String, ca: String) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;

    let status: Option<EventPublicationStatus> =
        sqlx::query_scalar("SELECT status FROM event WHERE ca_id = $1 AND title = $2")
            .bind(ca_id)
            .bind(event_title.trim())
            .fetch_optional(pool)
            .await
            .expect("deve consultar situação de rascunho do evento no CA");

    assert_eq!(
        status,
        Some(EventPublicationStatus::Draft),
        "o evento '{event_title}' deveria estar registrado como rascunho em {ca}",
    );
}

/// Verifica que o último evento manipulado não figura na agenda de eventos publicados do CA.
#[then(expr = "o evento não aparece na agenda de eventos publicados de {string}")]
#[then(expr = "permanece fora da agenda de eventos publicados de {string}")]
#[then(expr = "não aparece na agenda de eventos publicados de {string}")]
async fn event_does_not_appear_in_published_schedule(world: &mut AppWorld, ca: String) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;
    let event_id = fetch_last_affected_event_id(pool).await;
    let service = build_event_service(pool);

    let published = service
        .list_published_events_by_ca(ListPublishedEventsByCaQuery {
            academic_center_id: ca_id,
        })
        .await
        .expect("deve consultar agenda de eventos publicados do CA");

    assert!(
        published.iter().all(|event| event.id() != event_id),
        "o evento não deveria aparecer na agenda publicada de {ca}",
    );
}

/// Verifica que o último evento manipulado passou a figurar na agenda de eventos publicados do CA.
#[then(expr = "o evento passa a figurar na agenda de eventos publicados de {string}")]
async fn event_appears_in_published_schedule(world: &mut AppWorld, ca: String) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;
    let event_id = fetch_last_affected_event_id(pool).await;
    let service = build_event_service(pool);

    let published = service
        .list_published_events_by_ca(ListPublishedEventsByCaQuery {
            academic_center_id: ca_id,
        })
        .await
        .expect("deve consultar agenda de eventos publicados do CA");

    assert!(
        published.iter().any(|event| event.id() == event_id),
        "o evento deveria figurar na agenda de eventos publicados de {ca}",
    );
}

/// Verifica que o evento indicado pelo título está visível na agenda publicada do CA.
#[then(expr = "o evento {string} fica visível na agenda de eventos publicados de {string}")]
async fn named_event_is_visible_in_ca_schedule(
    world: &mut AppWorld,
    event_title: String,
    ca: String,
) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;
    let service = build_event_service(pool);

    let published = service
        .list_published_events_by_ca(ListPublishedEventsByCaQuery {
            academic_center_id: ca_id,
        })
        .await
        .expect("deve consultar agenda de eventos publicados do CA");

    assert!(
        published
            .iter()
            .any(|event| event.title() == event_title.trim()),
        "o evento '{event_title}' deveria estar visível na agenda publicada de {ca}",
    );
}

/// Verifica que a agenda publicada do CA não contém o evento indicado.
#[then(expr = "a agenda de eventos publicados de {string} permanece sem o evento {string}")]
async fn ca_published_schedule_does_not_contain_event(
    world: &mut AppWorld,
    ca: String,
    event_title: String,
) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;
    let service = build_event_service(pool);

    let published = service
        .list_published_events_by_ca(ListPublishedEventsByCaQuery {
            academic_center_id: ca_id,
        })
        .await
        .expect("deve consultar agenda de eventos publicados do outro CA");

    assert!(
        published
            .iter()
            .all(|event| event.title() != event_title.trim()),
        "a agenda publicada de {ca} não deveria conter o evento '{event_title}'",
    );
}

/// Verifica que a operação foi recusada devido à ausência de um campo obrigatório específico.
#[then(expr = "a operação é recusada informando que {string} do evento é obrigatório")]
async fn operation_is_rejected_missing_required_field(
    world: &mut AppWorld,
    required_field: String,
) {
    let (status, reason) = fetch_last_event_operation_outcome(world.database_pool()).await;
    let expected_reason = format!("missing:{required_field}");
    assert_eq!(status, "rejected");
    assert_eq!(reason.as_deref(), Some(expected_reason.as_str()));
}

/// Verifica que a operação foi recusada porque o término informado não é posterior ao início.
#[then("a operação é recusada informando que o horário de término deve ser posterior ao início")]
#[then("a operação é recusada informando que o término deve ser posterior ao início")]
async fn operation_is_rejected_invalid_period(world: &mut AppWorld) {
    let (status, reason) = fetch_last_event_operation_outcome(world.database_pool()).await;
    assert_eq!(status, "rejected");
    assert_eq!(reason.as_deref(), Some("invalid_period"));
}

/// Verifica que nenhum evento foi criado no CA após a tentativa recusada.
#[then(expr = "nenhum novo evento é registrado em {string}")]
async fn no_new_event_is_registered_in_ca(world: &mut AppWorld, ca: String) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event WHERE ca_id = $1")
        .bind(ca_id)
        .fetch_one(pool)
        .await
        .expect("deve contar eventos registrados no CA");

    assert_eq!(
        count, 0,
        "nenhum novo evento deveria ter sido registrado em {ca}",
    );
}

/// Representa os campos persistidos de um evento para verificação de atualização ou inalterabilidade.
#[derive(Debug, PartialEq, Eq, FromRow)]
struct EventDetailsRow {
    title: String,
    description: String,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
    location: String,
    status: EventPublicationStatus,
}

/// Verifica que o evento editado apresenta no CA todos os novos dados informados na tabela.
#[then(expr = "o evento passa a apresentar em {string} os dados atualizados:")]
async fn event_presents_updated_data_in_ca(world: &mut AppWorld, ca: String, step: &Step) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;
    let event_id = fetch_last_affected_event_id(pool).await;
    let expected = EventFormInput::from_step(step);

    let current: EventDetailsRow = sqlx::query_as(
        "SELECT title, description, starts_at, ends_at, location, status
         FROM event
         WHERE id = $1 AND ca_id = $2",
    )
    .bind(event_id)
    .bind(ca_id)
    .fetch_one(pool)
    .await
    .expect("deve consultar os dados atualizados do evento no CA");

    assert_eq!(current.title, expected.title);
    assert_eq!(current.description, expected.description);
    assert_eq!(current.starts_at, parse_event_datetime(&expected.starts_at));
    assert_eq!(current.ends_at, parse_event_datetime(&expected.ends_at));
    assert_eq!(current.location, expected.location);
}

/// Verifica que o evento editado passou para o estado pendente de nova homologação no CA.
#[then(expr = "o evento passa a ficar pendente de nova homologação em {string}")]
async fn event_becomes_pending_new_approval_in_ca(world: &mut AppWorld, ca: String) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;
    let event_id = fetch_last_affected_event_id(pool).await;

    let status: EventPublicationStatus =
        sqlx::query_scalar("SELECT status FROM event WHERE id = $1 AND ca_id = $2")
            .bind(event_id)
            .bind(ca_id)
            .fetch_one(pool)
            .await
            .expect("deve consultar situação do evento após edição");

    assert_eq!(
        status,
        EventPublicationStatus::PendingReview,
        "o evento editado deveria estar pendente de nova homologação em {ca}",
    );
}

/// Verifica que o evento editado foi retirado da agenda pública enquanto aguarda homologação.
#[then("o evento é retirado da agenda pública enquanto aguarda a homologação")]
async fn event_is_removed_from_public_schedule_while_pending_approval(world: &mut AppWorld) {
    let pool = world.database_pool();
    let event_id = fetch_last_affected_event_id(pool).await;

    let (ca_id, status): (Uuid, EventPublicationStatus) =
        sqlx::query_as("SELECT ca_id, status FROM event WHERE id = $1")
            .bind(event_id)
            .fetch_one(pool)
            .await
            .expect("deve consultar CA e status do evento");

    assert_eq!(status, EventPublicationStatus::PendingReview);

    let service = build_event_service(pool);
    let published = service
        .list_published_events_by_ca(ListPublishedEventsByCaQuery {
            academic_center_id: ca_id,
        })
        .await
        .expect("deve consultar agenda pública do CA");

    assert!(
        published.iter().all(|event| event.id() != event_id),
        "o evento pendente de homologação não deveria aparecer na agenda pública",
    );
}

/// Verifica que o evento permaneceu exatamente com os mesmos dados anteriores após uma recusa.
#[then(expr = "o evento {string} permanece inalterado em {string}")]
async fn event_remains_unchanged_in_ca(world: &mut AppWorld, event_title: String, ca: String) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;

    let snapshot: EventDetailsRow = sqlx::query_as(
        "SELECT title, description, starts_at, ends_at, location, status
         FROM bdd_event_snapshot
         WHERE ca_id = $1 AND title = $2",
    )
    .bind(ca_id)
    .bind(event_title.trim())
    .fetch_one(pool)
    .await
    .expect("deve existir retrato prévio do evento");

    let current: EventDetailsRow = sqlx::query_as(
        "SELECT title, description, starts_at, ends_at, location, status
         FROM event
         WHERE ca_id = $1 AND title = $2",
    )
    .bind(ca_id)
    .bind(event_title.trim())
    .fetch_one(pool)
    .await
    .expect("deve consultar o evento atual no CA");

    assert_eq!(
        current, snapshot,
        "o evento '{event_title}' em {ca} deveria permanecer inalterado",
    );
}

/// Verifica que o evento indicado pelo título não foi publicado na agenda do CA.
#[then(expr = "o evento {string} não é publicado na agenda de {string}")]
async fn event_is_not_published_in_ca_schedule(
    world: &mut AppWorld,
    event_title: String,
    ca: String,
) {
    let pool = world.database_pool();
    let ca_id = find_ca_id(pool, &ca).await;
    let service = build_event_service(pool);

    let published = service
        .list_published_events_by_ca(ListPublishedEventsByCaQuery {
            academic_center_id: ca_id,
        })
        .await
        .expect("deve consultar agenda publicada do CA");

    assert!(
        published
            .iter()
            .all(|event| event.title() != event_title.trim()),
        "o evento '{event_title}' não deveria estar publicado na agenda de {ca}",
    );
}

// ============================================================================
// Passos pendentes das regras pós-MVP (homologação e ambiente físico do CA)
// ============================================================================

/// Pendente: que a edição de um evento publicado em {string} o retirou da agenda pública.
#[given(
    regex = r#"^que a edição de um evento publicado em "([^"]*)" o retirou da agenda pública$"#
)]
fn given_que_a_edicao_de_um_evento_publicado_em_valor_o_retirou_da_agenda_publica(
    _world: &mut AppWorld,
    _value_1: String,
) {
    pending_step("que a edição de um evento publicado em {string} o retirou da agenda pública");
}

/// Pendente: que existe em {string} um evento no local {string} aguardando homologação.
#[given(regex = r#"^que existe em "([^"]*)" um evento no local "([^"]*)" aguardando homologação$"#)]
fn given_que_existe_em_valor_um_evento_no_local_valor_aguardando_homologacao(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    pending_step("que existe em {string} um evento no local {string} aguardando homologação");
}

/// Pendente: que existe em {string} um evento publicado em outro local.
#[given(regex = r#"^que existe em "([^"]*)" um evento publicado em outro local$"#)]
fn given_que_existe_em_valor_um_evento_publicado_em_outro_local(
    _world: &mut AppWorld,
    _value_1: String,
) {
    pending_step("que existe em {string} um evento publicado em outro local");
}

/// Pendente: que existe um evento em rascunho no local {string}.
#[given(regex = r#"^que existe um evento em rascunho no local "([^"]*)"$"#)]
fn given_que_existe_um_evento_em_rascunho_no_local_valor(_world: &mut AppWorld, _value_1: String) {
    pending_step("que existe um evento em rascunho no local {string}");
}

/// Pendente: que o gestor {string} possui publicação direta de eventos em {string}.
#[given(regex = r#"^que o gestor "([^"]*)" possui publicação direta de eventos em "([^"]*)"$"#)]
fn given_que_o_gestor_valor_possui_publicacao_direta_de_eventos_em_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    pending_step("que o gestor {string} possui publicação direta de eventos em {string}");
}

/// Pendente: que o integrante possui a permissão {string} em {string}.
#[given(regex = r#"^que o integrante possui a permissão "([^"]*)" em "([^"]*)"$"#)]
fn given_que_o_integrante_possui_a_permissao_valor_em_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    pending_step("que o integrante possui a permissão {string} em {string}");
}

/// Pendente: a criação não publica automaticamente o evento.
#[then(regex = r#"^a criação não publica automaticamente o evento$"#)]
fn then_a_criacao_nao_publica_automaticamente_o_evento(_world: &mut AppWorld) {
    pending_step("a criação não publica automaticamente o evento");
}

/// Pendente: a opção {string} permanece identificada como seu local.
#[then(regex = r#"^a opção "([^"]*)" permanece identificada como seu local$"#)]
fn then_a_opcao_valor_permanece_identificada_como_seu_local(
    _world: &mut AppWorld,
    _value_1: String,
) {
    pending_step("a opção {string} permanece identificada como seu local");
}

/// Pendente: nenhum horário de término é inventado pelo sistema.
#[then(regex = r#"^nenhum horário de término é inventado pelo sistema$"#)]
fn then_nenhum_horario_de_termino_e_inventado_pelo_sistema(_world: &mut AppWorld) {
    pending_step("nenhum horário de término é inventado pelo sistema");
}

/// Pendente: o aplicativo identifica que a publicação exige homologação.
#[then(regex = r#"^o aplicativo identifica que a publicação exige homologação$"#)]
fn then_o_aplicativo_identifica_que_a_publicacao_exige_homologacao(_world: &mut AppWorld) {
    pending_step("o aplicativo identifica que a publicação exige homologação");
}

/// Pendente: o evento aguarda uma ação explícita de homologação.
#[then(regex = r#"^o evento aguarda uma ação explícita de homologação$"#)]
fn then_o_evento_aguarda_uma_acao_explicita_de_homologacao(_world: &mut AppWorld) {
    pending_step("o evento aguarda uma ação explícita de homologação");
}

/// Pendente: o evento aparece na agenda pública de {string}.
#[then(regex = r#"^o evento aparece na agenda pública de "([^"]*)"$"#)]
fn then_o_evento_aparece_na_agenda_publica_de_valor(_world: &mut AppWorld, _value_1: String) {
    pending_step("o evento aparece na agenda pública de {string}");
}

/// Pendente: o evento fica pendente de homologação em {string}.
#[then(regex = r#"^o evento fica pendente de homologação em "([^"]*)"$"#)]
fn then_o_evento_fica_pendente_de_homologacao_em_valor(_world: &mut AppWorld, _value_1: String) {
    pending_step("o evento fica pendente de homologação em {string}");
}

/// Pendente: o evento fica pendente de nova homologação.
#[then(regex = r#"^o evento fica pendente de nova homologação$"#)]
fn then_o_evento_fica_pendente_de_nova_homologacao(_world: &mut AppWorld) {
    pending_step("o evento fica pendente de nova homologação");
}

/// Pendente: o evento não aparece na agenda pública antes da aprovação.
#[then(regex = r#"^o evento não aparece na agenda pública antes da aprovação$"#)]
fn then_o_evento_nao_aparece_na_agenda_publica_antes_da_aprovacao(_world: &mut AppWorld) {
    pending_step("o evento não aparece na agenda pública antes da aprovação");
}

/// Pendente: o evento não é publicado na agenda de {string}.
#[then(regex = r#"^o evento não é publicado na agenda de "([^"]*)"$"#)]
fn then_o_evento_nao_e_publicado_na_agenda_de_valor(_world: &mut AppWorld, _value_1: String) {
    pending_step("o evento não é publicado na agenda de {string}");
}

/// Pendente: o evento passa a ficar pendente de homologação.
#[then(regex = r#"^o evento passa a ficar pendente de homologação$"#)]
fn then_o_evento_passa_a_ficar_pendente_de_homologacao(_world: &mut AppWorld) {
    pending_step("o evento passa a ficar pendente de homologação");
}

/// Pendente: o evento retorna à agenda pública com os dados homologados.
#[then(regex = r#"^o evento retorna à agenda pública com os dados homologados$"#)]
fn then_o_evento_retorna_a_agenda_publica_com_os_dados_homologados(_world: &mut AppWorld) {
    pending_step("o evento retorna à agenda pública com os dados homologados");
}

/// Pendente: o evento é publicado na agenda de {string}.
#[then(regex = r#"^o evento é publicado na agenda de "([^"]*)"$"#)]
fn then_o_evento_e_publicado_na_agenda_de_valor(_world: &mut AppWorld, _value_1: String) {
    pending_step("o evento é publicado na agenda de {string}");
}

/// Pendente: o evento é registrado sem horário de término.
#[then(regex = r#"^o evento é registrado sem horário de término$"#)]
fn then_o_evento_e_registrado_sem_horario_de_termino(_world: &mut AppWorld) {
    pending_step("o evento é registrado sem horário de término");
}

/// Pendente: o local do evento fica associado ao espaço do CA {string}.
#[then(regex = r#"^o local do evento fica associado ao espaço do CA "([^"]*)"$"#)]
fn then_o_local_do_evento_fica_associado_ao_espaco_do_ca_valor(
    _world: &mut AppWorld,
    _value_1: String,
) {
    pending_step("o local do evento fica associado ao espaço do CA {string}");
}

/// Pendente: o proponente pode identificar que a publicação foi rejeitada.
#[then(regex = r#"^o proponente pode identificar que a publicação foi rejeitada$"#)]
fn then_o_proponente_pode_identificar_que_a_publicacao_foi_rejeitada(_world: &mut AppWorld) {
    pending_step("o proponente pode identificar que a publicação foi rejeitada");
}

/// Pendente: permanece fora da agenda pública.
#[then(regex = r#"^permanece fora da agenda pública$"#)]
fn then_permanece_fora_da_agenda_publica(_world: &mut AppWorld) {
    pending_step("permanece fora da agenda pública");
}

/// Pendente: sai da agenda pública até que a alteração seja aprovada.
#[then(regex = r#"^sai da agenda pública até que a alteração seja aprovada$"#)]
fn then_sai_da_agenda_publica_ate_que_a_alteracao_seja_aprovada(_world: &mut AppWorld) {
    pending_step("sai da agenda pública até que a alteração seja aprovada");
}

/// Pendente: aprova a alteração do evento.
#[when(regex = r#"^aprova a alteração do evento$"#)]
fn when_aprova_a_alteracao_do_evento(_world: &mut AppWorld) {
    pending_step("aprova a alteração do evento");
}

/// Pendente: aprova a publicação do evento.
#[when(regex = r#"^aprova a publicação do evento$"#)]
fn when_aprova_a_publicacao_do_evento(_world: &mut AppWorld) {
    pending_step("aprova a publicação do evento");
}

/// Pendente: cria e publica diretamente um evento válido em um local diferente do ambiente físico do próprio CA.
#[when(
    regex = r#"^cria e publica diretamente um evento válido em um local diferente do ambiente físico do próprio CA$"#
)]
fn when_cria_e_publica_diretamente_um_evento_valido_em_um_local_diferente_do_ambiente_fisico_do_proprio_ca(
    _world: &mut AppWorld,
) {
    pending_step(
        "cria e publica diretamente um evento válido em um local diferente do ambiente físico do próprio CA",
    );
}

/// Pendente: cria um evento válido com o local {string} e solicita a publicação.
#[when(regex = r#"^cria um evento válido com o local "([^"]*)" e solicita a publicação$"#)]
fn when_cria_um_evento_valido_com_o_local_valor_e_solicita_a_publicacao(
    _world: &mut AppWorld,
    _value_1: String,
) {
    pending_step("cria um evento válido com o local {string} e solicita a publicação");
}

/// Pendente: cria um evento válido com o local {string} e solicita a publicação direta.
#[when(regex = r#"^cria um evento válido com o local "([^"]*)" e solicita a publicação direta$"#)]
fn when_cria_um_evento_valido_com_o_local_valor_e_solicita_a_publicacao_direta(
    _world: &mut AppWorld,
    _value_1: String,
) {
    pending_step("cria um evento válido com o local {string} e solicita a publicação direta");
}

/// Pendente: o gestor com publicação direta solicita a publicação desse rascunho em {string}.
#[when(
    regex = r#"^o gestor com publicação direta solicita a publicação desse rascunho em "([^"]*)"$"#
)]
fn when_o_gestor_com_publicacao_direta_solicita_a_publicacao_desse_rascunho_em_valor(
    _world: &mut AppWorld,
    _value_1: String,
) {
    pending_step("o gestor com publicação direta solicita a publicação desse rascunho em {string}");
}

/// Pendente: o gestor {string} altera o local para {string}.
#[when(regex = r#"^o gestor "([^"]*)" altera o local para "([^"]*)"$"#)]
fn when_o_gestor_valor_altera_o_local_para_valor(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    pending_step("o gestor {string} altera o local para {string}");
}

/// Pendente: o gestor {string} seleciona {string} como local de um evento válido.
#[when(regex = r#"^o gestor "([^"]*)" seleciona "([^"]*)" como local de um evento válido$"#)]
fn when_o_gestor_valor_seleciona_valor_como_local_de_um_evento_valido(
    _world: &mut AppWorld,
    _value_1: String,
    _value_2: String,
) {
    pending_step("o gestor {string} seleciona {string} como local de um evento válido");
}

/// Pendente: rejeita a publicação do evento.
#[when(regex = r#"^rejeita a publicação do evento$"#)]
fn when_rejeita_a_publicacao_do_evento(_world: &mut AppWorld) {
    pending_step("rejeita a publicação do evento");
}
