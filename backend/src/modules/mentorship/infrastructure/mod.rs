//! Camada de persistência do módulo de apadrinhamento.
//!
//! [`repository`] implementa o repositório de programas sobre PostgreSQL, com
//! leitura sob `FOR UPDATE` para alterações. [`authorization`] concentra a regra
//! provisória de permissão (criador do programa ou do CA), que não é RBAC e é
//! substituível pela porta `MentorshipAuthorization`. [`course_lookup`] resolve o
//! curso do veterano e os cursos do CA (`institutional_verification` e
//! `academic_center_course`) atrás da porta `ParticipantCourseLookup`, até
//! existir `academic_enrollment`.

pub mod authorization;
pub mod course_lookup;
pub mod repository;

pub use authorization::ProvisionalMentorshipAuthorization;
pub use course_lookup::VerifiedCourseLookup;
pub use repository::PgProgramTransaction;
