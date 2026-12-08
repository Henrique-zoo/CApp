//! Persistência das consultas estudantis, suas opções e seus votos.
//!
//! Os adaptadores convertem os registros para o domínio e implementam leitura,
//! votação e encerramento no PostgreSQL ou em memória para testes.

use std::{
    collections::HashMap,
    str::FromStr,
    sync::{Arc, RwLock},
};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    infrastructure::database::PgDatabase,
    modules::ca::{
        application::ports::{PollRepository, PollRepositoryError},
        domain::entities::{PollOption, PollStatus, PollVote, StudentPoll},
    },
};

/// Estrutura de mapeamento relacional (Row) da tabela `student_poll`.
#[derive(Debug, sqlx::FromRow)]
pub struct StudentPollRow {
    /// Identificador único da consulta.
    pub id: Uuid,
    /// Identificador do Centro Acadêmico.
    pub academic_center_id: Uuid,
    /// Identificador do gestor criador da consulta.
    pub created_by_id: Uuid,
    /// Título da consulta.
    pub title: String,
    /// Descrição ou proposta.
    pub description: String,
    /// Público-alvo / critério de elegibilidade.
    pub target_audience: String,
    /// Modalidade de votação ('identified' ou 'secret').
    pub vote_modality: String,
    /// Público opcional da discussão da consulta.
    pub discussion_audience: Option<String>,
    /// Público de acesso à proposta.
    pub access_audience: String,
    /// Público da apuração.
    pub results_audience: String,
    /// Início do período de votação.
    pub starts_at: DateTime<Utc>,
    /// Término do período de votação (opcional).
    pub ends_at: Option<DateTime<Utc>>,
    /// Status ('open' ou 'closed').
    pub status: String,
    /// Instante de criação.
    pub created_at: DateTime<Utc>,
    /// Instante de atualização.
    pub updated_at: DateTime<Utc>,
    /// Instante de encerramento manual (se houver).
    pub closed_at: Option<DateTime<Utc>>,
    /// Gestor que encerrou a consulta (se houver).
    pub closed_by_id: Option<Uuid>,
}
/// Estrutura de mapeamento relacional (Row) da tabela `student_poll_option`.
#[derive(Debug, sqlx::FromRow)]
pub struct PollOptionRow {
    /// Identificador da opção.
    pub id: Uuid,
    /// Identificador da consulta.
    pub poll_id: Uuid,
    /// Título da opção.
    pub title: String,
    /// Ordem de apresentação.
    pub option_order: i32,
    /// Instante de criação.
    pub created_at: DateTime<Utc>,
}
impl PollOptionRow {
    /// Converte a linha SQL na entidade [`PollOption`].
    pub fn into_entity(self) -> Result<PollOption, PollRepositoryError> {
        PollOption::reconstitute(
            self.id,
            self.poll_id,
            self.title,
            self.option_order,
            self.created_at,
        )
        .map_err(|e| PollRepositoryError::Internal(e.to_string()))
    }
}
/// Estrutura de mapeamento relacional (Row) da tabela `student_poll_vote`.
#[derive(Debug, sqlx::FromRow)]
pub struct PollVoteRow {
    /// Identificador do voto.
    pub id: Uuid,
    /// Identificador da consulta.
    pub poll_id: Uuid,
    /// Identificador da opção votada.
    pub option_id: Uuid,
    /// Identificador do estudante votante.
    pub user_id: Uuid,
    /// Instante do voto.
    pub voted_at: DateTime<Utc>,
}
impl PollVoteRow {
    /// Converte a linha SQL na entidade [`PollVote`].
    pub fn into_entity(self) -> PollVote {
        PollVote::reconstitute(
            self.id,
            self.poll_id,
            self.option_id,
            self.user_id,
            self.voted_at,
        )
    }
}
#[async_trait]
impl PollRepository for PgDatabase {
    async fn save(&self, poll: &StudentPoll) -> Result<(), PollRepositoryError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        sqlx::query(
            "INSERT INTO student_poll (
                id, academic_center_id, created_by_id, title, description,
                target_audience, vote_modality, starts_at, ends_at, status,
                created_at, updated_at, closed_at, closed_by_id, discussion_audience,
                access_audience, results_audience
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)",
        )
        .bind(poll.id())
        .bind(poll.academic_center_id())
        .bind(poll.created_by_id())
        .bind(poll.title())
        .bind(poll.description().unwrap_or(""))
        .bind(poll.target_audience())
        .bind(poll.vote_modality())
        .bind(poll.starts_at())
        .bind(poll.ends_at())
        .bind(poll.status().to_string())
        .bind(poll.created_at())
        .bind(poll.updated_at())
        .bind(poll.closed_at())
        .bind(poll.closed_by_id())
        .bind(poll.discussion_audience())
        .bind(poll.access_audience())
        .bind(poll.results_audience())
        .execute(&mut *tx)
        .await
        .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        for opt in poll.options() {
            sqlx::query(
                "INSERT INTO student_poll_option (id, poll_id, title, option_order, created_at) \
                 VALUES ($1, $2, $3, $4, $5)",
            )
            .bind(opt.id())
            .bind(opt.poll_id())
            .bind(opt.title())
            .bind(opt.order())
            .bind(opt.created_at())
            .execute(&mut *tx)
            .await
            .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;
        }

        tx.commit()
            .await
            .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<StudentPoll>, PollRepositoryError> {
        let poll_row: Option<StudentPollRow> = sqlx::query_as(
            "SELECT id, academic_center_id, created_by_id, title, description,
                    target_audience, vote_modality, starts_at, ends_at, status,
                    created_at, updated_at, closed_at, closed_by_id, discussion_audience,
                    access_audience, results_audience
             FROM student_poll WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        let poll_row = match poll_row {
            Some(row) => row,
            None => return Ok(None),
        };

        let option_rows: Vec<PollOptionRow> = sqlx::query_as(
            "SELECT id, poll_id, title, option_order, created_at \
             FROM student_poll_option WHERE poll_id = $1 ORDER BY option_order ASC",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        let mut options = Vec::with_capacity(option_rows.len());
        for row in option_rows {
            options.push(row.into_entity()?);
        }

        let status = PollStatus::from_str(&poll_row.status)
            .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        let description = if poll_row.description.is_empty() {
            None
        } else {
            Some(poll_row.description)
        };

        let entity = StudentPoll::reconstitute(
            poll_row.id,
            poll_row.academic_center_id,
            poll_row.created_by_id,
            poll_row.title,
            description,
            poll_row.target_audience,
            poll_row.vote_modality,
            poll_row.starts_at,
            poll_row.ends_at,
            status,
            poll_row.created_at,
            poll_row.updated_at,
            poll_row.closed_at,
            poll_row.closed_by_id,
            options,
        )
        .map_err(|e| PollRepositoryError::Internal(e.to_string()))?
        .with_discussion_audience(poll_row.discussion_audience)
        .with_view_audiences(poll_row.access_audience, poll_row.results_audience);

        Ok(Some(entity))
    }

    async fn find_all_by_ca_id(
        &self,
        ca_id: Uuid,
    ) -> Result<Vec<StudentPoll>, PollRepositoryError> {
        let poll_rows: Vec<StudentPollRow> = sqlx::query_as(
            "SELECT id, academic_center_id, created_by_id, title, description,
                    target_audience, vote_modality, starts_at, ends_at, status,
                    created_at, updated_at, closed_at, closed_by_id, discussion_audience,
                    access_audience, results_audience
             FROM student_poll WHERE academic_center_id = $1 ORDER BY created_at DESC",
        )
        .bind(ca_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        let mut polls = Vec::with_capacity(poll_rows.len());

        for poll_row in poll_rows {
            let option_rows: Vec<PollOptionRow> = sqlx::query_as(
                "SELECT id, poll_id, title, option_order, created_at \
                 FROM student_poll_option WHERE poll_id = $1 ORDER BY option_order ASC",
            )
            .bind(poll_row.id)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

            let mut options = Vec::with_capacity(option_rows.len());
            for row in option_rows {
                options.push(row.into_entity()?);
            }

            let status = PollStatus::from_str(&poll_row.status)
                .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

            let description = if poll_row.description.is_empty() {
                None
            } else {
                Some(poll_row.description)
            };

            let entity = StudentPoll::reconstitute(
                poll_row.id,
                poll_row.academic_center_id,
                poll_row.created_by_id,
                poll_row.title,
                description,
                poll_row.target_audience,
                poll_row.vote_modality,
                poll_row.starts_at,
                poll_row.ends_at,
                status,
                poll_row.created_at,
                poll_row.updated_at,
                poll_row.closed_at,
                poll_row.closed_by_id,
                options,
            )
            .map_err(|e| PollRepositoryError::Internal(e.to_string()))?
            .with_discussion_audience(poll_row.discussion_audience)
            .with_view_audiences(poll_row.access_audience, poll_row.results_audience);

            polls.push(entity);
        }

        Ok(polls)
    }

    async fn save_vote(&self, vote: &PollVote) -> Result<(), PollRepositoryError> {
        let result = sqlx::query_scalar::<_, bool>(
            "WITH target AS MATERIALIZED (
                 SELECT p.id, p.vote_modality FROM student_poll p
                 JOIN student_poll_option o ON o.poll_id = p.id AND o.id = $3
                 WHERE p.id = $2 AND p.status = 'open'
                   AND p.starts_at <= $5 AND (p.ends_at IS NULL OR p.ends_at > $5)
                 FOR UPDATE OF p
             ), identified AS (
                 INSERT INTO student_poll_vote (id, poll_id, option_id, user_id, voted_at)
                 SELECT $1, id, $3, $4, $5 FROM target WHERE vote_modality = 'identified'
                 RETURNING id
             ), participation AS (
                 INSERT INTO student_poll_secret_participation (poll_id, user_id)
                 SELECT id, $4 FROM target WHERE vote_modality = 'secret' RETURNING poll_id
             ), tally AS (
                 INSERT INTO student_poll_secret_count (option_id, votes)
                 SELECT $3, 1 FROM participation
                 ON CONFLICT (option_id) DO UPDATE SET votes = student_poll_secret_count.votes + 1
                 RETURNING option_id
             )
             SELECT EXISTS(SELECT 1 FROM identified) OR EXISTS(SELECT 1 FROM tally)",
        )
        .bind(vote.id())
        .bind(vote.poll_id())
        .bind(vote.option_id())
        .bind(vote.user_id())
        .bind(vote.voted_at())
        .fetch_one(&self.pool)
        .await;

        match result {
            Ok(false) => Err(PollRepositoryError::Closed),
            Ok(true) => Ok(()),
            Err(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => {
                Err(PollRepositoryError::DuplicateVote {
                    poll_id: vote.poll_id(),
                    user_id: vote.user_id(),
                })
            }
            Err(e) => Err(PollRepositoryError::Internal(e.to_string())),
        }
    }

    async fn has_user_voted(
        &self,
        poll_id: Uuid,
        user_id: Uuid,
    ) -> Result<bool, PollRepositoryError> {
        let exists: Option<bool> = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM student_poll_vote WHERE poll_id = $1 AND user_id = $2)
                 OR EXISTS(SELECT 1 FROM student_poll_secret_participation WHERE poll_id = $1 AND user_id = $2)",
        )
        .bind(poll_id)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        Ok(exists.unwrap_or(false))
    }

    async fn count_votes_by_option(
        &self,
        poll_id: Uuid,
    ) -> Result<HashMap<Uuid, i64>, PollRepositoryError> {
        let rows: Vec<(Uuid, i64)> = sqlx::query_as(
            "SELECT option_id, SUM(votes)::bigint FROM (
                 SELECT option_id, COUNT(*)::bigint AS votes
                 FROM student_poll_vote WHERE poll_id = $1 GROUP BY option_id
                 UNION ALL
                 SELECT count.option_id, count.votes FROM student_poll_secret_count count
                 JOIN student_poll_option option ON option.id = count.option_id WHERE option.poll_id = $1
             ) counts GROUP BY option_id",
        )
        .bind(poll_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        let mut counts = HashMap::new();
        for (option_id, count) in rows {
            counts.insert(option_id, count);
        }

        Ok(counts)
    }

    async fn find_votes_by_poll_id(
        &self,
        poll_id: Uuid,
    ) -> Result<Vec<PollVote>, PollRepositoryError> {
        let rows: Vec<PollVoteRow> = sqlx::query_as(
            "SELECT id, poll_id, option_id, user_id, voted_at \
             FROM student_poll_vote WHERE poll_id = $1 AND EXISTS (
                 SELECT 1 FROM student_poll p WHERE p.id = $1 AND p.vote_modality = 'identified'
             ) ORDER BY voted_at ASC",
        )
        .bind(poll_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        Ok(rows.into_iter().map(|r| r.into_entity()).collect())
    }

    async fn close_poll(
        &self,
        poll_id: Uuid,
        closed_by_id: Uuid,
        closed_at: DateTime<Utc>,
    ) -> Result<StudentPoll, PollRepositoryError> {
        let update = sqlx::query(
            "UPDATE student_poll SET status = 'closed', closed_at = GREATEST(created_at, $2), closed_by_id = $3, updated_at = GREATEST(created_at, $2) \
             WHERE id = $1 AND status = 'open'",
        )
        .bind(poll_id)
        .bind(closed_at)
        .bind(closed_by_id)
        .execute(&self.pool)
        .await
        .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        if update.rows_affected() == 0 {
            return Err(PollRepositoryError::Closed);
        }

        PollRepository::find_by_id(self, poll_id)
            .await?
            .ok_or_else(|| PollRepositoryError::NotFound(poll_id.to_string()))
    }
}
/// Adaptador em memória para Consultas e Enquetes Estudantis.
#[derive(Debug, Default, Clone)]
pub struct InMemoryPollRepository {
    polls: Arc<RwLock<HashMap<Uuid, StudentPoll>>>,
    votes: Arc<RwLock<Vec<PollVote>>>,
}
impl InMemoryPollRepository {
    /// Cria um novo repositório de enquetes em memória.
    pub fn new() -> Self {
        Self::default()
    }
}
#[async_trait]
impl PollRepository for InMemoryPollRepository {
    async fn save(&self, poll: &StudentPoll) -> Result<(), PollRepositoryError> {
        let mut polls = self.polls.write().unwrap();
        polls.insert(poll.id(), poll.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<StudentPoll>, PollRepositoryError> {
        let polls = self.polls.read().unwrap();
        Ok(polls.get(&id).cloned())
    }

    async fn find_all_by_ca_id(
        &self,
        ca_id: Uuid,
    ) -> Result<Vec<StudentPoll>, PollRepositoryError> {
        let polls = self.polls.read().unwrap();
        let mut list: Vec<StudentPoll> = polls
            .values()
            .filter(|p| p.academic_center_id() == ca_id)
            .cloned()
            .collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.created_at()));
        Ok(list)
    }

    async fn save_vote(&self, vote: &PollVote) -> Result<(), PollRepositoryError> {
        let mut votes = self.votes.write().unwrap();
        if votes
            .iter()
            .any(|v| v.poll_id() == vote.poll_id() && v.user_id() == vote.user_id())
        {
            return Err(PollRepositoryError::DuplicateVote {
                poll_id: vote.poll_id(),
                user_id: vote.user_id(),
            });
        }
        votes.push(vote.clone());
        Ok(())
    }

    async fn has_user_voted(
        &self,
        poll_id: Uuid,
        user_id: Uuid,
    ) -> Result<bool, PollRepositoryError> {
        let votes = self.votes.read().unwrap();
        Ok(votes
            .iter()
            .any(|v| v.poll_id() == poll_id && v.user_id() == user_id))
    }

    async fn count_votes_by_option(
        &self,
        poll_id: Uuid,
    ) -> Result<HashMap<Uuid, i64>, PollRepositoryError> {
        let votes = self.votes.read().unwrap();
        let mut map = HashMap::new();
        for vote in votes.iter().filter(|v| v.poll_id() == poll_id) {
            *map.entry(vote.option_id()).or_insert(0) += 1;
        }
        Ok(map)
    }

    async fn find_votes_by_poll_id(
        &self,
        poll_id: Uuid,
    ) -> Result<Vec<PollVote>, PollRepositoryError> {
        let votes = self.votes.read().unwrap();
        Ok(votes
            .iter()
            .filter(|v| v.poll_id() == poll_id)
            .cloned()
            .collect())
    }

    async fn close_poll(
        &self,
        poll_id: Uuid,
        closed_by_id: Uuid,
        closed_at: DateTime<Utc>,
    ) -> Result<StudentPoll, PollRepositoryError> {
        let mut polls = self.polls.write().unwrap();
        let poll = polls
            .get_mut(&poll_id)
            .ok_or_else(|| PollRepositoryError::NotFound(poll_id.to_string()))?;

        poll.close(closed_by_id, closed_at)
            .map_err(|e| PollRepositoryError::Internal(e.to_string()))?;

        Ok(poll.clone())
    }
}
