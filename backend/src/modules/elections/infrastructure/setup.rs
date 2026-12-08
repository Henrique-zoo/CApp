//! Persiste a indicação eleitoral e, depois, a configuração decidida pela comissão.

use uuid::Uuid;

use crate::{
    infrastructure::database::PgDatabase,
    modules::elections::application::services::setup::{
        Configuration, ElectionSetupRepository, PendingSetup, SetupActor, SetupError,
    },
};

impl From<sqlx::Error> for SetupError {
    fn from(value: sqlx::Error) -> Self {
        Self::Storage(Box::new(value))
    }
}

#[async_trait::async_trait]
impl ElectionSetupRepository for PgDatabase {
    async fn designate(
        &self,
        actor: SetupActor,
        center: Uuid,
        id: Uuid,
        commission: Uuid,
    ) -> Result<(), SetupError> {
        let mut transaction = self.pool.begin().await?;
        let available = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM academic_center
             WHERE id = $1 AND institution_id = $2 AND status = 'active'
             FOR SHARE",
        )
        .bind(center)
        .bind(actor.institution)
        .fetch_optional(&mut *transaction)
        .await?;
        if available.is_none() {
            return Err(SetupError::NotFound);
        }

        ensure_active_accounts(&mut transaction, actor.institution, &[commission]).await?;
        let inserted = sqlx::query(
            "INSERT INTO election_commission_designation
                (election_id, academic_center_id, commission_account_id, designated_by)
             SELECT $1, $2, $3, $4
             WHERE NOT EXISTS (SELECT 1 FROM election WHERE election_id = $1)
             ON CONFLICT DO NOTHING",
        )
        .bind(id)
        .bind(center)
        .bind(commission)
        .bind(actor.account)
        .execute(&mut *transaction)
        .await?;
        if inserted.rows_affected() == 0 {
            return Err(SetupError::Conflict);
        }

        transaction.commit().await?;
        Ok(())
    }

    async fn list_pending(
        &self,
        actor: SetupActor,
        center: Uuid,
        manages_commission: bool,
    ) -> Result<Vec<PendingSetup>, SetupError> {
        let rows = sqlx::query_as::<_, (Uuid, String, bool)>(
            "SELECT d.election_id, COALESCE(u.nickname, u.name, 'Representante'),
                    d.commission_account_id = $3
             FROM election_commission_designation d
             JOIN academic_center c ON c.id = d.academic_center_id
             JOIN app_user u ON u.id = d.commission_account_id
             WHERE c.id = $1 AND c.institution_id = $2 AND c.status = 'active'
               AND (d.commission_account_id = $3 OR $4)
               AND NOT EXISTS (SELECT 1 FROM election e WHERE e.election_id = d.election_id)
             ORDER BY d.designated_at DESC, d.election_id
             LIMIT 30",
        )
        .bind(center)
        .bind(actor.institution)
        .bind(actor.account)
        .bind(manages_commission)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|(id, representative, can_configure)| PendingSetup {
                id,
                representative,
                can_configure,
            })
            .collect())
    }

    async fn configure(
        &self,
        actor: SetupActor,
        id: Uuid,
        settings: Configuration,
    ) -> Result<(), SetupError> {
        let mut transaction = self.pool.begin().await?;
        let (center, commission) = sqlx::query_as::<_, (Uuid, Uuid)>(
            "SELECT d.academic_center_id, d.commission_account_id
             FROM election_commission_designation d
             JOIN academic_center c ON c.id = d.academic_center_id
             WHERE d.election_id = $1 AND c.institution_id = $2 AND c.status = 'active'
             FOR UPDATE OF d FOR SHARE OF c",
        )
        .bind(id)
        .bind(actor.institution)
        .fetch_optional(&mut *transaction)
        .await?
        .ok_or(SetupError::NotFound)?;
        if commission != actor.account {
            return Err(SetupError::Forbidden);
        }

        let accounts: Vec<_> = std::iter::once(commission)
            .chain(settings.slates.iter().map(|slate| slate.account))
            .collect();
        ensure_active_accounts(&mut transaction, actor.institution, &accounts).await?;

        let inserted = sqlx::query(
            "INSERT INTO election (election_id, academic_center_id, starts_at, ends_at)
             VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
        )
        .bind(id)
        .bind(center)
        .bind(settings.starts_at)
        .bind(settings.ends_at)
        .execute(&mut *transaction)
        .await?;
        if inserted.rows_affected() == 0 {
            return Err(SetupError::Conflict);
        }

        let names: Vec<_> = std::iter::once(None)
            .chain(
                settings
                    .slates
                    .iter()
                    .map(|slate| Some(slate.name.as_str())),
            )
            .collect();
        sqlx::query(
            "INSERT INTO election_authority
                (election_id, authority_id, account_id, role, slate_id, slate_name, position)
             SELECT $1, gen_random_uuid(), account,
                    CASE WHEN name IS NULL THEN 'commission' ELSE 'slate' END,
                    CASE WHEN name IS NOT NULL THEN gen_random_uuid() END, name,
                    CASE WHEN name IS NOT NULL THEN position - 1 END
             FROM unnest($2::uuid[], $3::text[]) WITH ORDINALITY AS setup(account, name, position)",
        )
        .bind(id)
        .bind(&accounts)
        .bind(&names)
        .execute(&mut *transaction)
        .await?;

        transaction.commit().await?;
        Ok(())
    }
}

/// Conserva as contas em estado elegível até confirmar a designação.
async fn ensure_active_accounts(
    transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    institution: Uuid,
    accounts: &[Uuid],
) -> Result<(), SetupError> {
    let matched = sqlx::query_scalar::<_, Uuid>(
        "SELECT u.id FROM app_user u
         JOIN institutional_verification v ON v.user_id = u.id
         JOIN institution i ON i.id = v.institution_id
         WHERE u.id = ANY($1) AND u.status = 'active' AND i.id = $2
           AND v.microsoft_tenant_id = i.microsoft_tenant_id
           AND v.checked_at <= now() AND v.expires_at > now()
         ORDER BY u.id FOR SHARE OF u, v",
    )
    .bind(accounts)
    .bind(institution)
    .fetch_all(&mut **transaction)
    .await?;

    if matched.len() != accounts.len() {
        return Err(SetupError::Invalid(
            "Todas as autoridades precisam de uma conta ativa e verificada na instituição.",
        ));
    }
    Ok(())
}
