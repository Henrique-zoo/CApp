//! Extratores de autenticação para as rotas que dependem da identidade da conta.
//!
//! A leitura de Bearer delimita uma credencial para operações que autenticam no
//! caso de uso, como o primeiro acesso. A conta provisionada atende às
//! operações que aceitam a sessão Firebase após o vencimento institucional.
//! A identidade institucional atende a fluxos que precisam do vínculo vigente,
//! incluindo consultas permitidas a contas sem vínculo estudantil.
//!
//! Todos executam antes da leitura do corpo quando aparecem antes do extrator
//! JSON. O App Check pertence ao middleware do router global. A permissão sobre
//! um CA, uma eleição ou outro recurso continua sendo avaliada pelo caso de uso.

use std::time::Duration;

use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, request::Parts},
};
use reqwest::header::AUTHORIZATION;
use uuid::Uuid;

use crate::{
    api::{
        error::{ApiError, ApiResult},
        state::AppState,
    },
    modules::identity::{
        application::services::{self, authentication::AuthenticatedIdentity},
        domain::entities::user::User,
    },
};

/// Credencial Bearer a ser verificada pelo serviço de identidade.
///
/// Ao ser usado antes de um extrator de corpo, devolve 401 para um cabeçalho
/// ausente ou malformado antes de iniciar a leitura do corpo. A verificação do
/// token permanece no serviço que recebe essa credencial.
pub(super) struct FirebaseBearerToken(pub(super) String);

impl<S: Send + Sync> FromRequestParts<S> for FirebaseBearerToken {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> ApiResult<Self> {
        Ok(Self(firebase_bearer_token(&parts.headers)?.to_owned()))
    }
}

/// Conta autenticada, disponível para operações que também podem ser exercidas
/// após o vencimento da verificação institucional.
pub(crate) struct AuthenticatedAccount {
    /// Perfil interno obtido pelo UID do token depois de conferir o estado da conta.
    pub(super) user: User,
    /// Objeto Microsoft vinculado no token Firebase, quando presente como UUID.
    pub microsoft_object_id: Option<Uuid>,
}

impl AuthenticatedAccount {
    /// Identifica a conta provisionada no CApp.
    pub(crate) fn account_id(&self) -> Uuid {
        self.user.id()
    }

    /// Valida a credencial e resolve a conta interna em `state`.
    ///
    /// Pode consultar as chaves do Firebase e o PostgreSQL. Retorna a conta
    /// provisionada e o objeto Microsoft, quando disponível no token.
    ///
    /// # Erros
    ///
    /// Propaga rejeições de Bearer ou Firebase, falhas de consulta e erros
    /// de estado da conta, como ausência de provisionamento ou desativação.
    pub(crate) async fn authenticate(headers: &HeaderMap, state: &AppState) -> ApiResult<Self> {
        let token = firebase_bearer_token(headers)?;
        let (user, identity) = tokio::time::timeout(
            Duration::from_secs(10),
            services::accounts::authenticate_account(
                &state.clients.firebase,
                &state.pg_database,
                token,
            ),
        )
        .await
        .map_err(|_| ApiError::service_unavailable())??;

        Ok(Self {
            user,
            microsoft_object_id: identity
                .microsoft_object_id
                .as_deref()
                .and_then(|value| Uuid::parse_str(value).ok()),
        })
    }
}

impl FromRequestParts<AppState> for AuthenticatedAccount {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> ApiResult<Self> {
        Self::authenticate(&parts.headers, state).await
    }
}

/// Identidade autenticada com confirmação institucional ainda válida.
///
/// Para extrair a identidade, lê `Authorization: Bearer <Firebase ID token>`.
/// O atestado do aplicativo é verificado separadamente no router global.
/// Rejeições impedem a execução do handler. Usa o serviço de autenticação e uma
/// consulta PostgreSQL; não consulta o Graph. O verificador Firebase pode buscar
/// chaves públicas se seu cache precisar de atualização. A identidade extraída
/// não concede permissões específicas como administração de CA.
#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct AuthenticatedInstitutionalIdentity(
    /// Identidade disponibilizada à operação protegida.
    pub(crate) AuthenticatedIdentity,
);

#[allow(dead_code)]
impl AuthenticatedInstitutionalIdentity {
    /// Entrega a identidade validada ao serviço, preservando a autoria e a instituição.
    pub(crate) fn into_inner(self) -> AuthenticatedIdentity {
        self.0
    }
}

impl FromRequestParts<AppState> for AuthenticatedInstitutionalIdentity {
    /// Erro convertido pelo Axum antes da execução do handler.
    type Rejection = ApiError;

    /// Autentica os cabeçalhos sem consumir o corpo nem alterar a evidência persistida.
    ///
    /// # Retorno
    ///
    /// Identidade institucional para o handler após validar Firebase, objeto
    /// Microsoft e evidência. A chamada ao serviço tem timeout total de dez segundos.
    /// Não prorroga a confirmação e não recebe access token Microsoft.
    ///
    /// # Erros
    ///
    /// Rejeita credenciais inválidas, ausência de evidência institucional
    /// válida, falhas das dependências e tempo limite excedido.
    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = firebase_bearer_token(&parts.headers)?;

        let identity = tokio::time::timeout(
            Duration::from_secs(10),
            services::authentication::authenticate_institutional_request(
                &state.clients.firebase,
                &state.pg_database,
                token,
            ),
        )
        .await
        .map_err(|_| {
            tracing::warn!("Tempo limite de autenticação excedido");
            ApiError::service_unavailable()
        })??;
        Ok(Self(identity))
    }
}

/// Extrai uma única credencial Bearer sem modificá-la.
///
/// # Erros
///
/// Retorna erro de autenticação para cabeçalho ausente, repetido,
/// esquema inválido ou token vazio ou contendo espaços em branco.
/// O esquema é comparado sem diferenciar maiúsculas e minúsculas. Não decodifica
/// o JWT, não o valida criptograficamente e devolve uma referência ao cabeçalho.
pub(crate) fn firebase_bearer_token(headers: &HeaderMap) -> ApiResult<&str> {
    let mut values = headers.get_all(AUTHORIZATION).iter();

    let authorization = values
        .next()
        .ok_or_else(ApiError::unauthorized)?
        .to_str()
        .map_err(|_| ApiError::unauthorized())?;

    if values.next().is_some() {
        return Err(ApiError::unauthorized());
    }

    let (schema, token) = authorization
        .split_once(' ')
        .ok_or_else(ApiError::unauthorized)?;

    if !schema.eq_ignore_ascii_case("Bearer")
        || token.is_empty()
        || token.chars().any(char::is_whitespace)
    {
        return Err(ApiError::unauthorized());
    }

    Ok(token)
}
