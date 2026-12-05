//! Publica falhas do catálogo e da criação de CAs no envelope HTTP comum.
//!
//! O código público indica quais problemas o cliente pode corrigir no formulário.
//! Falhas de persistência recebem a mensagem interna padronizada da API.

use axum::http::StatusCode;

use crate::{
    api::error::ApiError, modules::ca::application::error::AcademicCenterApplicationError,
};

impl From<AcademicCenterApplicationError> for ApiError {
    fn from(error: AcademicCenterApplicationError) -> Self {
        match error {
            AcademicCenterApplicationError::InvalidLimit => Self::new(
                StatusCode::BAD_REQUEST,
                "invalid_limit",
                "O limite da página está fora do intervalo aceito.",
                None,
            ),
            AcademicCenterApplicationError::InvalidPage => Self::new(
                StatusCode::BAD_REQUEST,
                "invalid_page",
                "A página deve começar em 1.",
                None,
            ),
            AcademicCenterApplicationError::StudentAffiliationRequired => Self::new(
                StatusCode::FORBIDDEN,
                "student_affiliation_required",
                error.to_string(),
                None,
            ),
            AcademicCenterApplicationError::AccountInactive => Self::new(
                StatusCode::FORBIDDEN,
                "account_inactive",
                error.to_string(),
                None,
            ),
            AcademicCenterApplicationError::AccountNotProvisioned => Self::new(
                StatusCode::NOT_FOUND,
                "account_not_provisioned",
                error.to_string(),
                None,
            ),
            AcademicCenterApplicationError::InitialMemberNotFound => Self::new(
                StatusCode::NOT_FOUND,
                "initial_member_not_found",
                error.to_string(),
                None,
            ),
            AcademicCenterApplicationError::CoursesRequired => Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "courses_required",
                error.to_string(),
                None,
            ),
            AcademicCenterApplicationError::CoursesNotOfferedByInstitution => Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "courses_not_offered_by_institution",
                error.to_string(),
                None,
            ),
            AcademicCenterApplicationError::InvalidAcademicCenter(_) => Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_academic_center",
                error.to_string(),
                None,
            ),
            AcademicCenterApplicationError::InvalidInitialMandate(_) => Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_initial_mandate",
                error.to_string(),
                None,
            ),
            AcademicCenterApplicationError::UnknownRoleTemplate => Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "unknown_role_template",
                error.to_string(),
                None,
            ),
            AcademicCenterApplicationError::InvalidRoleName
            | AcademicCenterApplicationError::InvalidRolePermissions
            | AcademicCenterApplicationError::InvalidManagementName(_)
            | AcademicCenterApplicationError::InvalidRoleCapacity
            | AcademicCenterApplicationError::RoleCapacityExceeded { .. }
            | AcademicCenterApplicationError::DuplicateRoleAssignment
            | AcademicCenterApplicationError::InitialPresidentRequired => Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_initial_management",
                error.to_string(),
                None,
            ),
            AcademicCenterApplicationError::Repository(_)
            | AcademicCenterApplicationError::CourseRepository(_) => Self::internal_server_error(),
        }
    }
}
