//! Converte as recusas da configuração do programa em respostas HTTP.
//!
//! Cada [`ProgramError`] vira um status e um código estáveis no envelope
//! [`ApiError`]. Detalhes técnicos de armazenamento ficam só nos logs.

use axum::{extract::rejection::JsonRejection, http::StatusCode};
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
    match rejection.status() {
        StatusCode::PAYLOAD_TOO_LARGE => ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "payload_too_large",
            "A configuração excede o limite de tamanho.",
            None,
        ),
        StatusCode::UNSUPPORTED_MEDIA_TYPE => ApiError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "unsupported_media_type",
            "Envie a configuração como application/json.",
            None,
        ),
        _ => ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_program_configuration",
            ProgramError::InvalidConfiguration.to_string(),
            None,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
    async fn storage_failure_hides_the_cause() {
        let (status, body) = render(ProgramError::Storage("senha=secreta".into())).await;

        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["error"]["code"], "service_unavailable");
        assert!(!body.to_string().contains("secreta"));
    }
}
