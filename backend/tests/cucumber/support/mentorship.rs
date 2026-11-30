//! Estado e acesso ao banco dos cenários de configuração do apadrinhamento.
//!
//! Os steps exercitam o serviço de configuração real sobre o PostgreSQL do
//! cenário, com a autorização provisória (criador do programa ou do CA) e sem
//! dublês. A camada HTTP é verificada à parte em `tests/integration/http`.
//! O estado deste módulo pertence a um único cenário e nasce vazio.

use backend::{
    infrastructure::database::PgDatabase,
    modules::mentorship::{
        application::{
            commands::{ConfigureProgram, CreateProgram},
            error::ProgramError,
            ports::MentorshipProgramRepository,
            queries::GetProgramConfiguration,
            services::{ConfiguredProgram, ProgramConfigurationService},
        },
        domain::{
            MatchingStrategy,
            entities::{MentorshipProgram, program::ProgramConfig},
        },
        infrastructure::ProvisionalMentorshipAuthorization,
    },
};
use chrono::{TimeZone, Utc};
use sqlx::PgPool;
use uuid::Uuid;

/// Serviço de configuração ligado aos adaptadores PostgreSQL do cenário.
pub(crate) type ConfigurationService =
    ProgramConfigurationService<PgDatabase, ProvisionalMentorshipAuthorization>;

/// Atores, programa e resultado da última tentativa de configuração.
#[derive(Debug, Default)]
pub(crate) struct MentorshipScenario {
    /// Quem criou o CA e o programa; é o gestor com permissão.
    pub(crate) owner: Option<Uuid>,
    /// Quem executa a próxima operação, com ou sem permissão.
    pub(crate) actor: Option<Uuid>,
    /// CA do programa do cenário.
    pub(crate) ca_id: Option<Uuid>,
    /// Programa do cenário.
    pub(crate) program_id: Option<Uuid>,
    /// Programa como estava antes da última tentativa de alteração.
    pub(crate) baseline: Option<MentorshipProgram>,
    /// Resultado da última tentativa de reconfiguração.
    pub(crate) outcome: Option<Result<ConfiguredProgram, ProgramError>>,
    /// Resultado da última consulta da configuração.
    pub(crate) consulted: Option<Result<MentorshipProgram, ProgramError>>,
}

/// Monta o serviço sobre o pool do cenário.
pub(crate) fn service(pool: &PgPool) -> ConfigurationService {
    let database = PgDatabase::new(pool.clone());

    ProgramConfigurationService::new(
        database.clone(),
        ProvisionalMentorshipAuthorization::new(database),
    )
}

/// Configuração inicial dos cenários: manual, dois padrinhos, outros cursos aceitos.
pub(crate) fn initial_config() -> ProgramConfig {
    ProgramConfig {
        name: "Apadrinhamento 2026.1".into(),
        matching_strategy: MatchingStrategy::Manual,
        mentors_per_mentee: 2,
        allow_other_courses: true,
        starts_at: Utc.with_ymd_and_hms(2026, 3, 1, 12, 0, 0).unwrap(),
        ends_at: Some(Utc.with_ymd_and_hms(2026, 7, 1, 12, 0, 0).unwrap()),
    }
}

/// Configuração equivalente à gravada no programa.
pub(crate) fn config_of(program: &MentorshipProgram) -> ProgramConfig {
    ProgramConfig {
        name: program.name().to_owned(),
        matching_strategy: program.matching_strategy(),
        mentors_per_mentee: program.mentors_per_mentee(),
        allow_other_courses: program.allow_other_courses(),
        starts_at: program.starts_at(),
        ends_at: program.ends_at(),
    }
}

/// Insere uma conta interna sem perfil.
pub(crate) async fn insert_user(pool: &PgPool) -> Uuid {
    let id = Uuid::new_v4();

    sqlx::query("INSERT INTO app_user (id, firebase_uid) VALUES ($1, $2)")
        .bind(id)
        .bind(id.to_string())
        .execute(pool)
        .await
        .expect("a conta de teste deveria ser inserida");
    id
}

/// Insere uma instituição e um CA criado por `created_by`.
pub(crate) async fn insert_center(pool: &PgPool, created_by: Uuid) -> Uuid {
    let institution_id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO institution (id, name, microsoft_tenant_id, microsoft_student_group_id) \
         VALUES ($1, 'Instituição do apadrinhamento', $2, $3)",
    )
    .bind(institution_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .execute(pool)
    .await
    .expect("a instituição de teste deveria ser inserida");

    let ca_id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO academic_center (id, institution_id, created_by_id, name) \
         VALUES ($1, $2, $3, 'CA do apadrinhamento')",
    )
    .bind(ca_id)
    .bind(institution_id)
    .bind(created_by)
    .execute(pool)
    .await
    .expect("o CA de teste deveria ser inserido");
    ca_id
}

impl MentorshipScenario {
    /// Cria o CA, o gestor e o programa em rascunho com a configuração inicial.
    ///
    /// # Panics
    ///
    /// Se o banco ou o serviço recusarem a preparação do cenário.
    pub(crate) async fn prepare_program(&mut self, pool: &PgPool) {
        let owner = insert_user(pool).await;
        let ca_id = insert_center(pool, owner).await;
        let program = service(pool)
            .create(CreateProgram {
                actor: owner,
                ca_id,
                config: initial_config(),
            })
            .await
            .expect("o programa inicial deveria ser criado");

        self.owner = Some(owner);
        self.ca_id = Some(ca_id);
        self.program_id = Some(program.id());
        self.baseline = Some(program);
    }

    /// Identificador do programa preparado.
    ///
    /// # Panics
    ///
    /// Se o cenário ainda não preparou o programa.
    pub(crate) fn program_id(&self) -> Uuid {
        self.program_id
            .expect("o programa de apadrinhamento deveria estar configurado")
    }

    /// Quem executa a operação.
    ///
    /// # Panics
    ///
    /// Se nenhum step definiu o ator do cenário.
    pub(crate) fn actor(&self) -> Uuid {
        self.actor
            .expect("o cenário deveria definir quem altera a configuração")
    }

    /// Lê o programa como está gravado agora, sem passar pela autorização.
    ///
    /// # Panics
    ///
    /// Se o programa não existir ou a leitura falhar.
    pub(crate) async fn stored(&self, pool: &PgPool) -> MentorshipProgram {
        PgDatabase::new(pool.clone())
            .find(self.program_id())
            .await
            .expect("a leitura do programa deveria funcionar")
            .expect("o programa deveria existir")
    }

    /// Reconfigura o programa como o ator do cenário e guarda o resultado.
    ///
    /// `change` parte da configuração gravada e aplica a alteração pedida.
    /// A fotografia anterior fica em [`Self::baseline`] para comparação.
    ///
    /// # Panics
    ///
    /// Se o programa não existir ou o cenário não tiver ator.
    pub(crate) async fn reconfigure(
        &mut self,
        pool: &PgPool,
        change: impl FnOnce(&mut ProgramConfig),
    ) {
        let before = self.stored(pool).await;
        let mut config = config_of(&before);
        change(&mut config);

        let result = service(pool)
            .configure(ConfigureProgram {
                actor: self.actor(),
                program_id: self.program_id(),
                config,
            })
            .await;

        self.baseline = Some(before);
        self.outcome = Some(result);
    }

    /// Lê a configuração pelo caso de uso, na identidade do ator.
    ///
    /// # Panics
    ///
    /// Se o cenário não tiver ator ou programa.
    pub(crate) async fn read_as_actor(
        &self,
        pool: &PgPool,
    ) -> Result<MentorshipProgram, ProgramError> {
        service(pool)
            .get_configuration(GetProgramConfiguration {
                actor: self.actor(),
                program_id: self.program_id(),
            })
            .await
    }

    /// Resultado da última reconfiguração.
    ///
    /// # Panics
    ///
    /// Se nenhuma tentativa foi feita no cenário.
    pub(crate) fn outcome(&self) -> &Result<ConfiguredProgram, ProgramError> {
        self.outcome
            .as_ref()
            .expect("o cenário deveria ter tentado alterar a configuração")
    }
}
