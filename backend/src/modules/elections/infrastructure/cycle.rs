//! Aplica abertura, desfecho e posse sob os bloqueios do PostgreSQL.

use chrono::{DateTime, Months, NaiveDate, Utc};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    infrastructure::database::PgDatabase,
    modules::{
        ca::{application::ports::ManagementAssignment, domain::entities::Mandate},
        elections::{
            application::{
                board::BoardError,
                ports::ElectionCycleRepository,
                services::{
                    cycle::{
                        self, AuthorityTask, CycleDetails, ElectionOutcome, IdentifiedVote,
                        ListedSlate, Outcome, VoteCount, VoteRows,
                    },
                    preparation,
                    setup::SetupActor,
                },
            },
            crypto_wire::ServerSigner,
            domain::identifiers::{AccountId, ElectionId},
        },
    },
};

#[derive(sqlx::FromRow)]
struct ElectionRow {
    election_id: Uuid,
    academic_center_id: Uuid,
    modality: String,
    status: String,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
    manifest_hash: Option<String>,
    registration_opens: Option<DateTime<Utc>>,
    takeover_date: Option<NaiveDate>,
    mandate_duration_months: Option<i32>,
}

const ROW_FIELDS: &str = "e.election_id, e.academic_center_id, e.modality, e.status,
    e.starts_at, e.ends_at, e.takeover_date, e.mandate_duration_months,
    e.registrations_opened_at AS registration_opens, b.manifest_hash";

fn invalid() -> BoardError {
    BoardError::InvalidArtifact("ciclo eleitoral")
}

impl PgDatabase {
    /// Processa os pleitos prontos sem impedir o avanço dos demais em caso de falha.
    pub(crate) async fn process_elections(
        &self,
        signer: Option<&ServerSigner>,
    ) -> Result<(), BoardError> {
        let opens: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
            "SELECT e.election_id, a.account_id, e.modality FROM election e
             JOIN election_authority a ON a.election_id = e.election_id AND a.role = 'commission'
             WHERE e.takeover_date IS NOT NULL AND e.status = 'preparing'
               AND e.starts_at <= clock_timestamp() AND e.ends_at > clock_timestamp()
               AND EXISTS (SELECT 1 FROM election_authority s WHERE s.election_id = e.election_id AND s.role = 'slate')",
        ).fetch_all(&self.pool).await?;
        for (id, commission, mode) in opens {
            let result = if mode == "confidential" {
                let Some(signer) = signer else {
                    continue;
                };
                preparation::publish_automatically(
                    self,
                    signer,
                    ElectionId::try_from_uuid(id).map_err(|_| invalid())?,
                    AccountId::try_from_uuid(commission).map_err(|_| invalid())?,
                )
                .await
            } else {
                sqlx::query("UPDATE election SET status = 'published' WHERE election_id = $1
                    AND status = 'preparing' AND starts_at <= clock_timestamp() AND ends_at > clock_timestamp()")
                    .bind(id).execute(&self.pool).await.map(|_| ()).map_err(Into::into)
            };
            if let Err(error) = result {
                tracing::error!(%id, %error, "Falha ao abrir eleição");
            }
        }

        sqlx::query(
            "UPDATE election SET status = 'closed' WHERE modality = 'identified'
                      AND status = 'published' AND ends_at <= clock_timestamp()",
        )
        .execute(&self.pool)
        .await?;
        let due: Vec<Uuid> = sqlx::query_scalar(
            "SELECT e.election_id FROM election e
             LEFT JOIN election_outcome o USING (election_id)
             LEFT JOIN election_tally_result t USING (election_id)
             WHERE e.status = 'closed' AND e.takeover_date IS NOT NULL
               AND (e.modality = 'identified' OR t.status = 'valid')
               AND (o.election_id IS NULL OR (o.decision = 'elected' AND o.mandate_id IS NULL
                   AND e.takeover_date <= (clock_timestamp() AT TIME ZONE 'America/Sao_Paulo')::date))",
        ).fetch_all(&self.pool).await?;
        for id in due {
            if let Err(error) = self.finalize(id).await {
                tracing::error!(%id, %error, "Falha ao processar desfecho eleitoral");
            }
        }
        Ok(())
    }

    async fn finalize(&self, id: Uuid) -> Result<(), BoardError> {
        let mut tx = self.pool.begin().await?;
        let election: ElectionRow = sqlx::query_as(&format!(
            "SELECT {ROW_FIELDS} FROM election e LEFT JOIN election_board b USING (election_id)
             WHERE e.election_id = $1 AND e.status = 'closed' FOR UPDATE OF e"
        ))
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        let existing: Option<(String, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
            "SELECT decision, slate_id, mandate_id FROM election_outcome WHERE election_id = $1",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
        let winner = if let Some((_, slate, mandate)) = existing {
            slate.filter(|_| mandate.is_none())
        } else {
            let Some(counts) = counts(&mut tx, &election).await? else {
                return Ok(());
            };
            let (decision, slate) = match cycle::decide(counts) {
                Outcome::Elected(slate) => ("elected", Some(slate)),
                Outcome::Tie => ("tie", None),
                Outcome::NoValidVotes => ("no_valid_votes", None),
            };
            sqlx::query("INSERT INTO election_outcome (election_id, decision, slate_id) VALUES ($1, $2, $3)")
                .bind(id).bind(decision).bind(slate).execute(&mut *tx).await?;
            if slate.is_none() {
                repeat(&mut tx, id).await?;
            }
            slate
        };

        if let Some(slate) = winner {
            let today: NaiveDate = sqlx::query_scalar(
                "SELECT (clock_timestamp() AT TIME ZONE 'America/Sao_Paulo')::date",
            )
            .fetch_one(&mut *tx)
            .await?;
            if election
                .takeover_date
                .is_some_and(|scheduled| today >= scheduled)
            {
                use sqlx::Acquire;
                let mut installation = tx.begin().await?;
                match install(&mut installation, &election, slate, today).await {
                    Ok(()) => installation.commit().await?,
                    Err(error) => {
                        installation.rollback().await?;
                        tracing::error!(%id, %error, "A gestão eleita ainda não pôde assumir");
                    }
                }
            }
        }
        tx.commit().await?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl ElectionCycleRepository for PgDatabase {
    async fn cast_identified(
        &self,
        election: Uuid,
        actor: SetupActor,
        slate: Option<Uuid>,
    ) -> Result<(), BoardError> {
        let SetupActor {
            institution,
            account,
        } = actor;
        let mut tx = self.pool.begin().await?;
        let row: Option<(String, bool, bool)> = sqlx::query_as(
            "SELECT e.status, clock_timestamp() >= e.starts_at, clock_timestamp() < e.ends_at
             FROM election e JOIN academic_center c ON c.id = e.academic_center_id
             WHERE e.election_id = $1 AND c.institution_id = $2 AND c.status = 'active'
               AND e.modality = 'identified' FOR UPDATE OF e",
        )
        .bind(election)
        .bind(institution)
        .fetch_optional(&mut *tx)
        .await?;
        let Some((status, started, before_end)) = row else {
            return Err(BoardError::NotFound);
        };
        if status == "cancelled" {
            return Err(BoardError::Cancelled);
        }
        if !before_end {
            return Err(BoardError::VotingEnded);
        }
        if status != "published" || !started {
            return Err(BoardError::VotingNotStarted);
        }
        let eligible = sqlx::query_scalar::<_, Uuid>(
            "SELECT v.user_id FROM institutional_verification v
             JOIN election e ON e.election_id = $1
             JOIN academic_center c ON c.id = e.academic_center_id
             JOIN institution i ON i.id = c.institution_id
             JOIN app_user u ON u.id = v.user_id
             WHERE v.user_id = $2 AND v.institution_id = i.id AND u.status = 'active'
               AND i.status = 'active' AND v.student_membership_confirmed
               AND v.microsoft_tenant_id = i.microsoft_tenant_id
               AND v.microsoft_student_group_id = i.microsoft_student_group_id
               AND v.checked_at <= clock_timestamp() AND v.expires_at > clock_timestamp()
               AND EXISTS (SELECT 1 FROM academic_center_course cc WHERE cc.academic_center_id = c.id
                   AND lower(btrim(cc.course_name)) = lower(btrim(v.course_name)))
             FOR SHARE OF v, u",
        ).bind(election).bind(account).fetch_optional(&mut *tx).await?;
        if eligible.is_none() {
            return Err(BoardError::NotEligible);
        }
        let valid = slate.is_none() || sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM election_authority WHERE election_id = $1 AND slate_id = $2)",
        ).bind(election).bind(slate).fetch_one(&mut *tx).await?;
        if !valid {
            return Err(BoardError::InvalidEvidence("chapa de outra eleição".into()));
        }
        let count = sqlx::query(
            "WITH vote_time AS (SELECT clock_timestamp() AS cast_at)
             INSERT INTO election_identified_vote (election_id, account_id, slate_id, cast_at)
             SELECT election_id, $2, $3, cast_at
             FROM election CROSS JOIN vote_time
             WHERE election_id = $1 AND cast_at < ends_at
             ON CONFLICT DO NOTHING",
        )
        .bind(election)
        .bind(account)
        .bind(slate)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if count == 0 {
            let ended: bool = sqlx::query_scalar(
                "SELECT clock_timestamp() >= ends_at FROM election WHERE election_id = $1",
            )
            .bind(election)
            .fetch_one(&mut *tx)
            .await?;
            return Err(if ended {
                BoardError::VotingEnded
            } else {
                BoardError::AlreadyParticipated
            });
        }
        tx.commit().await?;
        Ok(())
    }

    async fn read_mandate_duration(
        &self,
        center: Uuid,
        institution: Uuid,
    ) -> Result<Option<i32>, BoardError> {
        sqlx::query_scalar(
            "SELECT mandate_duration_months FROM academic_center
             WHERE id = $1 AND institution_id = $2 AND status = 'active'",
        )
        .bind(center)
        .bind(institution)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(BoardError::NotFound)
    }

    async fn write_mandate_duration(
        &self,
        center: Uuid,
        institution: Uuid,
        months: i32,
    ) -> Result<(), BoardError> {
        let changed = sqlx::query(
            "UPDATE academic_center SET mandate_duration_months = $3
             WHERE id = $1 AND institution_id = $2 AND status = 'active'",
        )
        .bind(center)
        .bind(institution)
        .bind(months)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if changed == 0 {
            return Err(BoardError::NotFound);
        }
        Ok(())
    }

    async fn authority_tasks(&self, actor: SetupActor) -> Result<Vec<AuthorityTask>, BoardError> {
        let SetupActor {
            account,
            institution,
        } = actor;
        let rows = sqlx::query_as(
            "SELECT e.election_id, b.manifest_hash
             FROM election_authority a JOIN election e USING (election_id)
             JOIN academic_center c ON c.id = e.academic_center_id
             LEFT JOIN election_board b USING (election_id)
             WHERE a.account_id = $1 AND c.institution_id = $2 AND c.status = 'active'
               AND e.modality = 'confidential' AND e.takeover_date IS NOT NULL
               AND ((e.status = 'preparing' AND e.starts_at > clock_timestamp() AND a.credential IS NULL)
                 OR (e.status = 'closed' AND b.manifest_hash IS NOT NULL AND NOT EXISTS (
                    SELECT 1 FROM election_decryption_share s
                    WHERE s.election_id = e.election_id AND s.authority_id = a.authority_id)))
             ORDER BY e.ends_at, e.election_id LIMIT 30",
        ).bind(account).bind(institution).fetch_all(&self.pool).await?;

        Ok(rows
            .into_iter()
            .map(|(id, manifest_hash)| AuthorityTask { id, manifest_hash })
            .collect())
    }

    async fn cycle_details(
        &self,
        id: Uuid,
        actor: SetupActor,
        after: i64,
    ) -> Result<CycleDetails, BoardError> {
        let SetupActor {
            account,
            institution,
        } = actor;
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await?;
        let election: ElectionRow = sqlx::query_as(&format!(
            "SELECT {ROW_FIELDS} FROM election e LEFT JOIN election_board b USING (election_id)
             JOIN academic_center c ON c.id = e.academic_center_id
             WHERE e.election_id = $1 AND c.institution_id = $2 AND c.status = 'active'"
        ))
        .bind(id)
        .bind(institution)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(BoardError::NotFound)?;
        let authority: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM election_authority
            WHERE election_id = $1 AND account_id = $2)",
        )
        .bind(id)
        .bind(account)
        .fetch_one(&mut *tx)
        .await?;
        let participated: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM election_identified_vote
            WHERE election_id = $1 AND account_id = $2)",
        )
        .bind(id)
        .bind(account)
        .fetch_one(&mut *tx)
        .await?;
        let slates: Vec<(Uuid, String)> = sqlx::query_as(
            "SELECT slate_id, slate_name
            FROM election_authority WHERE election_id = $1 AND role = 'slate' ORDER BY position",
        )
        .bind(id)
        .fetch_all(&mut *tx)
        .await?;

        let outcome: Option<(String, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
            "SELECT decision, slate_id, mandate_id FROM election_outcome WHERE election_id = $1",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
        let next: Option<Uuid> =
            sqlx::query_scalar("SELECT election_id FROM election WHERE previous_election_id = $1")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;
        let now: DateTime<Utc> = sqlx::query_scalar("SELECT clock_timestamp()")
            .fetch_one(&mut *tx)
            .await?;
        let ended = now >= election.ends_at && election.status != "preparing";
        let tally_status: Option<String> =
            sqlx::query_scalar("SELECT status FROM election_tally_result WHERE election_id = $1")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;
        let totals = if election.status == "closed" {
            counts(&mut tx, &election).await?
        } else {
            None
        };
        let rows = if election.modality == "identified" {
            let rows = if ended {
                sqlx::query_as(
                    "SELECT account_id, slate_id, cast_at FROM election_identified_vote
                     WHERE election_id = $1 ORDER BY cast_at, account_id OFFSET $2 LIMIT 50",
                )
                .bind(id)
                .bind(after)
                .fetch_all(&mut *tx)
                .await?
            } else {
                Vec::new()
            };
            VoteRows::Identified(
                rows.into_iter()
                    .map(|(account_id, slate_id, cast_at)| IdentifiedVote {
                        account_id,
                        slate_id,
                        cast_at,
                    })
                    .collect(),
            )
        } else if ended {
            let rows = sqlx::query_scalar(
                "SELECT signed_entry FROM election_vote WHERE election_id = $1 AND entry_index > $2
                 ORDER BY entry_index LIMIT 50",
            )
            .bind(id)
            .bind(after)
            .fetch_all(&mut *tx)
            .await?;
            VoteRows::Confidential(rows)
        } else {
            VoteRows::Confidential(Vec::new())
        };
        tx.commit().await?;

        Ok(CycleDetails {
            modality: election.modality,
            opened: election.status == "published" && now >= election.starts_at && !ended,
            status: election.status,
            ended,
            tally_status,
            manifest_hash: election.manifest_hash,
            authority,
            participated,
            takeover_date: election.takeover_date,
            automated: election.registration_opens.is_some(),
            slates: slates
                .into_iter()
                .map(|(id, name)| ListedSlate { id, name })
                .collect(),
            outcome: outcome.map(|(decision, slate_id, mandate_id)| ElectionOutcome {
                decision,
                slate_id,
                mandate_id,
            }),
            totals: totals.map(|counts| {
                counts
                    .into_iter()
                    .map(|(slate_id, count)| VoteCount { slate_id, count })
                    .collect()
            }),
            next_election_id: next,
            rows,
        })
    }
}

async fn counts(
    connection: &mut PgConnection,
    election: &ElectionRow,
) -> Result<Option<Vec<(Uuid, u64)>>, BoardError> {
    if election.modality == "identified" {
        let counts: Vec<(Option<Uuid>, i64)> = sqlx::query_as(
            "SELECT slate_id, count(*) FROM election_identified_vote WHERE election_id = $1 GROUP BY slate_id",
        ).bind(election.election_id).fetch_all(connection).await?;
        return Ok(Some(
            counts
                .into_iter()
                .map(|(id, count)| (id.unwrap_or_default(), count as u64))
                .collect(),
        ));
    }
    let result: Option<Value> = sqlx::query_scalar(
        "SELECT result #> '{payload,counts}' FROM election_tally_result WHERE election_id = $1 AND status = 'valid'",
    ).bind(election.election_id).fetch_optional(connection).await?;
    let Some(result) = result else {
        return Ok(None);
    };
    let counts = result
        .as_array()
        .ok_or_else(invalid)?
        .iter()
        .map(|row| {
            let id = row["optionId"]
                .as_str()
                .and_then(|s| Uuid::parse_str(s).ok())
                .ok_or_else(invalid)?;
            let count = row["count"].as_u64().ok_or_else(invalid)?;
            Ok((id, count))
        })
        .collect::<Result<Vec<_>, BoardError>>()?;
    Ok(Some(counts))
}

async fn repeat(connection: &mut PgConnection, previous: Uuid) -> Result<(), BoardError> {
    let next: Uuid = sqlx::query_scalar(
        "WITH clock AS (SELECT date_trunc('second', clock_timestamp()) AS now),
         calendar AS (
             SELECT e.*, clock.now, clock.now + (starts_at - registrations_opened_at) AS new_start
             FROM election e CROSS JOIN clock WHERE election_id = $1
         )
         INSERT INTO election (election_id, academic_center_id, starts_at, ends_at, modality, previous_election_id,
                               registrations_opened_at, takeover_date, mandate_duration_months, requires_voter_registration)
         SELECT gen_random_uuid(), academic_center_id, new_start, new_start + (ends_at - starts_at), modality, election_id,
                now, ((new_start + (ends_at - starts_at)) AT TIME ZONE 'America/Sao_Paulo')::date
                    + GREATEST(takeover_date - (ends_at AT TIME ZONE 'America/Sao_Paulo')::date, 0),
                mandate_duration_months, requires_voter_registration
         FROM calendar RETURNING election_id",
    ).bind(previous).fetch_one(&mut *connection).await?;
    sqlx::query(
        "INSERT INTO election_authority (election_id, authority_id, account_id, role)
                 SELECT $2, $2, account_id, 'commission' FROM election_authority
                 WHERE election_id = $1 AND role = 'commission'",
    )
    .bind(previous)
    .bind(next)
    .execute(connection)
    .await?;
    Ok(())
}

async fn install(
    connection: &mut PgConnection,
    election: &ElectionRow,
    slate: Uuid,
    today: NaiveDate,
) -> Result<(), BoardError> {
    let id = election.election_id;
    let (name, commission): (String, Uuid) = sqlx::query_as(
        "SELECT s.slate_name, c.account_id FROM election_authority s
         JOIN election_authority c ON c.election_id = s.election_id AND c.role = 'commission'
         WHERE s.election_id = $1 AND s.slate_id = $2",
    )
    .bind(id)
    .bind(slate)
    .fetch_one(&mut *connection)
    .await?;
    let assignments: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT account_id, role_id FROM election_slate_member WHERE election_id = $1 AND slate_id = $2",
    ).bind(id).bind(slate).fetch_all(&mut *connection).await?;
    if assignments.is_empty() {
        return Err(invalid());
    }
    let assignments: Vec<_> = assignments
        .into_iter()
        .map(|(account, role)| ManagementAssignment {
            account_id: account.into(),
            role_id: role.into(),
        })
        .collect();
    let duration = election.mandate_duration_months.ok_or_else(invalid)?;
    let end = today
        .checked_add_months(Months::new(duration as u32))
        .ok_or_else(invalid)?;
    let mandate = Mandate::new(
        election.academic_center_id,
        commission,
        Some(&name),
        today,
        end,
    )
    .map_err(|error| BoardError::Storage(Box::new(error)))?;
    PgDatabase::install_elected_mandate(connection, &mandate, &assignments)
        .await
        .map_err(|error| BoardError::Storage(Box::new(error)))?;
    sqlx::query("UPDATE election_outcome SET mandate_id = $2 WHERE election_id = $1")
        .bind(id)
        .bind(mandate.id())
        .execute(connection)
        .await?;
    Ok(())
}
