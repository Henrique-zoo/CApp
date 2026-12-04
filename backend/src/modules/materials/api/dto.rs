//! Representação HTTP dos pedidos e respostas de materiais acadêmicos.
//!
//! O cliente envia os mesmos metadados para link e PDF. A variante do conteúdo
//! define como a aplicação obtém o material. Na leitura, o PDF expõe nome e
//! tamanho, enquanto o storage, os hashes e os bytes ficam fora da resposta JSON.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::materials::application::{
    ports::{MaterialCenter, MaterialDiscipline, PublishedMaterial},
    services::{MaterialInput, MaterialUpload},
};

/// Filtro opcional para consultar as capacidades de um CA conhecido.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CenterQuery {
    /// CA cujo contexto é solicitado. Omitir lista todos os acessíveis.
    pub academic_center_id: Option<Uuid>,
}

/// Metadados JSON da parte metadata de uma publicação multipart.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct MetadataDto {
    /// Título exibido no catálogo.
    title: String,
    /// Resumo do conteúdo.
    description: String,
    /// Disciplina selecionada dentro do CA da URL.
    discipline_id: Uuid,
}

impl From<MetadataDto> for MaterialInput {
    fn from(value: MetadataDto) -> Self {
        Self {
            title: value.title,
            description: value.description,
            discipline_id: value.discipline_id,
        }
    }
}

/// Pedido JSON que associa os metadados ao endereço externo do material.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct LinkRequestDto {
    /// Título exibido no catálogo.
    title: String,
    /// Resumo do conteúdo.
    description: String,
    /// Disciplina selecionada dentro do CA da URL.
    discipline_id: Uuid,
    /// Endereço externo oferecido pelo publicador.
    content: LinkDto,
}

/// Conteúdo aceito na variante JSON da publicação.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum LinkDto {
    ExternalLink { url: String },
}

impl From<LinkRequestDto> for (MaterialInput, MaterialUpload) {
    fn from(value: LinkRequestDto) -> Self {
        let LinkDto::ExternalLink { url } = value.content;
        (
            MaterialInput {
                title: value.title,
                description: value.description,
                discipline_id: value.discipline_id,
            },
            MaterialUpload::Link(url),
        )
    }
}

/// CA acessível e capacidades informativas exibidas no catálogo.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CenterDto {
    /// Identificador usado nas rotas do catálogo.
    id: Uuid,
    /// Nome de exibição do CA.
    name: String,
    /// Capacidade de publicar consultada para a conta atual.
    can_publish: bool,
    /// Indica que a publicação de PDFs está disponível para essa conta.
    can_upload_pdf: bool,
}

impl CenterDto {
    /// Combina a permissão de publicação com a disponibilidade de armazenamento de PDF.
    pub(super) fn new(center: MaterialCenter, has_storage: bool) -> Self {
        Self {
            id: center.id,
            name: center.name,
            can_publish: center.can_publish,
            can_upload_pdf: center.can_publish && has_storage,
        }
    }
}

/// Disciplina de um CA que pode ser usada na classificação ou no filtro.
#[derive(Serialize)]
pub(super) struct DisciplineDto {
    id: Uuid,
    name: String,
}

impl From<MaterialDiscipline> for DisciplineDto {
    fn from(value: MaterialDiscipline) -> Self {
        Self {
            id: value.id,
            name: value.name,
        }
    }
}

/// Metadados e conteúdo de uma publicação, suficientes para abrir o link ou pedir o PDF.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MaterialDto {
    /// Identificador no catálogo e na rota de download.
    id: Uuid,
    /// CA proprietário da publicação.
    ca_id: Uuid,
    /// Classificação atual dentro do CA.
    discipline_id: Uuid,
    /// Título informado pelo publicador.
    title: String,
    /// Descrição publicada.
    description: String,
    /// Instante de publicação.
    created_at: DateTime<Utc>,
    /// Link ou metadados para pedir o arquivo.
    content: ContentDto,
}

#[derive(Serialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
/// Distingue um destino externo de um arquivo servido por uma rota autenticada.
enum ContentDto {
    ExternalLink { url: String },
    File { file_name: String, size_bytes: i32 },
}

impl From<PublishedMaterial> for MaterialDto {
    /// Expõe o conteúdo compatível com os dados validados pela aplicação.
    ///
    /// # Panics
    ///
    /// Se a publicação estiver sem metadados de arquivo e sem URL externa. Os
    /// adaptadores que reconstituem a publicação validam essa relação.
    fn from(published: PublishedMaterial) -> Self {
        let material = published.material;
        let content = match published.file {
            Some(file) => ContentDto::File {
                file_name: file.name,
                size_bytes: file.size,
            },
            None => ContentDto::ExternalLink {
                url: material
                    .content()
                    .external_url()
                    .expect("publicação com link ou arquivo")
                    .to_owned(),
            },
        };
        Self {
            id: material.id(),
            ca_id: material.ca_id(),
            discipline_id: material.discipline_id(),
            title: material.title().to_owned(),
            description: material.description().to_owned(),
            created_at: material.created_at(),
            content,
        }
    }
}

/// Filtros e paginação aplicados à lista de publicações do CA da rota.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ListQuery {
    /// Disciplina a filtrar, quando informada.
    pub(super) discipline_id: Option<Uuid>,
    /// Quantidade de registros solicitada.
    pub(super) limit: Option<u32>,
    /// Quantidade de registros a pular, com zero na primeira página.
    #[serde(default)]
    pub(super) offset: u32,
}

/// Identificador da disciplina de destino para reclassificar um material existente.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct DisciplineUpdate {
    /// Disciplina do CA a atribuir ao material.
    pub(super) discipline_id: Uuid,
}

/// Resultados publicados e posição a solicitar para avançar, quando houver mais itens.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MaterialPage {
    /// Publicações correspondentes à página solicitada.
    pub(super) items: Vec<MaterialDto>,
    /// Offset para a próxima página, quando existem mais resultados.
    pub(super) next_offset: Option<u32>,
}
