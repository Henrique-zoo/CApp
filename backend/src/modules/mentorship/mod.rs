//! Módulo de apadrinhamento e formação de vínculos.
//!
//! O domínio modela o programa ([`MentorshipProgram`](domain::entities::MentorshipProgram)),
//! a inscrição ([`MentorshipParticipant`](domain::entities::MentorshipParticipant)),
//! o critério ([`MatchingCriterion`](domain::entities::MatchingCriterion)),
//! o segredo cifrado ([`MatchingSecret`](domain::entities::MatchingSecret)),
//! a execução ([`MatchingRun`](domain::entities::MatchingRun)),
//! a sugestão ([`MatchingSuggestion`](domain::entities::MatchingSuggestion))
//! e o vínculo ([`MentorshipMatch`](domain::entities::MentorshipMatch)).
//!
//! O esquema PostgreSQL (tipos, tabelas, restrições e gatilhos) é criado pela
//! migration `20261129120000_create_mentorship_tables.sql`. [`application`]
//! define os casos de uso de configuração do programa e suas portas;
//! [`infrastructure`] os implementa em PostgreSQL (repositório com
//! `SELECT ... FOR UPDATE` e autorização pelos cargos da gestão do CA). A camada
//! [`api`] expõe as rotas de configuração, abertura e encerramento do programa
//! e as de inscrição, saída e gerenciamento de participantes.

pub mod api;
pub mod application;
pub mod domain;
pub mod infrastructure;
