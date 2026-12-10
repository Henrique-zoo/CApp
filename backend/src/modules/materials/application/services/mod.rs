//! Coordena a publicação e o acesso ao acervo acadêmico de um CA.
//!
//! As leituras autorizam a conta no contexto antes de devolver metadados ou
//! bytes. A escrita recebe o conteúdo já separado pelo adaptador HTTP, valida
//! texto, disciplinas, link ou PDF e delega a confirmação ao repositório.
//! O armazenamento privado é uma porta própria, usada somente para arquivos.

use chrono::Utc;
use sha2::{Digest, Sha256};
use url::Url;
use uuid::Uuid;

use super::ports::{
    MaterialAccount, MaterialCenter, MaterialDiscipline, MaterialFile, MaterialRepository,
    MaterialStorage, Publication, PublishedMaterial,
};
use crate::modules::materials::domain::entities::{
    StudyMaterial, StudyMaterialContent, StudyMaterialStatus,
};

/// Limite de bytes do PDF, antes do encapsulamento multipart.
pub const MAX_PDF_BYTES: usize = 10 * 1024 * 1024;

/// Falhas públicas dos casos de uso.
#[derive(Debug, thiserror::Error)]
pub enum MaterialError {
    /// Entrada inválida.
    #[error("Dados de material inválidos.")]
    Invalid,
    /// URL fora da política de links externos.
    #[error("Endereço externo inválido.")]
    InvalidLink,
    /// Disciplina ausente no catálogo do CA.
    #[error("Disciplina incompatível com o Centro Acadêmico.")]
    InvalidDiscipline,
    /// PDF fora dos formatos aceitos.
    #[error("O arquivo deve ser um PDF válido.")]
    InvalidPdf,
    /// PDF acima do limite.
    #[error("O PDF ultrapassa o limite de 10 MiB.")]
    TooLarge,
    /// Conta sem acesso ou capacidade de publicação.
    #[error("Acesso a materiais não permitido neste Centro Acadêmico.")]
    Forbidden,
    /// Material indisponível no contexto informado.
    #[error("Material publicado não encontrado neste Centro Acadêmico.")]
    NotFound,
    /// Repetição de chave de publicação com outro conteúdo.
    #[error("Esta chave de publicação já foi usada para outro material.")]
    Conflict,
    /// Dependência temporariamente indisponível.
    #[error("Armazenamento de materiais temporariamente indisponível.")]
    StorageUnavailable,
    /// Erro interno de persistência.
    #[error("Ocorreu uma falha interna ao processar o material.")]
    Persistence,
}

/// Metadados enviados pelo autor.
pub struct MaterialInput {
    /// Título da publicação.
    pub title: String,
    /// Descrição exibida nos detalhes.
    pub description: String,
    /// Disciplina selecionada.
    pub discipline_id: Uuid,
}

/// Um dos conteúdos admitidos para publicação.
pub enum MaterialUpload {
    /// Endereço externo HTTP(S).
    Link(String),
    /// Nome de apresentação e corpo do PDF.
    Pdf(String, Vec<u8>),
}

/// Paginação da consulta de materiais publicados.
pub struct PublishedPage {
    /// Materiais visíveis na página.
    pub items: Vec<PublishedMaterial>,
    /// Próxima posição, se houver outra página.
    pub next_offset: Option<u32>,
}

/// Lista os contextos acessíveis para a conta autenticada.
pub async fn centers(
    repository: &impl MaterialRepository,
    account: MaterialAccount,
    ca_id: Option<Uuid>,
) -> Result<Vec<MaterialCenter>, MaterialError> {
    if let Some(ca_id) = ca_id {
        return Ok(vec![repository.center(account, ca_id).await?]);
    }

    repository.centers(account).await
}

/// Lista disciplinas do CA após autorizar a navegação nesse contexto.
pub async fn disciplines(
    repository: &impl MaterialRepository,
    account: MaterialAccount,
    ca_id: Uuid,
) -> Result<Vec<MaterialDiscipline>, MaterialError> {
    repository.center(account, ca_id).await?;
    repository.disciplines(ca_id).await
}

/// Lista somente materiais publicados no CA, com filtro opcional de disciplina.
pub async fn list(
    repository: &impl MaterialRepository,
    account: MaterialAccount,
    ca_id: Uuid,
    discipline_id: Option<Uuid>,
    limit: u32,
    offset: u32,
) -> Result<PublishedPage, MaterialError> {
    if !(1..=100).contains(&limit) {
        return Err(MaterialError::Invalid);
    }
    repository.center(account, ca_id).await?;
    if let Some(id) = discipline_id {
        repository.require_discipline(ca_id, id).await?;
    }
    let mut items = repository
        .list(
            ca_id,
            discipline_id,
            i64::from(limit) + 1,
            i64::from(offset),
        )
        .await?;
    let next_offset = if items.len() > limit as usize {
        items.pop();
        offset.checked_add(limit)
    } else {
        None
    };
    Ok(PublishedPage { items, next_offset })
}

/// Recupera os detalhes de uma publicação no contexto consultado.
pub async fn details(
    repository: &impl MaterialRepository,
    account: MaterialAccount,
    ca_id: Uuid,
    id: Uuid,
) -> Result<PublishedMaterial, MaterialError> {
    repository.center(account, ca_id).await?;
    repository.find(ca_id, id).await
}

/// Verifica a concessão para o CA de destino antes de receber conteúdo.
pub async fn authorize_publication(
    repository: &impl MaterialRepository,
    account: MaterialAccount,
    ca_id: Uuid,
) -> Result<(), MaterialError> {
    if repository.center(account, ca_id).await?.can_publish {
        Ok(())
    } else {
        Err(MaterialError::Forbidden)
    }
}

/// Valida o conteúdo e publica em nome de `account` no contexto `ca_id`.
///
/// `input` reúne metadados e disciplina e `upload` carrega o link ou o PDF.
/// Para arquivos, a aplicação valida o PDF e grava o conteúdo por digest no
/// storage antes de avançar para a transação de metadados. Uma falha de
/// persistência após essa etapa pode deixar um arquivo sem publicação.
///
/// # Retorno
///
/// Publicação confirmada, indicando se a chave `request_id` gerou uma entrada
/// nova ou recuperou uma publicação anterior.
///
/// # Erros
///
/// Propaga falta de permissão, disciplina ou conteúdo inválidos, conflito de
/// idempotência e falhas do storage ou PostgreSQL.
pub async fn publish(
    repository: &impl MaterialRepository,
    storage: Option<&dyn MaterialStorage>,
    account: MaterialAccount,
    ca_id: Uuid,
    request_id: Uuid,
    input: MaterialInput,
    upload: MaterialUpload,
) -> Result<Publication, MaterialError> {
    authorize_publication(repository, account, ca_id).await?;
    repository
        .require_discipline(ca_id, input.discipline_id)
        .await?;
    let id = Uuid::new_v4();
    let (content, file, bytes) = match upload {
        MaterialUpload::Link(url) => {
            let url = validate_link(&url)?;
            let content =
                StudyMaterialContent::external_link(url).map_err(|_| MaterialError::InvalidLink)?;
            (content, None, None)
        }
        MaterialUpload::Pdf(name, bytes) => {
            let name = name.trim();
            if name.is_empty()
                || name.chars().count() > 255
                || name
                    .chars()
                    .any(|c| c.is_control() || c == '/' || c == '\\')
                || !name.to_ascii_lowercase().ends_with(".pdf")
            {
                return Err(MaterialError::InvalidPdf);
            }
            validate_pdf(&bytes)?;
            let file = MaterialFile {
                name: name.to_owned(),
                size: bytes.len() as i32,
                sha256: Sha256::digest(&bytes).into(),
            };
            (StudyMaterialContent::file(id), Some(file), Some(bytes))
        }
    };

    if input.title.trim().chars().count() > 200
        || input.description.trim().chars().count() > 5000
        || input.title.contains('\0')
        || input.description.contains('\0')
    {
        return Err(MaterialError::Invalid);
    }
    let material = StudyMaterial::new(
        id,
        ca_id,
        input.discipline_id,
        account.id,
        input.title,
        input.description,
        content,
        StudyMaterialStatus::Published,
        Utc::now(),
    )
    .map_err(|_| MaterialError::Invalid)?;

    if let (Some(file), Some(bytes)) = (&file, bytes) {
        storage
            .ok_or(MaterialError::StorageUnavailable)?
            .put(ca_id, file, &bytes)
            .await
            .map_err(storage_error)?;
    }
    repository
        .publish(account, request_id, PublishedMaterial { material, file })
        .await
}

/// Muda a disciplina de uma publicação dentro do seu CA.
pub async fn change_discipline(
    repository: &impl MaterialRepository,
    account: MaterialAccount,
    ca_id: Uuid,
    material_id: Uuid,
    discipline_id: Uuid,
) -> Result<PublishedMaterial, MaterialError> {
    repository
        .change_discipline(account, ca_id, material_id, discipline_id)
        .await
}

/// Lê os metadados e os bytes de um PDF publicado no CA identificado.
///
/// Autoriza o acesso antes de abrir o arquivo. Link, CA ou material
/// indisponível são tratados pelo fluxo de consulta. Para um PDF, storage
/// ausente, erro de leitura ou conteúdo inconsistente impedem o download.
pub async fn download(
    repository: &impl MaterialRepository,
    storage: Option<&dyn MaterialStorage>,
    account: MaterialAccount,
    ca_id: Uuid,
    id: Uuid,
) -> Result<(MaterialFile, Vec<u8>), MaterialError> {
    let published = details(repository, account, ca_id, id).await?;
    let file = published.file.ok_or(MaterialError::NotFound)?;
    let bytes = storage
        .ok_or(MaterialError::StorageUnavailable)?
        .read(ca_id, &file)
        .await
        .map_err(storage_error)?;
    Ok((file, bytes))
}

fn storage_error(error: std::io::Error) -> MaterialError {
    tracing::warn!(kind = ?error.kind(), "Falha no armazenamento de PDF");
    MaterialError::StorageUnavailable
}

fn validate_link(value: &str) -> Result<&str, MaterialError> {
    let value = value.trim();
    let (scheme, rest) = value.split_once("://").ok_or(MaterialError::InvalidLink)?;
    if value.chars().count() > 2048
        || value
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
        || !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
        || rest.starts_with(['/', '?', '#'])
        || rest
            .split(['/', '?', '#'])
            .next()
            .is_some_and(|host| host.contains('@'))
    {
        return Err(MaterialError::InvalidLink);
    }
    let parsed = Url::parse(value).map_err(|_| MaterialError::InvalidLink)?;
    if parsed.host().is_none() || !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(MaterialError::InvalidLink);
    }
    Ok(value)
}

pub(crate) fn validate_pdf(bytes: &[u8]) -> Result<(), MaterialError> {
    if bytes.len() > MAX_PDF_BYTES {
        return Err(MaterialError::TooLarge);
    }
    // Conferência estrutural limitada aos bytes recebidos, sem extrair objetos
    // comprimidos nem executar o conteúdo do documento.
    let valid_header = bytes.starts_with(b"%PDF-")
        && bytes.get(5..9).is_some_and(|version| {
            matches!(version[0], b'1' | b'2')
                && version[1] == b'.'
                && version[2].is_ascii_digit()
                && matches!(version[3], b'\r' | b'\n')
        });
    let end = bytes.trim_ascii_end().strip_suffix(b"%%EOF");
    let xref = end.and_then(|end| {
        let marker = end.windows(9).rposition(|part| part == b"startxref")?;
        let offset = std::str::from_utf8(end.get(marker + 9..)?.trim_ascii()).ok()?;
        if offset.is_empty() || !offset.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let offset: usize = offset.parse().ok()?;
        (offset < marker).then(|| &end[offset..marker])
    });
    let valid_xref = xref.is_some_and(|part| {
        if part.starts_with(b"xref\n") || part.starts_with(b"xref\r") {
            return part.windows(7).any(|word| word == b"trailer");
        }
        has_xref_stream(part)
    });
    if valid_header && valid_xref {
        Ok(())
    } else {
        Err(MaterialError::InvalidPdf)
    }
}

fn has_xref_stream(mut part: &[u8]) -> bool {
    let is_integer =
        |token: Option<&[u8]>| token.is_some_and(|word| word.iter().all(u8::is_ascii_digit));
    if !is_integer(next_pdf_token(&mut part))
        || !is_integer(next_pdf_token(&mut part))
        || next_pdf_token(&mut part) != Some(b"obj")
        || next_pdf_token(&mut part) != Some(b"<<")
    {
        return false;
    }

    let mut depth = 1;
    let mut follows_type = false;
    let mut is_xref = false;
    while let Some(token) = next_pdf_token(&mut part) {
        // Somente o dicionário externo define o tipo do fluxo.
        if depth == 1 && token == b">>" {
            return is_xref && next_pdf_token(&mut part) == Some(b"stream");
        }
        is_xref |= follows_type && pdf_name_is(token, b"XRef");
        follows_type = depth == 1 && pdf_name_is(token, b"Type");
        match token {
            b"<<" | b"[" => depth += 1,
            b">>" | b"]" if depth > 1 => depth -= 1,
            b">>" | b"]" => return false,
            _ => {}
        }
    }
    false
}

fn next_pdf_token<'a>(input: &mut &'a [u8]) -> Option<&'a [u8]> {
    while let Some((&first, rest)) = input.split_first() {
        let length = match first {
            byte if pdf_whitespace(byte) => {
                *input = rest;
                continue;
            }
            b'%' => {
                let end = rest
                    .iter()
                    .position(|&byte| matches!(byte, b'\r' | b'\n'))?;
                *input = &rest[end..];
                continue;
            }
            b'<' if rest.starts_with(b"<") => 2,
            b'>' if rest.starts_with(b">") => 2,
            b'<' => rest.iter().position(|&byte| byte == b'>')? + 2,
            b'(' => pdf_literal_string_length(rest)? + 1,
            byte if byte != b'/' && pdf_delimiter(byte) => 1,
            _ => {
                1 + rest
                    .iter()
                    .take_while(|&&byte| !pdf_whitespace(byte) && !pdf_delimiter(byte))
                    .count()
            }
        };
        let (token, remaining) = input.split_at(length);
        *input = remaining;
        return Some(token);
    }
    None
}

fn pdf_whitespace(byte: u8) -> bool {
    matches!(byte, b'\0' | b'\t' | b'\n' | b'\x0C' | b'\r' | b' ')
}

fn pdf_delimiter(byte: u8) -> bool {
    matches!(
        byte,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

fn pdf_literal_string_length(bytes: &[u8]) -> Option<usize> {
    let mut depth = 1;
    let mut bytes = bytes.iter().enumerate();
    while let Some((index, &byte)) = bytes.next() {
        match byte {
            b'\\' => {
                bytes.next()?;
            }
            b'(' => depth += 1,
            b')' if depth == 1 => return Some(index + 1),
            b')' => depth -= 1,
            _ => {}
        }
    }
    None
}

fn pdf_name_is(token: &[u8], expected: &[u8]) -> bool {
    let Some(mut name) = token.strip_prefix(b"/") else {
        return false;
    };
    for &byte in expected {
        let (actual, rest) = match name {
            [b'#', high, low, rest @ ..] => {
                let (Some(high), Some(low)) = (
                    char::from(*high).to_digit(16),
                    char::from(*low).to_digit(16),
                ) else {
                    return false;
                };
                (((high << 4) | low) as u8, rest)
            }
            [actual, rest @ ..] => (*actual, rest),
            [] => return false,
        };
        if actual != byte {
            return false;
        }
        name = rest;
    }
    name.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pdf_with_xref_stream(dictionary: &str, stream: &str) -> Vec<u8> {
        format!(
            "%PDF-1.7\n1 0 obj\n<< {dictionary} /Size 2 /W [1 1 1] /Length {} >>\nstream\n{stream}\nendstream\nendobj\nstartxref\n9\n%%EOF\n",
            stream.len()
        )
        .into_bytes()
    }

    fn pdf_with_size(size: usize) -> Vec<u8> {
        let mut pdf = b"%PDF-1.4\n".to_vec();
        let tail = b"xref\n0 1\n0000000000 65535 f \ntrailer\n<< /Size 1 >>\nstartxref\n9\n%%EOF\n";
        pdf.extend_from_slice(tail);
        pdf.resize(size, b'\n');
        pdf
    }

    #[test]
    fn links_need_an_absolute_http_address() {
        assert_eq!(
            validate_link(" https://exemplo.edu.br/a ").unwrap(),
            "https://exemplo.edu.br/a"
        );
        for link in [
            "",
            "sem-url",
            "https:/exemplo.edu",
            "https:///exemplo.edu",
            "https://a b.edu",
            "https://a@b.edu",
            "file:///etc/passwd",
            "javascript:alert(1)",
        ] {
            assert!(
                matches!(validate_link(link), Err(MaterialError::InvalidLink)),
                "{link}"
            );
        }
    }

    #[test]
    fn validates_pdf_structure_and_inclusive_size_limit() {
        assert!(validate_pdf(&pdf_with_size(MAX_PDF_BYTES)).is_ok());
        assert!(matches!(
            validate_pdf(&pdf_with_size(MAX_PDF_BYTES + 1)),
            Err(MaterialError::TooLarge)
        ));
        assert!(matches!(
            validate_pdf(b"%PDF-1.4\nexecutable\n%%EOF"),
            Err(MaterialError::InvalidPdf)
        ));
    }

    #[test]
    fn accepts_xref_stream_type_after_a_long_comment() {
        let dictionary = format!("% {}\r\n/Type % tipo do fluxo\n/XRef", "a".repeat(4200));
        assert!(validate_pdf(&pdf_with_xref_stream(&dictionary, "xref data")).is_ok());
        assert!(
            validate_pdf(&pdf_with_xref_stream(
                "/Note (stream >> com parênteses \\(\\)) /Ty#70e /X#52ef",
                "xref data",
            ))
            .is_ok()
        );
    }

    #[test]
    fn requires_xref_type_in_the_stream_dictionary() {
        for dictionary in [
            "/Type /Other % /Type /XRef\n",
            "/Type /Other /Note (texto com /Type /XRef)",
            "/Type /Other /Extra << /Type /XRef >>",
            "/Type /XRefOther",
        ] {
            let pdf = pdf_with_xref_stream(dictionary, "/Type /XRef");
            assert!(matches!(validate_pdf(&pdf), Err(MaterialError::InvalidPdf)));
        }
    }
}
