//! Publicação e consulta de receitas, despesas e seus documentos PDF.

use axum::{
    Json,
    extract::{Multipart, Path, State},
    http::{
        StatusCode,
        header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE},
    },
    response::IntoResponse,
};
use uuid::Uuid;

use super::dto::{FinancialDraft, FinancialEntry};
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
        materials::application::services::validate_pdf,
    },
};

fn private_response() -> [(axum::http::HeaderName, &'static str); 1] {
    [(CACHE_CONTROL, "private, no-store")]
}

async fn check_center(state: &AppState, center: Uuid, institution: Uuid) -> ApiResult<()> {
    AcademicCenterRepository::find_by_id(&state.pg_database, center)
        .await
        .map_err(|_| ApiError::internal_server_error())?
        .filter(|ca| {
            ca.institution_id() == institution && ca.status() == AcademicCenterStatus::Active
        })
        .map(|_| ())
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "ca_not_found",
                "Centro Acadêmico indisponível.",
                None,
            )
        })
}

pub(super) async fn list(
    State(state): State<AppState>,
    Path(center): Path<Uuid>,
    identity: AuthenticatedInstitutionalIdentity,
) -> ApiResult<impl IntoResponse> {
    check_center(&state, center, identity.0.institution_id).await?;
    let entries = sqlx::query_as::<_, FinancialEntry>(
        "SELECT id, kind, description, amount_cents, published_at FROM financial_entry
         WHERE academic_center_id = $1 ORDER BY published_at DESC, id",
    )
    .bind(center)
    .fetch_all(&state.pg_database.pool)
    .await
    .map_err(|_| ApiError::internal_server_error())?;
    Ok((private_response(), Json(entries)))
}

pub(super) async fn document(
    State(state): State<AppState>,
    Path((center, entry)): Path<(Uuid, Uuid)>,
    identity: AuthenticatedInstitutionalIdentity,
) -> ApiResult<impl IntoResponse> {
    check_center(&state, center, identity.0.institution_id).await?;
    let pdf: Vec<u8> = sqlx::query_scalar(
        "SELECT document FROM financial_entry WHERE academic_center_id = $1 AND id = $2",
    )
    .bind(center)
    .bind(entry)
    .fetch_optional(&state.pg_database.pool)
    .await
    .map_err(|_| ApiError::internal_server_error())?
    .ok_or_else(|| {
        ApiError::new(
            StatusCode::NOT_FOUND,
            "financial_entry_not_found",
            "Documento indisponível.",
            None,
        )
    })?;
    Ok((
        [
            (CACHE_CONTROL, "private, no-store"),
            (CONTENT_TYPE, "application/pdf"),
            (
                CONTENT_DISPOSITION,
                "attachment; filename=\"comprovante.pdf\"",
            ),
        ],
        pdf,
    ))
}

pub(super) async fn publish(
    State(state): State<AppState>,
    Path(center): Path<Uuid>,
    identity: AuthenticatedInstitutionalIdentity,
    mut form: Multipart,
) -> ApiResult<StatusCode> {
    let identity = identity.into_inner();
    check_center(&state, center, identity.institution_id).await?;
    if !state
        .authorization
        .has_permission(
            identity.user_id,
            center,
            &Permission::PublishFinancialStatements,
        )
        .await
        .map_err(|_| ApiError::internal_server_error())?
    {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "financial_publish_forbidden",
            "Sua conta precisa ter permissão para publicar a prestação de contas.",
            None,
        ));
    }
    let invalid = || {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_financial_entry",
            "Confira o valor, a descrição e o documento PDF de até 10 MB.",
            None,
        )
    };
    let mut draft = None;
    let mut pdf = None;
    while let Some(field) = form.next_field().await.map_err(|_| invalid())? {
        match field.name() {
            Some("metadata") if draft.is_none() => {
                let bytes = field.bytes().await.map_err(|_| invalid())?;
                if bytes.len() > 4096 {
                    return Err(invalid());
                }
                draft =
                    Some(serde_json::from_slice::<FinancialDraft>(&bytes).map_err(|_| invalid())?);
            }
            Some("file") if pdf.is_none() && field.content_type() == Some("application/pdf") => {
                let bytes = field.bytes().await.map_err(|_| invalid())?;
                validate_pdf(&bytes).map_err(|_| invalid())?;
                pdf = Some(bytes);
            }
            _ => return Err(invalid()),
        }
    }
    let draft = draft.ok_or_else(invalid)?;
    let pdf = pdf.ok_or_else(invalid)?;
    let description = draft.description.trim();
    if draft.id.is_nil()
        || !matches!(draft.kind.as_str(), "income" | "expense")
        || !(1..=500).contains(&description.chars().count())
        || !(1..=999999999999).contains(&draft.amount_cents)
    {
        return Err(invalid());
    }
    let inserted = sqlx::query(
        "INSERT INTO financial_entry (id, academic_center_id, published_by, kind, description, amount_cents, document)
         VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (id) DO NOTHING",
    )
    .bind(draft.id).bind(center).bind(identity.user_id).bind(draft.kind)
    .bind(description).bind(draft.amount_cents).bind(pdf.as_ref())
    .execute(&state.pg_database.pool).await.map_err(|_| ApiError::internal_server_error())?;
    if inserted.rows_affected() == 0 {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "financial_entry_already_published",
            "O lançamento já foi recebido. Atualize a lista.",
            None,
        ));
    }
    Ok(StatusCode::CREATED)
}
