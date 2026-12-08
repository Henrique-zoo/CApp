//! Ponto de montagem das rotas HTTP do backend.
//!
//! Cada módulo declara seus endpoints e extratores. Aqui ficam a ordem dos
//! middlewares compartilhados, a exceção pública da exportação eleitoral e as
//! sondas operacionais. A composição recebe recursos já preparados em
//! [`AppState`] e pode ser usada por Axum ou por testes de requisição em memória.

use std::time::Duration;

use axum::{Router, extract::State, middleware, routing::get};
use reqwest::StatusCode;
use tokio::time::timeout;

use crate::{
    api::{app_check, state::AppState},
    modules::{
        ca::api as ca_api,
        demands::api as demands_api,
        elections::api as elections_api,
        events::api as events_api,
        faq::api as faq_api,
        governance::api as governance_api,
        identity::{api as identity_api, infrastructure::firebase::AppCheckVerifier},
        materials::api as materials_api,
        mentorship::api as mentorship_api,
        news::api as news_api,
    },
};

/// Monta as rotas globais e dos módulos a partir de [`AppState`].
///
/// # Rotas
///
/// | Método e caminho | Comportamento |
/// | --- | --- |
/// | `POST /auth/institutional/verify` | Valida as credenciais, provisiona a conta e retorna a confirmação institucional. |
/// | `GET /health` | Retorna HTTP 200 e `O servidor está saudável.` sem consultar dependências. |
/// | `GET /elections/{id}/board` | Exporta o quadro público em uma leitura consistente. |
/// | `GET /elections/{id}/board/checkpoint` | Distribui a âncora assinada da posição atual do quadro. |
/// | `GET /elections/{id}/registration/me` | Consulta chave e participação da conta autenticada. |
/// | `PUT /elections/{id}/registration/me` | Cadastra a chave com uma prova assinada antes da votação. |
/// | `POST /elections/{id}/ballots` | Confirma uma cédula cifrada e assinada ou recupera seu recibo. |
/// | `POST /ca/{ca_id}/mentorship/programs` | Cria um programa de apadrinhamento em rascunho (§ 9.4). |
/// | `GET /mentorship/programs/{id}/configuration` | Lê a configuração e o estado do programa. |
/// | `PUT /mentorship/programs/{id}/configuration` | Substitui a configuração do programa. |
/// | `POST /mentorship/programs/{id}/open` | Abre um programa em rascunho. |
/// | `POST /mentorship/programs/{id}/close` | Encerra um programa aberto. |
/// | `GET /ca/{ca_id}/mentorship/programs/open` | Lista os programas do CA abertos à inscrição (§ 9.1). |
/// | `POST /mentorship/programs/{id}/participants` | Inscreve a conta no programa com o papel declarado. |
/// | `GET /mentorship/programs/{id}/participants/me` | Consulta a inscrição da própria conta. |
/// | `DELETE /mentorship/programs/{id}/participants/me` | A conta sai do programa. |
/// | `GET /mentorship/programs/{id}/participants` | Lista os participantes do programa (gestor). |
/// | `DELETE /mentorship/programs/{id}/participants/{participant_id}` | Gestor retira um participante. |
/// | `GET /ready` | Executa `SELECT 1 AS ok` no pool; retorna HTTP 200 no sucesso e HTTP 503 em erro ou timeout. |
/// | `GET /materials/contexts` | Lista os CAs disponíveis para a conta estudantil. |
/// | `GET/POST /academic-centers/{ca_id}/materials` | Lista publicados ou publica no CA da rota. |
///
/// Durante o encerramento, a prontidão devolve 503 imediatamente. Nos demais casos,
/// limita a espera pela aquisição da conexão e execução da consulta
/// a dois segundos. Sua resposta não contém corpo; falhas são registradas em
/// `tracing` no nível `warn`, sem devolver o diagnóstico SQL ao cliente.
/// A consulta verifica comunicação com o banco, não a existência das tabelas,
/// a versão do esquema nem a disponibilidade das demais integrações.
///
/// # Parâmetros
///
/// - `state`: recursos compartilhados pelos handlers e extratores de identidade.
/// - `app_check`: verificador compartilhado pelo middleware de atestado do aplicativo.
///
/// # Retorno
///
/// Router associado a [`AppState`]. O App Check cobre as rotas de negócio
/// registradas antes da camada. O middleware libera saúde e prontidão, e o
/// quadro público é montado depois dessa camada. O identificador de
/// requisição e os spans de rastreamento abrangem o router inteiro.
///
/// A construção dispensa servidor, migrations e consultas de chaves. As
/// rotas privadas ainda aplicam seus extratores de identidade Firebase e
/// verificam a autorização sobre o recurso.
///
/// # Exemplos
///
/// Uma verificação de saúde em memória dispensa um PostgreSQL em execução:
///
/// ```
/// use axum::{body::Body, http::{Request, StatusCode}};
/// use backend::{
///     api::{router::create_router, state::{AppState, Clients}},
///     infrastructure::database::PgDatabase,
///     modules::identity::infrastructure::{
///         firebase::FirebaseTokenVerifier, microsoft::MicrosoftGraphClient,
///     },
/// };
/// use sqlx::postgres::PgPoolOptions;
/// use tower::ServiceExt;
///
/// # #[tokio::main]
/// # async fn main() -> anyhow::Result<()> {
/// let pool = PgPoolOptions::new()
///     .connect_lazy("postgres://capp:capp@localhost:5432/capp")?;
/// let http = reqwest::Client::builder()
///     .redirect(reqwest::redirect::Policy::none())
///     .build()?;
/// let firebase = FirebaseTokenVerifier::new("capp-example".into(), http.clone())?;
/// let microsoft = MicrosoftGraphClient::new(http);
/// let app_check = backend::modules::identity::infrastructure::firebase::AppCheckVerifier::new(
///     "1234567890".into(), vec!["1:1234567890:android:capp".into()], reqwest::Client::new())?;
/// let state = AppState::new(
///     PgDatabase::new(pool.clone()), Clients::new(firebase, microsoft),
/// );
/// let app = create_router(state, app_check);
/// let response = app
///     .oneshot(Request::builder().uri("/health").body(Body::empty())?)
///     .await?;
/// assert_eq!(response.status(), StatusCode::OK);
/// pool.close().await;
/// # Ok(())
/// # }
/// ```
pub fn create_router(state: AppState, app_check: AppCheckVerifier) -> Router {
    Router::new()
        .merge(identity_api::router())
        .merge(news_api::news_routes())
        .merge(ca_api::router())
        .merge(elections_api::protected_json_routes())
        .merge(events_api::router())
        .merge(demands_api::router())
        .merge(faq_api::router())
        .merge(governance_api::router())
        .merge(materials_api::router())
        .merge(mentorship_api::protected_routes())
        .route("/health", get(|| async { "O servidor está saudável." }))
        .route(
            "/ready",
            get(|State(state): State<AppState>| async move {
                if state.is_shutting_down() {
                    return StatusCode::SERVICE_UNAVAILABLE;
                }
                let result = timeout(
                    Duration::from_secs(2),
                    sqlx::query("SELECT 1 AS ok").fetch_one(&state.pg_database.pool),
                )
                .await;

                match result {
                    Ok(Ok(_)) => StatusCode::OK,
                    Ok(Err(error)) => {
                        tracing::warn!(%error, "Falha ao verificar o PostgreSQL.");
                        StatusCode::SERVICE_UNAVAILABLE
                    }
                    Err(error) => {
                        tracing::warn!(%error, "Timeout ao verificar o PostgreSQL.");
                        StatusCode::SERVICE_UNAVAILABLE
                    }
                }
            }),
        )
        .route_layer(middleware::from_fn_with_state(
            app_check,
            app_check::require_app_check,
        ))
        .merge(elections_api::public_board_routes())
        .layer(crate::api::trace::create_trace_layer())
        .layer(middleware::from_fn(
            crate::api::request_id::request_id_middleware,
        ))
        .with_state(state)
}
