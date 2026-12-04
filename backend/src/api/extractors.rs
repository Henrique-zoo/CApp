//! Leitura de corpos JSON com o contrato público de erro do CApp.
//!
//! Cada handler declara seu próprio DTO. O extrator aplica o mesmo formato de
//! erro a JSON inválido, incompatível com o DTO ou recebido com mídia incorreta.
//! Isso deixa o handler receber dados tipados e encaminhar ao serviço apenas a
//! operação solicitada. A validação de regras de negócio ocorre na aplicação.

use axum::{
    Json,
    extract::{FromRequest, Request},
};
use serde::de::DeserializeOwned;

use crate::api::error::ApiError;

/// Extrai o DTO `T` do corpo JSON da requisição.
///
/// Deve ser o último extrator na assinatura do handler, pois consome o corpo.
/// Rejeições de leitura e desserialização retornam `400 bad_request` no formato
/// da API. Use `ApiJson(payload): ApiJson<MeuDto>` para receber o DTO diretamente.
pub(crate) struct ApiJson<T>(pub(crate) T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = ApiError;

    /// Delega o consumo e a desserialização do corpo ao extrator JSON do Axum.
    ///
    /// Qualquer rejeição desse extrator vira o erro público de requisição
    /// inválida. A resposta não inclui o corpo enviado ou a mensagem interna
    /// de desserialização.
    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(payload) = Json::<T>::from_request(request, state)
            .await
            .map_err(|_| ApiError::bad_request())?;

        Ok(Self(payload))
    }
}
