//! Prazo para grupos de rotas JSON.
//!
//! A composição aplica o limite depois de registrar as rotas do grupo. O prazo
//! inclui a extração dos argumentos e a execução do handler até produzir a
//! resposta. Rotas acrescentadas depois da camada têm seu próprio comportamento.

use std::time::Duration;

use axum::{BoxError, Router, error_handling::HandleErrorLayer};
use tower::{ServiceBuilder, timeout::TimeoutLayer};

use crate::api::error::ApiError;

/// Prazo padrão para produzir a resposta de uma rota JSON.
pub(crate) const JSON_REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// Aplica o prazo às rotas já registradas em `router`.
///
/// O relógio começa antes da extração dos argumentos e termina quando a rota
/// produz a resposta. Uma resposta em streaming já produzida tem seu próprio
/// ciclo de leitura. Para preservar esse comportamento, o router de eleições
/// monta a exportação do quadro separadamente.
///
/// # Resposta ao exceder o prazo
///
/// Devolve `503 service_unavailable` e abandona a espera pelo handler. Escritas
/// já confirmadas continuam válidas. Quem repete uma operação de escrita deve
/// seguir seu contrato de idempotência.
pub(crate) fn with_json_timeout<S>(router: Router<S>, deadline: Duration) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route_layer(
        ServiceBuilder::new()
            .layer(HandleErrorLayer::new(|error: BoxError| async move {
                tracing::warn!(%error, "Tempo limite da requisição JSON excedido");
                ApiError::service_unavailable()
            }))
            .layer(TimeoutLayer::new(deadline)),
    )
}

#[cfg(test)]
mod tests {
    use std::{future::pending, time::Duration};

    use axum::{
        Router,
        body::{Body, to_bytes},
        http::{Request, StatusCode},
        routing::get,
    };
    use serde_json::Value;
    use tower::ServiceExt;

    use super::with_json_timeout;

    /// Garante que o prazo use o envelope da API sem atingir uma rota adicionada depois.
    #[tokio::test]
    async fn json_deadline_returns_the_api_error_and_only_covers_its_group() {
        let json = Router::new().route("/json", get(pending::<&'static str>));
        let router = with_json_timeout(json, Duration::ZERO).route(
            "/stream",
            get(|| async {
                tokio::time::sleep(Duration::from_millis(5)).await;
                "quadro"
            }),
        );

        let request = |path| Request::builder().uri(path).body(Body::empty()).unwrap();

        let response = router.clone().oneshot(request("/json")).await.unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let bytes = to_bytes(response.into_body(), 1024).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["error"]["code"], "service_unavailable");

        let response = router.oneshot(request("/stream")).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}
