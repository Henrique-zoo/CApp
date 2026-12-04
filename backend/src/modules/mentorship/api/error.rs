//! Converte as recusas da configuração do programa em respostas HTTP.
//!
//! Cada [`ProgramError`] vira um status e um código estáveis no envelope
//! [`ApiError`]. Detalhes técnicos de armazenamento ficam só nos logs.

use axum::{
    extract::rejection::{JsonRejection, QueryRejection},
    http::StatusCode,
};
use serde_json::json;

use crate::{api::error::ApiError, modules::mentorship::application::error::ProgramError};

impl From<ProgramError> for ApiError {
    fn from(error: ProgramError) -> Self {
        let (status, code, details) = match &error {
            ProgramError::NotFound => (StatusCode::NOT_FOUND, "mentorship_not_found", None),
            ProgramError::Forbidden => (StatusCode::FORBIDDEN, "mentorship_forbidden", None),
            ProgramError::InvalidConfiguration => (
                StatusCode::BAD_REQUEST,
                "invalid_program_configuration",
                None,
            ),
            ProgramError::StrategyUnavailable(strategy) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "matching_strategy_unavailable",
                Some(json!({ "strategy": strategy.as_str() })),
            ),
            ProgramError::InvalidState => (StatusCode::CONFLICT, "invalid_program_state", None),
            ProgramError::NotEligible(reason) => (
                StatusCode::FORBIDDEN,
                "mentorship_not_eligible",
                Some(json!({ "reason": reason.as_str() })),
            ),
            ProgramError::AlreadyEnrolled => (StatusCode::CONFLICT, "already_enrolled", None),
            ProgramError::EnrollmentClosed => (StatusCode::CONFLICT, "enrollment_closed", None),
            ProgramError::ParticipantNotFound => {
                (StatusCode::NOT_FOUND, "participant_not_found", None)
            }
            ProgramError::InvalidParticipant => {
                (StatusCode::CONFLICT, "invalid_participant_state", None)
            }
            ProgramError::PairingRefused(refusal) if refusal.is_incomplete() => (
                StatusCode::BAD_REQUEST,
                "pairing_selection_incomplete",
                None,
            ),
            ProgramError::PairingRefused(refusal) if refusal.is_invalid_selection() => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_pairing",
                Some(json!({ "reason": refusal.as_str() })),
            ),
            ProgramError::PairingRefused(refusal) => (
                StatusCode::CONFLICT,
                "pairing_conflict",
                Some(json!({ "reason": refusal.as_str() })),
            ),
            ProgramError::Storage(_) => {
                tracing::warn!(%error, source = ?std::error::Error::source(&error),
                    "Falha de armazenamento no programa de apadrinhamento.");
                return Self::service_unavailable();
            }
        };
        let message = match &error {
            ProgramError::NotFound => "Programa de apadrinhamento ou CA não encontrado.".to_owned(),
            other => other.to_string(),
        };
        Self::new(status, code, message, details)
    }
}

/// Preserva o envelope de erro da API para rejeições do extrator JSON.
///
/// Corpo grande demais e tipo de mídia errado mantêm seus status; qualquer outra
/// falha de sintaxe, de tipo ou de campo desconhecido é uma configuração inválida.
pub(super) fn configuration_body_error(rejection: JsonRejection) -> ApiError {
    json_body_error(
        rejection,
        "A configuração",
        "invalid_program_configuration",
        ProgramError::InvalidConfiguration.to_string(),
    )
}

/// Preserva o envelope de erro da API para rejeições do corpo de inscrição.
///
/// Como em [`configuration_body_error`], tamanho e tipo de mídia mantêm seus
/// status; papel desconhecido, ausente ou campo extra é `invalid_enrollment` (400).
pub(super) fn enrollment_body_error(rejection: JsonRejection) -> ApiError {
    json_body_error(
        rejection,
        "A inscrição",
        "invalid_enrollment",
        "Informe o papel como \"calouro\" ou \"veterano\".".to_owned(),
    )
}

/// Recusa filtros de listagem desconhecidos ou com valor inválido (400).
pub(super) fn participant_query_error(_: QueryRejection) -> ApiError {
    ApiError::new(
        StatusCode::BAD_REQUEST,
        "invalid_participant_filter",
        "Os filtros aceitos são role (calouro ou veterano) e status (active ou inactive).",
        None,
    )
}

/// Preserva o envelope de erro da API para rejeições do corpo do pareamento.
///
/// Tamanho e tipo de mídia mantêm seus status; campo extra ou identificador
/// malformado é `invalid_pairing_request` (400). A seleção incompleta não chega
/// aqui: o serviço a recusa como `pairing_selection_incomplete`.
pub(super) fn pairing_body_error(rejection: JsonRejection) -> ApiError {
    json_body_error(
        rejection,
        "O pareamento",
        "invalid_pairing_request",
        "Informe mentorId e menteeId como identificadores válidos.".to_owned(),
    )
}

/// Recusa filtros de pareamento desconhecidos ou com valor inválido (400).
pub(super) fn pairing_query_error(_: QueryRejection) -> ApiError {
    ApiError::new(
        StatusCode::BAD_REQUEST,
        "invalid_pairing_filter",
        "O único filtro aceito é status (active ou ended).",
        None,
    )
}

fn json_body_error(
    rejection: JsonRejection,
    subject: &str,
    invalid_code: &'static str,
    invalid_message: String,
) -> ApiError {
    match rejection.status() {
        StatusCode::PAYLOAD_TOO_LARGE => ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "payload_too_large",
            format!("{subject} excede o limite de tamanho."),
            None,
        ),
        StatusCode::UNSUPPORTED_MEDIA_TYPE => ApiError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "unsupported_media_type",
            format!("Envie {} como application/json.", subject.to_lowercase()),
            None,
        ),
        _ => ApiError::new(StatusCode::BAD_REQUEST, invalid_code, invalid_message, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::mentorship::application::error::NotEligibleReason;
    use crate::modules::mentorship::domain::MatchingStrategy;
    use axum::{body::to_bytes, response::IntoResponse};
    use serde_json::Value;

    async fn render(error: ProgramError) -> (StatusCode, Value) {
        let response = ApiError::from(error).into_response();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 4096).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn each_refusal_has_a_stable_status_and_code() {
        let cases = [
            (ProgramError::NotFound, 404, "mentorship_not_found"),
            (ProgramError::Forbidden, 403, "mentorship_forbidden"),
            (
                ProgramError::InvalidConfiguration,
                400,
                "invalid_program_configuration",
            ),
            (ProgramError::InvalidState, 409, "invalid_program_state"),
            (ProgramError::AlreadyEnrolled, 409, "already_enrolled"),
            (ProgramError::EnrollmentClosed, 409, "enrollment_closed"),
            (
                ProgramError::ParticipantNotFound,
                404,
                "participant_not_found",
            ),
            (
                ProgramError::InvalidParticipant,
                409,
                "invalid_participant_state",
            ),
        ];
        for (error, status, code) in cases {
            let (actual, body) = render(error).await;
            assert_eq!(actual.as_u16(), status);
            assert_eq!(body["error"]["code"], code);
        }
    }

    #[tokio::test]
    async fn unavailable_strategy_names_the_strategy() {
        let (status, body) =
            render(ProgramError::StrategyUnavailable(MatchingStrategy::Neural)).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["error"]["code"], "matching_strategy_unavailable");
        assert_eq!(body["error"]["details"]["strategy"], "neural");
    }

    #[tokio::test]
    async fn not_eligible_names_the_reason() {
        for (reason, label) in [
            (
                NotEligibleReason::NotVerifiedStudent,
                "not_verified_student",
            ),
            (NotEligibleReason::CourseNotAllowed, "course_not_allowed"),
        ] {
            let (status, body) = render(ProgramError::NotEligible(reason)).await;

            assert_eq!(status, StatusCode::FORBIDDEN);
            assert_eq!(body["error"]["code"], "mentorship_not_eligible");
            assert_eq!(body["error"]["details"]["reason"], label);
        }
    }

    #[tokio::test]
    async fn pairing_refusals_map_to_status_code_and_reason() {
        use crate::modules::mentorship::application::error::PairingRefusal::*;

        let cases = [
            (IncompleteSelection, 400, "pairing_selection_incomplete"),
            (SameParticipant, 422, "invalid_pairing"),
            (RoleMismatch, 422, "invalid_pairing"),
            (InactiveParticipant, 409, "pairing_conflict"),
            (ProgramNotAcceptingPairings, 409, "pairing_conflict"),
            (AlreadyPaired, 409, "pairing_conflict"),
            (MentorCapacityReached, 409, "pairing_conflict"),
        ];
        for (refusal, status, code) in cases {
            let (actual, body) = render(ProgramError::PairingRefused(refusal)).await;

            assert_eq!(actual.as_u16(), status);
            assert_eq!(body["error"]["code"], code);
            assert_eq!(body["error"]["message"], refusal.message());
            if status != 400 {
                assert_eq!(body["error"]["details"]["reason"], refusal.as_str());
            }
        }
    }

    #[tokio::test]
    async fn storage_failure_hides_the_cause() {
        let (status, body) = render(ProgramError::Storage("senha=secreta".into())).await;

        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["error"]["code"], "service_unavailable");
        assert!(!body.to_string().contains("secreta"));
    }
}
