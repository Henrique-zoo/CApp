//! Cadastro da preparação eleitoral antes da cerimônia de chaves.

use std::collections::HashSet;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::{DateTime, Timelike, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    api::{
        error::{ApiError, ApiResult},
        state::AppState,
    },
    modules::{
        ca::{
            application::ports::AcademicCenterRepository,
            domain::entities::{AcademicCenterStatus, Permission},
        },
        identity::api::extractors::AuthenticatedInstitutionalIdentity,
    },
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ElectionSetup {
    id: Uuid,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
    commission_account_id: Uuid,
    slates: Vec<SlateSetup>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SlateSetup {
    name: String,
    account_id: Uuid,
}

fn invalid(message: &str) -> ApiError {
    ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid_election_setup",
        message,
        None,
    )
}

pub(super) async fn create(
    State(state): State<AppState>,
    Path(center): Path<Uuid>,
    identity: AuthenticatedInstitutionalIdentity,
    Json(setup): Json<ElectionSetup>,
) -> ApiResult<StatusCode> {
    let identity = identity.into_inner();
    let db = &state.pg_database;
    AcademicCenterRepository::find_by_id(db, center)
        .await
        .map_err(|_| ApiError::internal_server_error())?
        .filter(|ca| {
            ca.institution_id() == identity.institution_id
                && ca.status() == AcademicCenterStatus::Active
        })
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "ca_not_found",
                "Centro Acadêmico indisponível.",
                None,
            )
        })?;
    if !state
        .authorization
        .has_permission(
            identity.user_id,
            center,
            &Permission::ManageElectoralCommission,
        )
        .await
        .map_err(|_| ApiError::internal_server_error())?
    {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "election_setup_forbidden",
            "Sua conta precisa gerenciar a comissão eleitoral do CA.",
            None,
        ));
    }
    if setup.id.is_nil()
        || setup.starts_at <= Utc::now()
        || setup.ends_at <= setup.starts_at
        || setup.starts_at.nanosecond() != 0
        || setup.ends_at.nanosecond() != 0
    {
        return Err(invalid(
            "Informe um período eleitoral com início futuro e segundos inteiros.",
        ));
    }
    if !(1..=50).contains(&setup.slates.len()) {
        return Err(invalid("Informe entre uma e cinquenta chapas."));
    }
    let mut names = HashSet::new();
    let mut authorities = HashSet::from([setup.commission_account_id]);
    let mut account_ids = vec![setup.commission_account_id];
    let mut slate_names = vec![None];
    for slate in &setup.slates {
        let name = slate.name.trim();
        if name.is_empty()
            || name.chars().count() > 200
            || !names.insert(name.to_lowercase())
            || !authorities.insert(slate.account_id)
        {
            return Err(invalid(
                "Use nomes únicos e uma conta diferente para a comissão e cada chapa.",
            ));
        }
        account_ids.push(slate.account_id);
        slate_names.push(Some(name));
    }

    let valid_accounts: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM app_user u
         JOIN institutional_verification v ON v.user_id = u.id
         JOIN institution i ON i.id = v.institution_id
         WHERE u.id = ANY($1) AND u.status = 'active' AND i.id = $2
           AND v.microsoft_tenant_id = i.microsoft_tenant_id
           AND v.checked_at <= now() AND v.expires_at > now()",
    )
    .bind(&account_ids)
    .bind(identity.institution_id)
    .fetch_one(&db.pool)
    .await
    .map_err(|_| ApiError::internal_server_error())?;
    if valid_accounts != account_ids.len() as i64 {
        return Err(invalid(
            "Todas as autoridades precisam de uma conta ativa e verificada na instituição.",
        ));
    }

    let mut transaction = db
        .pool
        .begin()
        .await
        .map_err(|_| ApiError::internal_server_error())?;
    let inserted = sqlx::query(
        "INSERT INTO election (election_id, academic_center_id, starts_at, ends_at)
         VALUES ($1, $2, $3, $4) ON CONFLICT (election_id) DO NOTHING",
    )
    .bind(setup.id)
    .bind(center)
    .bind(setup.starts_at)
    .bind(setup.ends_at)
    .execute(&mut *transaction)
    .await
    .map_err(|_| ApiError::internal_server_error())?;
    if inserted.rows_affected() == 0 {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "election_already_exists",
            "O cadastro desta eleição já foi recebido. Atualize o catálogo.",
            None,
        ));
    }
    sqlx::query(
        "INSERT INTO election_authority
           (election_id, authority_id, account_id, role, slate_id, slate_name, position)
         SELECT $1, gen_random_uuid(), account, CASE WHEN name IS NULL THEN 'commission' ELSE 'slate' END,
                CASE WHEN name IS NOT NULL THEN gen_random_uuid() END, name,
                CASE WHEN name IS NOT NULL THEN position - 1 END
         FROM unnest($2::uuid[], $3::text[]) WITH ORDINALITY AS setup(account, name, position)",
    )
    .bind(setup.id).bind(&account_ids).bind(&slate_names)
    .execute(&mut *transaction).await.map_err(|_| ApiError::internal_server_error())?;
    transaction
        .commit()
        .await
        .map_err(|_| ApiError::internal_server_error())?;
    Ok(StatusCode::CREATED)
}
