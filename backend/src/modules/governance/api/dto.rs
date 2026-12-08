//! Dados dos lançamentos publicados na prestação de contas.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FinancialDraft {
    pub id: Uuid,
    pub kind: String,
    pub description: String,
    pub amount_cents: i64,
}

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub(super) struct FinancialEntry {
    pub id: Uuid,
    pub kind: String,
    pub description: String,
    pub amount_cents: i64,
    pub published_at: DateTime<Utc>,
}
