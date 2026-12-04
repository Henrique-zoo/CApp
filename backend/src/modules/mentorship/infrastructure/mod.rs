//! Camada de persistência do módulo de apadrinhamento.
//!
//! [`repository`] implementa o repositório de programas sobre PostgreSQL, com
//! leitura sob `FOR UPDATE` para alterações. [`participant_repository`] grava as
//! inscrições sob `FOR SHARE` do programa (serializa contra a reconfiguração,
//! não entre inscrições) e lista os programas abertos. [`authorization`] concentra a regra
//! provisória de permissão (criador do programa ou do CA), que não é RBAC e é
//! substituível pela porta `MentorshipAuthorization`. [`course_lookup`] resolve o
//! curso do veterano e os cursos do CA (`institutional_verification` e
//! `academic_center_course`) atrás da porta `ParticipantCourseLookup`, e
//! materializa o vínculo em `academic_enrollment` (mínima, com `course_name`).
//! [`pairing_repository`] grava os vínculos de padrinho e afilhado sob `FOR SHARE`
//! do programa e traduz as recusas do banco (par vigente repetido e gatilho de
//! capacidade) em motivos de recusa do pareamento.

pub mod authorization;
pub mod course_lookup;
pub mod pairing_repository;
pub mod participant_repository;
pub mod repository;

pub use authorization::ProvisionalMentorshipAuthorization;
pub use course_lookup::VerifiedCourseLookup;
pub use pairing_repository::PgPairingTransaction;
pub use participant_repository::PgEnrollmentTransaction;
pub use repository::PgProgramTransaction;
