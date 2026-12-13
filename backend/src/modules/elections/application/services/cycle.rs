//! Decide o desfecho de uma apuração antes da posse ou da abertura de uma nova eleição.

use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::modules::elections::application::{
    board::BoardError, ports::ElectionCycleRepository, services::setup::SetupActor,
};

/// A fase atual e os resultados que o catálogo pode mostrar à conta autenticada.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CycleDetails {
    /// Modalidade escolhida pela comissão.
    pub modality: String,
    /// Estado persistido para a eleição.
    pub status: String,
    /// Se o período de votação vigente já começou e ainda aceita votos.
    pub opened: bool,
    /// Se a votação já terminou.
    pub ended: bool,
    /// Situação da apuração assinada quando há uma modalidade confidencial.
    pub tally_status: Option<String>,
    /// Referência do manifesto usado para montar a cédula confidencial.
    pub manifest_hash: Option<String>,
    /// Se a conta representa a comissão ou uma chapa.
    pub authority: bool,
    /// Se a conta já depositou um voto identificado.
    pub participated: bool,
    /// Data escolhida para iniciar o novo mandato.
    pub takeover_date: Option<NaiveDate>,
    /// Se o calendário define abertura, apuração e posse automáticas.
    pub automated: bool,
    /// Chapas participantes, em ordem de inscrição.
    pub slates: Vec<ListedSlate>,
    /// Desfecho da apuração e mandato decorrente, quando já criado.
    pub outcome: Option<ElectionOutcome>,
    /// Totais disponíveis depois de concluir a apuração.
    pub totals: Option<Vec<VoteCount>>,
    /// Eleição criada para repetir a disputa quando não há chapa vencedora.
    pub next_election_id: Option<Uuid>,
    /// Página do quadro, vazia enquanto a votação estiver aberta.
    pub rows: VoteRows,
}

/// Chapa disponível na cédula e nas telas de resultado.
#[derive(Serialize)]
pub struct ListedSlate {
    /// Identificador da chapa no registro eleitoral.
    pub id: Uuid,
    /// Nome informado na inscrição.
    pub name: String,
}

/// Resultado válido da disputa entre as chapas.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ElectionOutcome {
    /// Decisão registrada após a contagem, independentemente da data de posse.
    pub decision: String,
    /// Chapa vencedora, quando houve eleita.
    pub slate_id: Option<Uuid>,
    /// Mandato criado no CA após a posse.
    pub mandate_id: Option<Uuid>,
}

/// Total de votos de uma chapa ou da opção nula.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoteCount {
    /// UUID da chapa, ou o UUID nulo para a opção Nulo.
    pub slate_id: Uuid,
    /// Quantidade de votos na apuração.
    pub count: u64,
}

/// Cédulas do quadro conforme a modalidade eleita pela comissão.
#[derive(Serialize)]
#[serde(untagged)]
pub enum VoteRows {
    /// A conta e a escolha ficam visíveis depois do encerramento.
    Identified(Vec<IdentifiedVote>),
    /// A evidência preserva a assinatura do quadro e a escolha cifrada.
    Confidential(Vec<Value>),
}

/// Uma cédula aberta depois do encerramento de uma votação identificada.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdentifiedVote {
    /// Conta que depositou a cédula.
    pub account_id: Uuid,
    /// Chapa escolhida, quando o voto é válido.
    pub slate_id: Option<Uuid>,
    /// Momento de aceitação da cédula.
    pub cast_at: DateTime<Utc>,
}

/// Trabalho pendente de uma autoridade autenticada.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorityTask {
    /// Eleição em que a autoridade precisa atuar.
    pub id: Uuid,
    /// Referência para enviar a contribuição, ausente quando falta a credencial.
    pub manifest_hash: Option<String>,
}

/// Carrega a fase, as chapas, a apuração e uma página do quadro.
pub async fn details(
    repository: &impl ElectionCycleRepository,
    election: Uuid,
    actor: SetupActor,
    after: i64,
) -> Result<CycleDetails, BoardError> {
    if after < 0 {
        return Err(BoardError::InvalidArtifact("página do quadro"));
    }
    repository.cycle_details(election, actor, after).await
}

/// Registra a chapa escolhida. A ausência de chapa representa o voto nulo.
pub async fn vote(
    repository: &impl ElectionCycleRepository,
    election: Uuid,
    actor: SetupActor,
    slate: Option<Uuid>,
) -> Result<(), BoardError> {
    repository.cast_identified(election, actor, slate).await
}

/// Lista o trabalho que pode avançar a abertura ou a apuração para a conta.
pub async fn authority_tasks(
    repository: &impl ElectionCycleRepository,
    actor: SetupActor,
) -> Result<Vec<AuthorityTask>, BoardError> {
    repository.authority_tasks(actor).await
}

/// Busca a duração usada para configurar futuras eleições do CA.
pub async fn duration(
    repository: &impl ElectionCycleRepository,
    center: Uuid,
    institution: Uuid,
) -> Result<Option<i32>, BoardError> {
    repository.read_mandate_duration(center, institution).await
}

/// Valida a duração em meses antes que o repositório a associe ao CA.
pub async fn set_duration(
    repository: &impl ElectionCycleRepository,
    center: Uuid,
    institution: Uuid,
    months: i32,
) -> Result<(), BoardError> {
    if !(1..=120).contains(&months) {
        return Err(BoardError::InvalidArtifact("duração do mandato"));
    }
    repository
        .write_mandate_duration(center, institution, months)
        .await
}

/// Consequência de uma apuração válida.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A chapa obteve mais votos válidos do que todas as outras.
    Elected(Uuid),
    /// Duas ou mais chapas dividem a maior contagem.
    Tie,
    /// Nenhuma chapa recebeu voto, inclusive quando ninguém votou.
    NoValidVotes,
}

/// Considera o nulo na apuração pública e o exclui da disputa entre chapas.
pub fn decide(counts: impl IntoIterator<Item = (Uuid, u64)>) -> Outcome {
    let mut best = 0;
    let mut winner = None;
    for (slate, count) in counts {
        if slate.is_nil() || count == 0 {
            continue;
        }
        if count > best {
            best = count;
            winner = Some(slate);
        } else if count == best {
            winner = None;
        }
    }
    match (winner, best) {
        (Some(slate), _) => Outcome::Elected(slate),
        (None, 0) => Outcome::NoValidVotes,
        (None, _) => Outcome::Tie,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_top_slates_can_tie_and_null_does_not_win() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let c = Uuid::new_v4();
        assert_eq!(decide([(a, 2), (b, 2), (Uuid::nil(), 9)]), Outcome::Tie);
        assert_eq!(decide([(a, 2), (b, 2), (c, 3)]), Outcome::Elected(c));
        assert_eq!(decide([(a, 0), (Uuid::nil(), 9)]), Outcome::NoValidVotes);
        assert_eq!(decide([]), Outcome::NoValidVotes);
    }
}
