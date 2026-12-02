//! Consultas sobre participantes e programas abertos à inscrição (§ 9.1).

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::mentorship::domain::{MentorshipParticipantRole, MentorshipParticipantStatus};

/// Lê a própria inscrição do ator em um programa.
#[derive(Debug, Clone, Copy)]
pub struct GetOwnParticipation {
    /// Usuário que consulta.
    pub actor: Uuid,
    /// Programa consultado.
    pub program_id: Uuid,
}

/// Lista os participantes de um programa, com filtros opcionais.
///
/// Restrita a quem pode gerir o apadrinhamento.
#[derive(Debug, Clone, Copy)]
pub struct ListParticipants {
    /// Gestor que consulta.
    pub actor: Uuid,
    /// Programa consultado.
    pub program_id: Uuid,
    /// Mantém só o papel informado.
    pub role: Option<MentorshipParticipantRole>,
    /// Mantém só a situação informada.
    pub status: Option<MentorshipParticipantStatus>,
}

/// Lista os programas do CA que aceitam inscrição agora.
///
/// Restrita a quem tem curso verificado na instituição do CA.
#[derive(Debug, Clone, Copy)]
pub struct ListOpenPrograms {
    /// Usuário que consulta.
    pub actor: Uuid,
    /// CA dono dos programas.
    pub ca_id: Uuid,
    /// Instante de referência da vigência (aberto e dentro das datas).
    pub now: DateTime<Utc>,
}
