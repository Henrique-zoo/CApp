//! Adaptador PostgreSQL e migrations usados pelo servidor e pelos testes.
//!
//! [`MIGRATOR`] incorpora `backend/migrations/` na compilação. O executável o aplica
//! antes de abrir a porta HTTP; a suíte BDD prepara a base-modelo antes da fixture.
//! [`PgDatabase`] encapsula o pool e recebe implementações de traits de repositório
//! nos módulos de negócio. Cada chamador administra seu próprio pool.

use sqlx::{PgPool, migrate::Migrator};
use uuid::Uuid;

use crate::modules::{
    demands::{
        application::{
            error::{AffiliationError, DemandRepositoryError},
            ports::{
                AcademicAffiliation, AcademicAffiliationPort, DemandCommentRepository,
                DemandFilter, DemandNotificationRepository, DemandRepository,
            },
        },
        domain::entities::{Demand, DemandComment, DemandNotification},
        infrastructure::{
            PostgresDemandCommentRepository, PostgresDemandNotificationRepository,
            PostgresDemandRepository,
        },
    },
    faq::{
        application::{
            error::FaqRepositoryError,
            ports::{CaManagementAccess, FaqFilter, FaqRepository},
        },
        domain::entities::faq_entry::FaqEntry,
        infrastructure::repository::PostgresFaqRepository,
    },
};

/// Migrations versionadas do backend, embutidas no binário.
///
/// A declaração não acessa o banco. O chamador deve executar [`Migrator::run`]
/// com o pool do ambiente que deseja preparar. A execução cria, se necessário,
/// a tabela de controle `_sqlx_migrations` e aplica somente versões pendentes.
/// Migrations já aplicadas têm seus checksums validados; alterações ou versões
/// ausentes são retornadas como [`sqlx::migrate::MigrateError`].
///
/// O lock de migrations do SQLx permanece habilitado para coordenar execuções
/// concorrentes no mesmo banco. Erros de conexão, permissão e execução SQL são
/// propagados ao chamador. O banco deve existir antes da chamada.
///
/// As migrations atuais criam `catalog_status`, `institution` e
/// `institutional_verification` e `app_user`, sem inserir instituições reais. A migration
/// de provisionamento associa as evidências antigas a contas incompletas.
/// Novos arquivos exigem recompilar o binário; `build.rs` observa o diretório
/// para que o Cargo detecte essas adições. A fixture BDD é aplicada separadamente.
///
/// # Exemplos
///
/// A execução exige um pool conectado ao PostgreSQL:
///
/// ```no_run
/// use backend::infrastructure::database::MIGRATOR;
///
/// # async fn prepare(pool: &sqlx::PgPool) -> Result<(), sqlx::migrate::MigrateError> {
/// MIGRATOR.run(pool).await?;
/// # Ok(())
/// # }
/// ```
pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
/// Acesso PostgreSQL compartilhado pelas implementações de repositório.
///
/// Clonar este tipo compartilha o mesmo pool de conexões.
#[derive(Debug, Clone)]
pub struct PgDatabase {
    /// Pool utilizado pelos adaptadores de persistência do backend.
    pub(crate) pool: PgPool,
}
impl PgDatabase {
    /// Encapsula um pool existente sem abrir conexões nem aplicar migrations.
    ///
    /// # Parâmetros
    ///
    /// - `pool`: handle SQLx conectado ou de conexão tardia, preparado pelo chamador.
    ///
    /// # Retorno
    ///
    /// Adaptador pronto para receber chamadas pelas traits dos módulos. Clonar o
    /// adaptador compartilha o pool; fechar qualquer handle afeta os demais. O tipo não
    /// cria transações, carrega dados ou verifica disponibilidade na construção.
    ///
    /// # Exemplos
    ///
    /// ```
    /// use backend::infrastructure::database::PgDatabase;
    /// use sqlx::postgres::PgPoolOptions;
    ///
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), sqlx::Error> {
    /// let pool = PgPoolOptions::new()
    ///     .connect_lazy("postgres://capp:capp@localhost:5432/capp")?;
    /// let database = PgDatabase::new(pool.clone());
    /// let _shared = database.clone();
    /// pool.close().await;
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Retorna uma referência ao pool de conexões compartilhado.
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}
#[async_trait::async_trait]
impl DemandRepository for PgDatabase {
    async fn create(&self, demand: &Demand) -> Result<(), DemandRepositoryError> {
        let repo = PostgresDemandRepository::new(self.pool.clone());
        DemandRepository::create(&repo, demand).await
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Demand>, DemandRepositoryError> {
        let repo = PostgresDemandRepository::new(self.pool.clone());
        repo.find_by_id(id).await
    }

    async fn list(&self, filter: &DemandFilter) -> Result<Vec<Demand>, DemandRepositoryError> {
        let repo = PostgresDemandRepository::new(self.pool.clone());
        repo.list(filter).await
    }

    async fn update(&self, demand: &Demand) -> Result<(), DemandRepositoryError> {
        let repo = PostgresDemandRepository::new(self.pool.clone());
        repo.update(demand).await
    }
}
#[async_trait::async_trait]
impl AcademicAffiliationPort for PgDatabase {
    async fn get_affiliation(
        &self,
        author_id: Uuid,
        academic_center_id: Uuid,
    ) -> Result<AcademicAffiliation, AffiliationError> {
        let repo = PostgresDemandRepository::new(self.pool.clone());
        repo.get_affiliation(author_id, academic_center_id).await
    }
}
#[async_trait::async_trait]
impl DemandCommentRepository for PgDatabase {
    async fn create(&self, comment: &DemandComment) -> Result<(), DemandRepositoryError> {
        let repo = PostgresDemandCommentRepository::new(self.pool.clone());
        repo.create(comment).await
    }

    async fn list_by_demand_id(
        &self,
        demand_id: Uuid,
    ) -> Result<Vec<DemandComment>, DemandRepositoryError> {
        let repo = PostgresDemandCommentRepository::new(self.pool.clone());
        repo.list_by_demand_id(demand_id).await
    }
}
#[async_trait::async_trait]
impl DemandNotificationRepository for PgDatabase {
    async fn create(&self, notification: &DemandNotification) -> Result<(), DemandRepositoryError> {
        let repo = PostgresDemandNotificationRepository::new(self.pool.clone());
        repo.create(notification).await
    }

    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<DemandNotification>, DemandRepositoryError> {
        let repo = PostgresDemandNotificationRepository::new(self.pool.clone());
        repo.find_by_id(id).await
    }

    async fn list_by_recipient(
        &self,
        recipient_user_id: Uuid,
        unread_only: bool,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Result<Vec<DemandNotification>, DemandRepositoryError> {
        let repo = PostgresDemandNotificationRepository::new(self.pool.clone());
        repo.list_by_recipient(recipient_user_id, unread_only, limit, offset)
            .await
    }

    async fn update(&self, notification: &DemandNotification) -> Result<(), DemandRepositoryError> {
        let repo = PostgresDemandNotificationRepository::new(self.pool.clone());
        repo.update(notification).await
    }
}
#[async_trait::async_trait]
impl FaqRepository for PgDatabase {
    async fn save(&self, entry: &FaqEntry) -> Result<(), FaqRepositoryError> {
        let repo = PostgresFaqRepository::new(self.pool.clone());
        repo.save(entry).await
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<FaqEntry>, FaqRepositoryError> {
        let repo = PostgresFaqRepository::new(self.pool.clone());
        repo.find_by_id(id).await
    }

    async fn find_by_academic_center_id(
        &self,
        academic_center_id: Uuid,
    ) -> Result<Vec<FaqEntry>, FaqRepositoryError> {
        let repo = PostgresFaqRepository::new(self.pool.clone());
        repo.find_by_academic_center_id(academic_center_id).await
    }

    async fn find_by_academic_center_id_with_filter(
        &self,
        academic_center_id: Uuid,
        filter: &FaqFilter,
    ) -> Result<Vec<FaqEntry>, FaqRepositoryError> {
        let repo = PostgresFaqRepository::new(self.pool.clone());
        repo.find_by_academic_center_id_with_filter(academic_center_id, filter)
            .await
    }

    async fn list_categories_by_academic_center_id(
        &self,
        academic_center_id: Uuid,
    ) -> Result<Vec<String>, FaqRepositoryError> {
        let repo = PostgresFaqRepository::new(self.pool.clone());
        repo.list_categories_by_academic_center_id(academic_center_id)
            .await
    }

    async fn check_ca_management_access(
        &self,
        academic_center_id: Uuid,
        user_id: Uuid,
    ) -> Result<CaManagementAccess, FaqRepositoryError> {
        let repo = PostgresFaqRepository::new(self.pool.clone());
        repo.check_ca_management_access(academic_center_id, user_id)
            .await
    }

    async fn update(&self, entry: &FaqEntry) -> Result<(), FaqRepositoryError> {
        let repo = PostgresFaqRepository::new(self.pool.clone());
        repo.update(entry).await
    }

    async fn delete(&self, id: &Uuid) -> Result<bool, FaqRepositoryError> {
        let repo = PostgresFaqRepository::new(self.pool.clone());
        repo.delete(id).await
    }
}
