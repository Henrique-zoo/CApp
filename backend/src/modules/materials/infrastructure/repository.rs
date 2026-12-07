//! Persistência e autorização transacional dos materiais de um CA.
//!
//! A conta Firebase chega com UUID interno e objeto Microsoft, usados para
//! relacionar a evidência estudantil vigente à instituição e ao CA. A capacidade
//! de publicar vem da atribuição específica de publicador de materiais ou do
//! cargo vigente da gestão do CA.
//!
//! O PostgreSQL confirma metadados, idempotência e classificação. O serviço
//! grava os PDFs no storage antes de confirmar os metadados. Na publicação
//! ou reclassificação, a consulta trava as linhas relevantes e reavalia a
//! validade do vínculo pelo relógio do banco antes de escrever.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    infrastructure::database::PgDatabase,
    modules::materials::{
        application::{
            ports::{
                MaterialAccount, MaterialCenter, MaterialDiscipline, MaterialFile,
                MaterialRepository, Publication, PublishedMaterial,
            },
            services::MaterialError,
        },
        domain::entities::{StudyMaterial, StudyMaterialContent},
    },
};

/// Junções comuns para encontrar o CA da instituição confirmada para a conta.
const ELIGIBLE_CENTERS: &str = "
    FROM academic_center c
    JOIN institution i ON i.id = c.institution_id
    JOIN institutional_verification v ON v.institution_id = i.id AND v.user_id = $1
    JOIN app_user u ON u.id = v.user_id";

/// Critérios de estado, tempo e compatibilidade da evidência com a configuração atual.
const ELIGIBLE_ACCOUNT: &str = "
    WHERE c.status = 'active' AND i.status = 'active' AND u.status <> 'inactive'
      AND v.student_membership_confirmed AND v.microsoft_object_id = $2
      AND v.microsoft_tenant_id = i.microsoft_tenant_id
      AND v.microsoft_student_group_id = i.microsoft_student_group_id
      AND v.checked_at <= clock_timestamp() AND v.expires_at > clock_timestamp()";

/// Concessão de materiais em um cargo da gestão ativa do CA.
const MATERIAL_ROLE_GRANT: &str = "
    EXISTS (
        SELECT 1 FROM academic_center_mandate m
        JOIN academic_center_role_assignment a
          ON a.management_id = m.management_id AND a.academic_center_id = c.id
        JOIN academic_center_role r
          ON r.id = a.role_id AND r.academic_center_id = c.id
        WHERE m.academic_center_id = c.id AND m.status = 'active'
          AND a.user_id = u.id AND a.is_active AND r.archived_at IS NULL
          AND 'materials:manage' = ANY(r.permissions)
    )";

/// Antes dos cargos obrigatórios, a autoria mantém as permissões de gestão.
const LEGACY_CREATOR_GRANT: &str = "
    (COALESCE(c.created_by_id = u.id, FALSE) AND NOT EXISTS (
        SELECT 1 FROM academic_center_role r
        WHERE r.academic_center_id = c.id AND r.is_mandatory
    ))";

/// Linha persistida com metadados, variante do conteúdo e disciplina original para idempotência.
#[derive(sqlx::FromRow)]
struct MaterialRow {
    id: Uuid,
    ca_id: Uuid,
    author_id: Uuid,
    discipline_id: Uuid,
    publication_discipline_id: Option<Uuid>,
    title: String,
    description: String,
    kind: String,
    external_url: Option<String>,
    file_name: Option<String>,
    file_size: Option<i32>,
    file_sha256: Option<Vec<u8>>,
    status: String,
    created_at: DateTime<Utc>,
}

impl TryFrom<MaterialRow> for PublishedMaterial {
    type Error = MaterialError;

    /// Reconstitui a publicação a partir da linha, conferindo a variante do conteúdo.
    ///
    /// Campos incompatíveis com o tipo gravado, digest fora do tamanho esperado ou
    /// dados inválidos para a entidade são tratados como falha de persistência.
    fn try_from(row: MaterialRow) -> Result<Self, Self::Error> {
        let invalid = || MaterialError::Persistence;
        let (content, file) = match row.kind.as_str() {
            "external_link" => (
                StudyMaterialContent::external_link(row.external_url.ok_or_else(invalid)?)
                    .map_err(|_| invalid())?,
                None,
            ),
            "file" => (
                StudyMaterialContent::file(row.id),
                Some(MaterialFile {
                    name: row.file_name.ok_or_else(invalid)?,
                    size: row.file_size.ok_or_else(invalid)?,
                    sha256: row
                        .file_sha256
                        .ok_or_else(invalid)?
                        .try_into()
                        .map_err(|_| invalid())?,
                }),
            ),
            _ => return Err(invalid()),
        };
        let material = StudyMaterial::new(
            row.id,
            row.ca_id,
            row.discipline_id,
            row.author_id,
            row.title,
            row.description,
            content,
            row.status.parse().map_err(|_| invalid())?,
            row.created_at,
        )
        .map_err(|_| invalid())?;
        Ok(Self { material, file })
    }
}

impl PgDatabase {
    /// Calcula os CAs acessíveis e a indicação de publicação para a conta e o filtro.
    ///
    /// Ordena pelo nome e usa o UUID para desempate. Uma lista vazia indica que
    /// nenhum CA corresponde à evidência vigente e aos filtros.
    async fn eligible_material_centers(
        &self,
        account: MaterialAccount,
        ca_id: Option<Uuid>,
    ) -> Result<Vec<MaterialCenter>, MaterialError> {
        let query = format!(
            "SELECT c.id, c.name,
                    (p.ca_id IS NOT NULL OR {MATERIAL_ROLE_GRANT} OR {LEGACY_CREATOR_GRANT})
             {ELIGIBLE_CENTERS}
             LEFT JOIN academic_center_material_publisher p ON p.ca_id = c.id AND p.account_id = u.id
             {ELIGIBLE_ACCOUNT} AND ($3::uuid IS NULL OR c.id = $3) ORDER BY c.name, c.id"
        );
        let rows: Vec<(Uuid, String, bool)> = sqlx::query_as(&query)
            .bind(account.id)
            .bind(account.microsoft_object_id)
            .bind(ca_id)
            .fetch_all(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(rows
            .into_iter()
            .map(|(id, name, can_publish)| MaterialCenter {
                id,
                name,
                can_publish,
            })
            .collect())
    }
}

#[async_trait]
impl MaterialRepository for PgDatabase {
    async fn centers(
        &self,
        account: MaterialAccount,
    ) -> Result<Vec<MaterialCenter>, MaterialError> {
        self.eligible_material_centers(account, None).await
    }

    async fn center(
        &self,
        account: MaterialAccount,
        ca_id: Uuid,
    ) -> Result<MaterialCenter, MaterialError> {
        self.eligible_material_centers(account, Some(ca_id))
            .await?
            .into_iter()
            .next()
            .ok_or(MaterialError::Forbidden)
    }

    async fn disciplines(&self, ca_id: Uuid) -> Result<Vec<MaterialDiscipline>, MaterialError> {
        let rows: Vec<(Uuid, String)> = sqlx::query_as(
            "SELECT id, name FROM academic_center_discipline WHERE ca_id = $1 ORDER BY name, id",
        )
        .bind(ca_id)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;
        Ok(rows
            .into_iter()
            .map(|(id, name)| MaterialDiscipline { id, name })
            .collect())
    }

    async fn require_discipline(&self, ca_id: Uuid, id: Uuid) -> Result<(), MaterialError> {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT FROM academic_center_discipline WHERE ca_id = $1 AND id = $2)",
        )
        .bind(ca_id)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(db_error)?;
        exists.then_some(()).ok_or(MaterialError::InvalidDiscipline)
    }

    /// Grava a publicação no escopo CA, conta e chave de idempotência.
    ///
    /// Após revalidar publicador e disciplina sob bloqueio, uma colisão da chave
    /// recupera o registro anterior. O pedido repetido é comparado à disciplina
    /// original, ainda que a publicação tenha sido reclassificada. Se o conteúdo
    /// divergir, devolve conflito. A transação confirma somente um registro.
    async fn publish(
        &self,
        account: MaterialAccount,
        request_id: Uuid,
        value: PublishedMaterial,
    ) -> Result<Publication, MaterialError> {
        let material = &value.material;
        if account.id != material.author_id() || !material.is_published() {
            return Err(MaterialError::Invalid);
        }
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let expiry = lock_publisher(&mut tx, account, material.ca_id()).await?;
        lock_discipline(&mut tx, material.ca_id(), material.discipline_id()).await?;
        let now = publication_time(&mut tx, expiry).await?;

        let file = value.file.as_ref();
        let created = sqlx::query_as::<_, MaterialRow>(
            "INSERT INTO study_material
                (id, ca_id, author_id, discipline_id, title, description, kind, external_url, file_name,
                 file_size, file_sha256, status, created_at, request_id)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 'published', $12, $13)
             ON CONFLICT (ca_id, author_id, request_id) DO NOTHING RETURNING *"
        ).bind(material.id()).bind(material.ca_id()).bind(account.id).bind(material.discipline_id())
            .bind(material.title()).bind(material.description()).bind(material.kind().as_str())
            .bind(material.content().external_url()).bind(file.map(|file| &file.name))
            .bind(file.map(|file| file.size)).bind(file.map(|file| file.sha256.as_slice()))
            .bind(now).bind(request_id).fetch_optional(&mut *tx).await.map_err(db_error)?;

        let publication = if let Some(row) = created {
            Publication {
                value: row.try_into()?,
                created: true,
            }
        } else {
            let row = sqlx::query_as::<_, MaterialRow>(
                "SELECT * FROM study_material WHERE ca_id = $1 AND author_id = $2 AND request_id = $3"
            ).bind(material.ca_id()).bind(account.id).bind(request_id)
                .fetch_one(&mut *tx).await.map_err(db_error)?;
            let original_discipline = row.publication_discipline_id.unwrap_or(row.discipline_id);
            let existing: PublishedMaterial = row.try_into()?;
            if !existing.material.is_published()
                || original_discipline != material.discipline_id()
                || existing.material.title() != material.title()
                || existing.material.description() != material.description()
                || existing.material.kind() != material.kind()
                || existing.material.content().external_url() != material.content().external_url()
                || existing.file != value.file
            {
                return Err(MaterialError::Conflict);
            }
            Publication {
                value: existing,
                created: false,
            }
        };
        tx.commit().await.map_err(db_error)?;
        Ok(publication)
    }

    /// Atualiza a classificação preservando a disciplina da publicação original.
    ///
    /// O acesso e a disciplina nova são verificados na mesma transação da escrita.
    /// Preservar a disciplina original permite reconhecer tentativas idempotentes
    /// feitas com o pedido inicial.
    async fn change_discipline(
        &self,
        account: MaterialAccount,
        ca_id: Uuid,
        material_id: Uuid,
        discipline_id: Uuid,
    ) -> Result<PublishedMaterial, MaterialError> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let expiry = lock_publisher(&mut tx, account, ca_id).await?;
        lock_discipline(&mut tx, ca_id, discipline_id).await?;
        sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM study_material
             WHERE ca_id = $1 AND id = $2 AND status = 'published' FOR NO KEY UPDATE",
        )
        .bind(ca_id)
        .bind(material_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?
        .ok_or(MaterialError::NotFound)?;
        publication_time(&mut tx, expiry).await?;

        let material = sqlx::query_as::<_, MaterialRow>(
            "UPDATE study_material
             SET publication_discipline_id = COALESCE(publication_discipline_id, discipline_id),
                 discipline_id = $3
             WHERE ca_id = $1 AND id = $2 RETURNING *",
        )
        .bind(ca_id)
        .bind(material_id)
        .bind(discipline_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(db_error)?
        .try_into()?;
        tx.commit().await.map_err(db_error)?;
        Ok(material)
    }

    async fn list(
        &self,
        ca_id: Uuid,
        discipline_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<PublishedMaterial>, MaterialError> {
        sqlx::query_as::<_, MaterialRow>(
            "SELECT * FROM study_material WHERE ca_id = $1 AND status = 'published'
             AND ($2::uuid IS NULL OR discipline_id = $2)
             ORDER BY created_at DESC, id DESC LIMIT $3 OFFSET $4",
        )
        .bind(ca_id)
        .bind(discipline_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?
        .into_iter()
        .map(TryInto::try_into)
        .collect()
    }

    async fn find(&self, ca_id: Uuid, id: Uuid) -> Result<PublishedMaterial, MaterialError> {
        sqlx::query_as::<_, MaterialRow>(
            "SELECT * FROM study_material WHERE ca_id = $1 AND id = $2 AND status = 'published'",
        )
        .bind(ca_id)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?
        .ok_or(MaterialError::NotFound)?
        .try_into()
    }
}

/// Trava as linhas da autorização com FOR SHARE e retorna a expiração da evidência.
///
/// A conta, o CA, a instituição, a evidência e a concessão de publicação
/// permanecem estáveis durante a operação. Ausência de acesso retorna Forbidden.
async fn lock_publisher(
    connection: &mut PgConnection,
    account: MaterialAccount,
    ca_id: Uuid,
) -> Result<DateTime<Utc>, MaterialError> {
    let query = format!(
        "WITH eligible AS MATERIALIZED (
             SELECT c.id AS ca_id, u.id AS account_id, c.created_by_id, v.expires_at
             {ELIGIBLE_CENTERS} {ELIGIBLE_ACCOUNT} AND c.id = $3
             FOR SHARE OF c, i, u, v
         ), publisher AS MATERIALIZED (
             SELECT e.expires_at FROM eligible e
             JOIN academic_center_material_publisher p
               ON p.ca_id = e.ca_id AND p.account_id = e.account_id
             FOR SHARE OF p
         ), role_grant AS MATERIALIZED (
             SELECT e.expires_at FROM eligible e
             JOIN academic_center_mandate m
               ON m.academic_center_id = e.ca_id AND m.status = 'active'
             JOIN academic_center_role_assignment a
               ON a.management_id = m.management_id AND a.academic_center_id = e.ca_id
             JOIN academic_center_role r
               ON r.id = a.role_id AND r.academic_center_id = e.ca_id
             WHERE a.user_id = e.account_id AND a.is_active
               AND r.archived_at IS NULL AND 'materials:manage' = ANY(r.permissions)
             FOR SHARE OF m, a, r
         )
         SELECT expires_at FROM publisher
         UNION ALL SELECT expires_at FROM role_grant
         UNION ALL
         SELECT e.expires_at FROM eligible e
         WHERE e.created_by_id = e.account_id AND NOT EXISTS (
             SELECT 1 FROM academic_center_role r
             WHERE r.academic_center_id = e.ca_id AND r.is_mandatory
         )
         LIMIT 1"
    );
    sqlx::query_scalar(&query)
        .bind(account.id)
        .bind(account.microsoft_object_id)
        .bind(ca_id)
        .fetch_optional(connection)
        .await
        .map_err(db_error)?
        .ok_or(MaterialError::Forbidden)
}

/// Confere e protege o vínculo da disciplina de destino contra exclusão enquanto a escrita usa sua chave.
async fn lock_discipline(
    connection: &mut PgConnection,
    ca_id: Uuid,
    discipline_id: Uuid,
) -> Result<(), MaterialError> {
    sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM academic_center_discipline WHERE ca_id = $1 AND id = $2 FOR KEY SHARE",
    )
    .bind(ca_id)
    .bind(discipline_id)
    .fetch_optional(connection)
    .await
    .map_err(db_error)?
    .ok_or(MaterialError::InvalidDiscipline)?;
    Ok(())
}

/// Consulta o relógio real do PostgreSQL depois de adquirir os bloqueios.
///
/// Se a evidência venceu durante a espera, rejeita a gravação. O instante
/// válido serve de marca temporal para a operação.
async fn publication_time(
    connection: &mut PgConnection,
    expiry: DateTime<Utc>,
) -> Result<DateTime<Utc>, MaterialError> {
    let now = sqlx::query_scalar("SELECT clock_timestamp()")
        .fetch_one(connection)
        .await
        .map_err(db_error)?;
    if expiry <= now {
        return Err(MaterialError::Forbidden);
    }
    Ok(now)
}

/// Registra o diagnóstico SQL e distingue indisponibilidade de conexão de falha de persistência.
fn db_error(error: sqlx::Error) -> MaterialError {
    tracing::error!(%error, "Falha PostgreSQL no módulo de materiais");
    match error {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            MaterialError::StorageUnavailable
        }
        _ => MaterialError::Persistence,
    }
}
