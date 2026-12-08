//! Casos de uso de verificação institucional e acesso com evidência persistida.
//!
//! [`verify_institutional_identity`] consulta os provedores e registra o resultado.
//! [`authenticate_institutional_request`] valida Firebase e reutiliza uma evidência
//! vigente, estudantil ou não, sem chamar o Graph. As funções não conhecem HTTP, `AppState`,
//! pool SQLx ou DTOs da API; os adaptadores implementam as traits recebidas.
//!
//! O TTL da evidência é independente do prazo do Firebase ID token e do cache de
//! chaves de assinatura. A verificação provisiona uma conta incompleta de forma idempotente; nenhuma função emite credenciais.

use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use crate::modules::identity::{
    application::{
        error::{AuthenticationError, InstitutionRepositoryError},
        ports::{
            IdentityTokenVerifier, InstitutionRepository, InstitutionalAffiliation,
            InstitutionalDirectory, InstitutionalProfile, InstitutionalVerificationRepository,
            UserRepository, VerifiedIdentity,
        },
    },
    domain::{
        UserStatus,
        entities::{
            institution::Institution, institutional_verification::InstitutionalVerification,
            user::User,
        },
    },
};

/// Prazo de reutilização da confirmação institucional.
///
/// Valor inicial de política; alterações passam a valer nas novas verificações.
pub const VERIFICATION_TTL_DAYS: i64 = 120;

/// Identidade autorizada por uma confirmação institucional ainda válida.
///
/// O UID vem do token Firebase validado. O UUID da conta interna e os dados
/// do vínculo vêm da confirmação institucional persistida para a mesma conta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedIdentity {
    /// UID autenticado no Firebase.
    pub firebase_uid: String,

    /// UUID da conta CApp à qual pertence a confirmação institucional.
    pub user_id: Uuid,

    /// Instituição cuja elegibilidade foi confirmada.
    pub institution_id: Uuid,

    /// Indica se a participação no grupo e o curso foram confirmados como discente regular.
    pub student_membership_confirmed: bool,

    /// Curso associado, presente apenas para discente regular confirmado.
    pub course_name: Option<String>,
}

impl AuthenticatedIdentity {
    /// Indica se a identidade possui vínculo de estudante regular confirmado.
    pub fn is_student(&self) -> bool {
        self.student_membership_confirmed && self.course_name.is_some()
    }
}

/// Resultado público após persistir a verificação de um estudante ou não estudante.
///
/// O perfil vem do Graph e a validade é a mesma atribuída à evidência enviada ao
/// repositório. A camada HTTP converte este tipo para seu próprio DTO. Não contém
/// tokens, senha ou UID Firebase duplicado. Integra as respostas de autenticação
/// e de restauração.
#[derive(Debug, Clone)]
pub struct InstitutionalVerificationResult {
    /// Perfil externo obtido e associado à identidade autenticada nesta operação.
    pub profile: InstitutionalProfile,

    /// Nome cadastrado para exibir o curso, quando há uma oferta correspondente.
    pub course_display_name: Option<String>,

    /// Instituição associada ao usuário.
    pub institution: Institution,

    /// Fim da validade da confirmação institucional, em UTC.
    ///
    /// Não é a expiração da sessão Firebase. O cliente pode usá-lo para antecipar a
    /// renovação; a decisão de acesso permanece no backend.
    pub expires_at: DateTime<Utc>,
}

/// Conta provisionada e evidência produzidas pela mesma verificação institucional.
/// Evita uma consulta HTTP posterior apenas para obter o perfil interno.
#[derive(Debug, Clone)]
pub struct InstitutionalAuthResult {
    /// Conta nova ou existente, com seu estado preservado pelo provisionamento.
    pub user: User,

    /// Evidência persistida nesta operação, sempre presente em caso de sucesso.
    pub verification: InstitutionalVerificationResult,

    /// Sugestão transitória do Graph, somente enquanto a conta estiver incompleta.
    /// Não integra a evidência persistida nem substitui o e-mail escolhido no Firebase.
    pub suggested_email: Option<String>,
}

/// Verifica identidade e elegibilidade, persiste a evidência e devolve a conta com sua verificação.
///
/// # Parâmetros
///
/// - `directory`: acesso ao perfil, tenant e participação em grupo Microsoft.
/// - `verifier`: validação do Firebase ID token para o projeto configurado.
/// - `repositories`: cadastro institucional e armazenamento da evidência.
/// - `firebase_token`: ID token Firebase sem prefixo `Bearer`.
/// - `microsoft_token`: access token Graph correspondente à mesma identidade.
///
/// # Processamento e persistência
///
/// Primeiro valida Firebase e interpreta o objeto Microsoft vinculado. Consulta
/// tenant, instituição e grupo, obtém o perfil com o vínculo correspondente e
/// confronta seu ID com o vínculo Firebase antes de persistir a evidência.
/// Nome e e-mail ausentes não impedem a verificação. Curso ausente ou em branco
/// produz acesso limitado, mesmo com participação confirmada no grupo estudantil;
/// `institution.status` não é usado como regra de acesso.
///
/// O prazo de 120 dias começa antes das consultas ao diretório. Somente respostas
/// conclusivas do grupo são persistidas. Uma negativa substitui a evidência anterior
/// se for mais recente e retorna um perfil não estudante; falhas de comunicação preservam
/// o registro existente sem estender sua validade. A ordem de atualização usa
/// `checked_at`; resultados concorrentes mais antigos não sobrescrevem os recentes.
/// Não há transação distribuída entre o Graph e o PostgreSQL. O usuário incompleto é
/// provisionado depois do confronto das identidades; uma falha na evidência pode
/// deixar a conta incompleta criada, sem conceder acesso. A repetição reutiliza seu ID.
///
/// # Retorno
///
/// Conta provisionada, perfil externo, nome de exibição do curso consultado no
/// catálogo e validade da evidência registrada. O relógio deve estar sincronizado
/// com os provedores e com as demais instâncias da aplicação.
///
/// # Erros
///
/// - Credencial inválida/expirada, objeto vinculado ausente ou identidades divergentes.
/// - `UnknownInstitution` quando o tenant não pertence ao cadastro.
/// - `InstitutionalVerificationRequired` se a verificação não substituiu
///   um registro com início igual ou posterior.
/// - `ProviderUnavailable` para falhas do diretório, inclusive ID de perfil inválido.
/// - `Internal` para falha de persistência; nesse caso não há resposta de sucesso.
///
/// O handler HTTP aplica seu próprio timeout. Cancelar a operação não equivale a
/// reverter uma escrita que o PostgreSQL já tenha concluído.
///
/// # Exemplos
///
/// O exemplo compila sem credenciais; executá-lo requer adaptadores configurados:
///
/// ```no_run
/// use backend::modules::identity::application::{
///     error::AuthenticationError,
///     ports::{IdentityTokenVerifier, InstitutionalDirectory, InstitutionRepository,
///         InstitutionalVerificationRepository, UserRepository},
///     services::authentication::verify_institutional_identity,
/// };
///
/// async fn verify<D, V, R>(directory: &D, verifier: &V, repositories: &R,
///     firebase_token: &str, microsoft_token: &str) -> Result<(), AuthenticationError>
/// where
///     D: InstitutionalDirectory,
///     V: IdentityTokenVerifier,
///     R: InstitutionRepository + InstitutionalVerificationRepository + UserRepository,
/// {
///     let result = verify_institutional_identity(
///         directory, verifier, repositories, firebase_token, microsoft_token,
///     ).await?;
///     assert!(result.verification.expires_at > chrono::Utc::now());
///     Ok(())
/// }
/// ```
pub async fn verify_institutional_identity(
    directory: &impl InstitutionalDirectory,
    verifier: &impl IdentityTokenVerifier,
    repositories: &(impl InstitutionRepository + InstitutionalVerificationRepository + UserRepository),
    firebase_token: &str,
    microsoft_token: &str,
) -> Result<InstitutionalAuthResult, AuthenticationError> {
    let identity = verifier.verify(firebase_token).await?;
    let expected_id = microsoft_object_id(&identity)?;

    // O TTL começa antes das consultas externas, sem incluir tempo adicional
    // de validade por atrasos na comunicação ou na persistência.
    let checked_at = Utc::now();

    let tenant_id = directory.get_tenant_id(microsoft_token).await?;

    let institution = repositories
        .find_by_microsoft_tenant_id(tenant_id)
        .await?
        .ok_or(AuthenticationError::UnknownInstitution)?;

    let is_student = directory
        .is_student_member(microsoft_token, institution.microsoft_student_group_id())
        .await?;

    let mut profile = directory.get_profile(microsoft_token, is_student).await?;
    let course_name = match profile.affiliation {
        InstitutionalAffiliation::Student { course_name } => Some(course_name),
        InstitutionalAffiliation::NonStudent => None,
    };

    profile.affiliation = InstitutionalAffiliation::from_directory(is_student, course_name);
    let actual_id =
        Uuid::parse_str(&profile.id).map_err(|_| AuthenticationError::ProviderUnavailable)?;

    if actual_id != expected_id {
        return Err(AuthenticationError::IdentityMismatch);
    }

    let user = repositories.provision(&identity.firebase_uid).await?;

    if user.status() == UserStatus::Inactive {
        return Err(AuthenticationError::AccountInactive);
    }

    let is_student_confirmed = matches!(
        profile.affiliation,
        InstitutionalAffiliation::Student { .. }
    );
    let course_to_save = match &profile.affiliation {
        InstitutionalAffiliation::Student { course_name } => Some(course_name.clone()),
        InstitutionalAffiliation::NonStudent => None,
    };

    let verification = InstitutionalVerification::new(
        user.id(),
        profile.name.clone(),
        course_to_save,
        institution.id(),
        actual_id,
        tenant_id,
        institution.microsoft_student_group_id(),
        is_student_confirmed,
        checked_at,
        checked_at + Duration::days(VERIFICATION_TTL_DAYS),
    )
    .map_err(|_| AuthenticationError::Internal)?;

    // Uma resposta negativa conclusiva também precisa substituir uma
    // confirmação estudantil anterior, atualizando o vínculo registrado.
    let saved = repositories.save(&verification).await?;

    if !saved {
        return Err(AuthenticationError::InstitutionalVerificationRequired);
    }

    let course_display_name = course_display_name(repositories, &verification).await?;

    let suggested_email = if user.status() == UserStatus::Incomplete {
        profile
            .mail
            .clone()
            .filter(|email| !email.trim().is_empty())
    } else {
        None
    };

    let expires_at = verification.expires_at();

    Ok(InstitutionalAuthResult {
        suggested_email,
        user,
        verification: InstitutionalVerificationResult {
            profile,
            course_display_name,
            institution,
            expires_at,
        },
    })
}

/// Usa a instituição e o curso da evidência para consultar o rótulo da oferta.
///
/// Sem curso confirmado ou sem oferta correspondente, retorna `None`. O nome
/// do Graph na evidência permanece disponível para identificar o vínculo.
pub(super) async fn course_display_name(
    repository: &impl InstitutionRepository,
    evidence: &InstitutionalVerification,
) -> Result<Option<String>, InstitutionRepositoryError> {
    if evidence.student_membership_confirmed()
        && let Some(name) = evidence.course_name().map(str::trim)
        && !name.is_empty()
    {
        return repository
            .find_course_display_name(evidence.institution_id(), name)
            .await;
    }

    Ok(None)
}

/// Autentica uma requisição usando evidência institucional já persistida.
///
/// # Parâmetros
///
/// - `verifier`: validação Firebase; pode atualizar as chaves públicas se necessário.
/// - `repository`: consulta da evidência vigente para o UID autenticado.
/// - `firebase_token`: ID token sem prefixo HTTP. Não recebe access token Microsoft.
///
/// # Retorno
///
/// UUID da conta CApp, UID Firebase, instituição e vínculo confirmado.
/// Confronta novamente o objeto vinculado e verifica a expiração após a consulta,
/// sem atualizar o registro ou prorrogar seu prazo. Não consulta o Graph nem cria
/// usuário interno. A identidade retornada não concede permissões administrativas.
///
/// # Erros
///
/// Propaga erros do verificador. Retorna `InvalidMicrosoftId` se o vínculo não puder
/// ser interpretado; `InstitutionalVerificationRequired` se não houver evidência
/// válida, se ela expirar durante a consulta ou se o objeto Microsoft divergir;
/// e `Internal` para falha de persistência. O caller HTTP limita o tempo total.
///
/// # Exemplos
///
/// ```no_run
/// use backend::modules::identity::application::{
///     error::AuthenticationError,
///     ports::{IdentityTokenVerifier, InstitutionalVerificationRepository},
///     services::authentication::authenticate_institutional_request,
/// };
/// use uuid::Uuid;
///
/// async fn authorize<V: IdentityTokenVerifier, R: InstitutionalVerificationRepository>(
///     verifier: &V, repository: &R, token: &str,
/// ) -> Result<Uuid, AuthenticationError> {
///     let identity = authenticate_institutional_request(verifier, repository, token).await?;
///     Ok(identity.user_id)
/// }
/// ```
pub async fn authenticate_institutional_request(
    verifier: &impl IdentityTokenVerifier,
    repository: &impl InstitutionalVerificationRepository,
    firebase_token: &str,
) -> Result<AuthenticatedIdentity, AuthenticationError> {
    let identity = verifier.verify(firebase_token).await?;
    let object_id = microsoft_object_id(&identity)?;

    let verification = repository
        .find_valid_by_firebase_uid(&identity.firebase_uid)
        .await?
        .ok_or(AuthenticationError::InstitutionalVerificationRequired)?;

    // Não reutiliza evidência de uma identidade Microsoft diferente.
    // Confere também a expiração após a conclusão da consulta.

    if verification.microsoft_object_id() != object_id || verification.expires_at() <= Utc::now() {
        return Err(AuthenticationError::InstitutionalVerificationRequired);
    }

    Ok(AuthenticatedIdentity {
        firebase_uid: identity.firebase_uid,
        user_id: verification.user_id(),
        institution_id: verification.institution_id(),
        student_membership_confirmed: verification.student_membership_confirmed(),
        course_name: verification.course_name().map(ToString::to_string),
    })
}

/// Interpreta o identificador Microsoft da identidade Firebase verificada.
///
/// # Erros
///
/// Retorna erro quando o identificador está ausente ou não é um UUID válido.
fn microsoft_object_id(identity: &VerifiedIdentity) -> Result<Uuid, AuthenticationError> {
    identity
        .microsoft_object_id
        .as_deref()
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or(AuthenticationError::InvalidMicrosoftId)
}

#[cfg(test)]
mod tests;
