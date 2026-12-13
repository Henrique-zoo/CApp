//! Coordena as credenciais das autoridades e a publicação do manifesto.
//!
//! A designação associa uma conta à eleição e determina o papel que o servidor
//! espera na prova assinada. As credenciais são reunidas durante a preparação.
//! A comissão publica quando todas estão disponíveis. Os bloqueios da porta de
//! persistência protegem esse estado de registros e publicações concorrentes.

use super::super::{
    board::BoardError,
    ports::{PreparationRepository, PreparationSigner, PreparationTransaction},
    preparation::{AuthorityAssignment, AuthorityRegistrationProof},
};
use crate::modules::elections::domain::{
    entities::authority::AuthorityRole,
    identifiers::{AccountId, ElectionId},
};

/// Recupera a designação de `account` na `election` para orientar o aplicativo.
///
/// A resposta indica a etapa de preparação e os dados já registrados dessa
/// autoridade. Propaga eleição desconhecida, falta de designação e falhas
/// de leitura.
pub async fn assignment(
    repository: &impl PreparationRepository,
    election: ElectionId,
    account: AccountId,
) -> Result<AuthorityAssignment, BoardError> {
    repository.assignment(election, account).await
}

/// Confere e registra a prova assinada de uma autoridade antes da abertura.
///
/// `election` e `account` vêm da rota e da sessão. Sob bloqueio, o serviço
/// confronta a prova com o ID e o papel designados e pede ao `signer` a
/// verificação da credencial. Reenvio idêntico devolve a designação existente.
///
/// # Erros
///
/// Rejeita janela encerrada, ausência ou divergência de designação, prova
/// inválida e tentativa de substituir uma credencial já aceita.
pub async fn register_authority(
    repository: &impl PreparationRepository,
    signer: &impl PreparationSigner,
    election: ElectionId,
    account: AccountId,
    proof: &AuthorityRegistrationProof,
) -> Result<AuthorityAssignment, BoardError> {
    let (preparation, transaction) = repository.lock_preparation(election, account).await?;
    if preparation.now >= *preparation.period.starts_at() {
        return Err(BoardError::VotingEnded);
    }
    let authority = preparation
        .authorities
        .iter()
        .find(|authority| authority.account == account)
        .ok_or(BoardError::AuthorityNotAssigned)?;
    if proof.election != election
        || proof.authority.id() != authority.id
        || proof.authority.role() != authority.role
        || authority.role == AuthorityRole::Server
    {
        return Err(BoardError::AuthorityNotAssigned);
    }
    let credential = signer.verify_credential(proof)?;

    if let Some(previous) = &authority.credential {
        if previous != &credential {
            return Err(BoardError::ShareAlreadyAccepted);
        }
        drop(transaction);
    } else {
        transaction
            .save_credential(authority.id, &credential)
            .await?;
    }
    repository.assignment(election, account).await
}

/// Publica o manifesto para a comissão designada após receber todas as credenciais.
///
/// A transação confere novamente a designação, o prazo e a completude da
/// preparação. O `signer` monta a publicação a partir do estado bloqueado.
/// Repetições após a publicação devolvem a designação com o manifesto existente.
///
/// # Erros
///
/// Rejeita conta fora da comissão, preparação incompleta, prazo vencido e falhas
/// ao montar ou persistir a publicação.
pub async fn publish_manifest(
    repository: &impl PreparationRepository,
    signer: &impl PreparationSigner,
    election: ElectionId,
    account: AccountId,
) -> Result<AuthorityAssignment, BoardError> {
    let current = repository.assignment(election, account).await?;
    if current.role != "commission" {
        return Err(BoardError::AuthorityNotAssigned);
    }
    if current.manifest_hash.is_some() {
        return Ok(current);
    }
    let locked = repository.lock_preparation(election, account).await;
    let (preparation, transaction) = match locked {
        Err(BoardError::AlreadyExists) => return repository.assignment(election, account).await,
        other => other?,
    };
    if !preparation.authorities.iter().any(|authority| {
        authority.role == AuthorityRole::Commission && authority.account == account
    }) {
        return Err(BoardError::AuthorityNotAssigned);
    }
    if preparation.automated {
        return Err(BoardError::SlateRegistrationOpen);
    }
    if preparation.now >= *preparation.period.starts_at() {
        return Err(BoardError::VotingEnded);
    }
    if preparation
        .slate_registration_ends_at
        .is_some_and(|deadline| preparation.now < deadline)
    {
        return Err(BoardError::SlateRegistrationOpen);
    }
    if preparation
        .authorities
        .iter()
        .any(|authority| authority.credential.is_none())
    {
        return Err(BoardError::PreparationIncomplete);
    }

    let publication = signer.prepare_publication(&preparation)?;
    transaction.publish(&publication).await?;
    repository.assignment(election, account).await
}

/// Publica no início da votação com as credenciais registradas na inscrição.
pub async fn publish_automatically(
    repository: &impl PreparationRepository,
    signer: &impl PreparationSigner,
    election: ElectionId,
    commission: AccountId,
) -> Result<(), BoardError> {
    let (preparation, transaction) = match repository.lock_preparation(election, commission).await {
        Err(BoardError::AlreadyExists) => return Ok(()),
        other => other?,
    };
    if !preparation.automated
        || preparation.now < *preparation.period.starts_at()
        || preparation.now >= *preparation.period.ends_at()
    {
        return Ok(());
    }
    if !preparation
        .authorities
        .iter()
        .any(|a| matches!(a.role, AuthorityRole::Slate(_)))
        || preparation
            .authorities
            .iter()
            .any(|a| a.credential.is_none())
    {
        return Ok(());
    }
    let publication = signer.prepare_publication(&preparation)?;
    transaction.publish(&publication).await
}
