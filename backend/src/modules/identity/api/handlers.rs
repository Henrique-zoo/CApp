//! Adaptação HTTP do caso de uso de verificação institucional.
//!
//! A verificação usa o token Bearer Firebase e o access token Microsoft do JSON
//! para devolver a conta provisionada e a evidência. A operação atende tanto ao
//! primeiro acesso quanto à renovação de uma confirmação existente.
//!
//! A restauração atende o acesso com credencial interna reutilizando a evidência
//! registrada, e a conclusão do perfil utiliza a conta já autenticada. Os
//! handlers escolhem DTOs, extraem dados e convertem erros para HTTP;
//! os serviços conferem propriedade, validade institucional e regras da conta.
//! App Check pertence ao middleware da composição. Nenhum handler recebe senha,
//! cria token Firebase ou toma o curso declarado pelo cliente como evidência.

use axum::{Json, extract::State, response::IntoResponse};

use crate::{
    api::{
        error::{ApiError, ApiResult},
        extractors::ApiJson,
        state::AppState,
    },
    modules::identity::{
        api::{
            dto::{
                AccountSessionResponse, CompleteProfileRequest, InstitutionalAuthRequest,
                InstitutionalAuthResponse, UserResponse,
            },
            extractors::{AuthenticatedAccount, FirebaseBearerToken},
        },
        application::services::{accounts, authentication},
    },
};

/// Cria ou renova a confirmação institucional e retorna seu perfil e validade.
///
/// # Entrada
///
/// `POST /auth/institutional/verify` exige `Authorization: Bearer <Firebase ID token>`
/// e JSON com `microsoftAccessToken`. Credenciais são interpretadas separadamente;
/// esta rota não usa o extractor que exige confirmação institucional preexistente.
///
/// # Retorno
///
/// HTTP 200 com `InstitutionalAuthResponse`, após verificação de identidade e
/// persistência. O serviço provisiona a conta incompleta e atribui o prazo de
/// validade da evidência.
///
/// # Erros
///
/// Credencial Bearer ausente ou malformada retorna 401. Toda rejeição do extractor
/// JSON é convertida em 400, assim como access token ausente, nulo ou vazio.
/// Erros de aplicação são convertidos em respostas públicas pela camada HTTP.
pub(super) async fn verify_institutional(
    State(state): State<AppState>,
    FirebaseBearerToken(firebase_token): FirebaseBearerToken,
    ApiJson(body): ApiJson<InstitutionalAuthRequest>,
) -> ApiResult<impl IntoResponse> {
    let microsoft_token = body
        .microsoft_access_token
        .as_deref()
        .ok_or_else(ApiError::bad_request)?;

    let verification_result = authentication::verify_institutional_identity(
        &state.clients.microsoft,
        &state.clients.firebase,
        &state.pg_database,
        &firebase_token,
        microsoft_token,
    )
    .await?;

    Ok(Json(InstitutionalAuthResponse::from(verification_result)))
}

/// Atende `GET /auth/session` sem iniciar uma consulta institucional ao Graph.
///
/// # Entrada
///
/// `state` fornece o verificador Firebase e os repositórios compartilhados.
/// `token` é extraído do cabeçalho Bearer Firebase; a rota não recebe corpo nem
/// access token Microsoft. A validação de App Check ocorre antes, no middleware.
///
/// # Retorno
///
/// HTTP 200 com [`AccountSessionResponse`] da conta autenticada, mesmo quando o
/// perfil está incompleto. A propriedade `verification` pode ser `null`, indicando
/// a necessidade de sincronização, sem que a autenticação Firebase seja descartada.
/// A restauração não devolve sugestão de e-mail, provisiona conta ou renova prazos.
///
/// # Erros
///
/// Bearer ausente/malformado retorna 401; conta ainda não provisionada, 404;
/// conta inativa, 403. Outras recusas seguem a conversão de erros da aplicação.
pub(super) async fn restore_session(
    State(state): State<AppState>,
    FirebaseBearerToken(token): FirebaseBearerToken,
) -> ApiResult<impl IntoResponse> {
    let result = accounts::restore(&state.clients.firebase, &state.pg_database, &token).await?;

    Ok(Json(AccountSessionResponse {
        user: result.user.into(),
        verification: result.verification.map(Into::into),
    }))
}

/// Atende `PUT /users/me/profile` com dados internos de uma conta já autenticada.
///
/// # Entrada
///
/// `state` fornece persistência. `account` resolve a conta pelo Bearer Firebase.
/// `body` deve corresponder a [`CompleteProfileRequest`], com apelido, período atual,
/// ingresso, CA favorito e eventual nome declarado. O Firebase gerencia as credenciais opcionais
/// de entrada. UID, estado, curso e contato institucional não fazem parte do JSON.
/// A identidade Microsoft vinculada é conferida com a evidência vigente.
///
/// # Retorno e efeitos
///
/// HTTP 200 com o usuário após a escrita validada. O serviço controla a transição
/// para conta ativa e recusa reativação; a conclusão não modifica a evidência nem
/// concede vínculo estudantil. Repetições usam a mesma conta e preservam a primeira
/// data de conclusão. A resposta não cria uma sessão ou outra credencial.
///
/// # Erros
///
/// Toda rejeição do extractor JSON, inclusive campos desconhecidos, retorna 400.
/// Credencial Bearer ausente/malformada retorna 401. Perfil inválido retorna 400;
/// evidência ou estado de conta incompatíveis retornam 403. Conta ainda não
/// provisionada retorna 404. Demais falhas seguem a conversão dos erros de aplicação.
pub(super) async fn complete_profile(
    State(state): State<AppState>,
    account: AuthenticatedAccount,
    ApiJson(body): ApiJson<CompleteProfileRequest>,
) -> ApiResult<impl IntoResponse> {
    let user = accounts::complete_profile(
        &state.pg_database,
        account.user,
        account.microsoft_object_id,
        body.into(),
    )
    .await?;

    Ok(Json(UserResponse::from(user)))
}
