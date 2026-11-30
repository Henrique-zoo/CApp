//! Comandos de inscrição e saída de participantes (§ 9.1).
//!
//! São dados de entrada tipados, sem HTTP. `actor` é o usuário autenticado e
//! `now` o instante da operação, informado pelo chamador para que o serviço não
//! dependa do relógio.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::mentorship::domain::MentorshipParticipantRole;

/// Inscreve o próprio ator em um programa aberto.
///
/// O papel é declarado pelo usuário; o serviço só valida a elegibilidade.
#[derive(Debug, Clone, Copy)]
pub struct EnrollParticipant {
    /// Usuário que se inscreve.
    pub actor: Uuid,
    /// Programa de destino.
    pub program_id: Uuid,
    /// Papel declarado: veterano (padrinho) ou calouro (afilhado).
    pub role: MentorshipParticipantRole,
    /// Instante da inscrição, conferido contra a vigência do programa.
    pub now: DateTime<Utc>,
}

/// Retira o próprio ator do programa. A inscrição vira histórico.
#[derive(Debug, Clone, Copy)]
pub struct LeaveProgram {
    /// Usuário que sai.
    pub actor: Uuid,
    /// Programa que o usuário deixa.
    pub program_id: Uuid,
    /// Instante da saída, gravado em `left_at`.
    pub now: DateTime<Utc>,
}

/// Retira um participante do programa; restrito a quem pode gerir o apadrinhamento.
#[derive(Debug, Clone, Copy)]
pub struct RemoveParticipant {
    /// Gestor que remove.
    pub actor: Uuid,
    /// Programa do participante.
    pub program_id: Uuid,
    /// Inscrição a encerrar.
    pub participant_id: Uuid,
    /// Instante da remoção, gravado em `left_at`.
    pub now: DateTime<Utc>,
}
