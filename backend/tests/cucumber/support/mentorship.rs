//! Estado e acesso ao banco dos cenários de configuração, de inscrição e de
//! pareamento manual do apadrinhamento.
//!
//! Os steps exercitam os serviços de configuração, de inscrição e de pareamento
//! reais sobre o
//! PostgreSQL do cenário, com a autorização provisória (criador do programa ou do
//! CA), a verificação estudantil gravada no banco e sem dublês. A camada HTTP é verificada à parte em `tests/integration/http`.
//! O estado deste módulo pertence a um único cenário e nasce vazio.

use backend::{
    infrastructure::database::PgDatabase,
    modules::mentorship::{
        application::{
            commands::{
                AssignPairing, CloseProgram, ConfigureProgram, CreateProgram, EnrollParticipant,
                LeaveProgram, OpenProgram, RemoveParticipant,
            },
            error::ProgramError,
            ports::{
                MentorshipParticipantRepository, MentorshipProgramRepository, PairingSummary,
                ParticipantSummary,
            },
            queries::{GetProgramConfiguration, ListOpenPrograms, ListPairings, ListParticipants},
            services::{
                ConfiguredProgram, ManualPairingService, ParticipantEnrollmentService,
                ProgramConfigurationService,
            },
        },
        domain::{
            MatchingStrategy, MentorshipParticipantRole, MentorshipProgramStatus,
            entities::{
                MentorshipMatch, MentorshipParticipant, MentorshipProgram, program::ProgramConfig,
            },
        },
        infrastructure::{AcademicCenterMentorshipAuthorization, VerifiedCourseLookup},
    },
};
use chrono::{DateTime, TimeZone, Utc};
use sqlx::PgPool;
use uuid::Uuid;

/// Serviço de configuração ligado aos adaptadores PostgreSQL do cenário.
pub(crate) type ConfigurationService =
    ProgramConfigurationService<PgDatabase, AcademicCenterMentorshipAuthorization>;

/// Serviço de inscrição ligado aos adaptadores PostgreSQL do cenário.
pub(crate) type EnrollmentService = ParticipantEnrollmentService<
    PgDatabase,
    PgDatabase,
    VerifiedCourseLookup,
    AcademicCenterMentorshipAuthorization,
>;

/// Serviço de pareamento manual ligado aos adaptadores PostgreSQL do cenário.
pub(crate) type PairingService =
    ManualPairingService<PgDatabase, AcademicCenterMentorshipAuthorization>;

/// Instante das operações de pareamento, depois das inscrições e dentro da vigência.
pub(crate) fn pairing_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 4, 2, 12, 0, 0).unwrap()
}

/// Instante das operações de inscrição, dentro da vigência da configuração inicial.
pub(crate) fn enrollment_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 4, 1, 12, 0, 0).unwrap()
}

/// Atores, programa e resultados das últimas operações do cenário.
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
    /// Pessoa que se inscreve, sai ou consulta os programas abertos.
    pub(crate) candidate: Option<Uuid>,
    /// Inscrição do calouro criado por `existem um calouro e um veterano ...`.
    pub(crate) mentee: Option<MentorshipParticipant>,
    /// Inscrição do veterano criado por `existem um calouro e um veterano ...`.
    pub(crate) mentor: Option<MentorshipParticipant>,
    /// Resultado da última tentativa de inscrição da pessoa.
    pub(crate) enrollment: Option<Result<MentorshipParticipant, ProgramError>>,
    /// Resultado da última saída da pessoa.
    pub(crate) leaving: Option<Result<MentorshipParticipant, ProgramError>>,
    /// Resultado da última listagem de participantes.
    pub(crate) listing: Option<Result<Vec<ParticipantSummary>, ProgramError>>,
    /// Resultado da última retirada de participante pelo gestor.
    pub(crate) removal: Option<Result<MentorshipParticipant, ProgramError>>,
    /// Resultado da última consulta de programas abertos da pessoa.
    pub(crate) open_programs: Option<Result<Vec<MentorshipProgram>, ProgramError>>,
    /// Padrinho (inscrição) escolhido pela gestão no pareamento manual.
    pub(crate) selected_mentor: Option<Uuid>,
    /// Resultado de cada tentativa de pareamento manual, na ordem em que ocorreram.
    pub(crate) pairings: Vec<Result<MentorshipMatch, ProgramError>>,
    /// Quantos vínculos o programa tinha antes da última tentativa de pareamento.
    pub(crate) pairings_before: Option<i64>,
}

/// Monta o serviço sobre o pool do cenário.
pub(crate) fn service(pool: &PgPool) -> ConfigurationService {
    let database = PgDatabase::new(pool.clone());

    ProgramConfigurationService::new(
        database.clone(),
        AcademicCenterMentorshipAuthorization::new(database),
    )
}

/// Monta o serviço de inscrição sobre o pool do cenário.
pub(crate) fn enrollment_service(pool: &PgPool) -> EnrollmentService {
    let database = PgDatabase::new(pool.clone());

    ParticipantEnrollmentService::new(
        database.clone(),
        database.clone(),
        VerifiedCourseLookup::new(database.clone()),
        AcademicCenterMentorshipAuthorization::new(database),
    )
}

/// Monta o serviço de pareamento manual sobre o pool do cenário.
pub(crate) fn pairing_service(pool: &PgPool) -> PairingService {
    let database = PgDatabase::new(pool.clone());

    ManualPairingService::new(
        database.clone(),
        AcademicCenterMentorshipAuthorization::new(database),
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
        MentorshipProgramRepository::find(&PgDatabase::new(pool.clone()), self.program_id())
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

    /// CA do programa preparado.
    ///
    /// # Panics
    ///
    /// Se o cenário ainda não preparou o programa.
    pub(crate) fn ca_id(&self) -> Uuid {
        self.ca_id
            .expect("o programa de apadrinhamento deveria estar configurado")
    }

    /// Gestor que criou o CA e o programa.
    ///
    /// # Panics
    ///
    /// Se o cenário ainda não preparou o programa.
    pub(crate) fn owner(&self) -> Uuid {
        self.owner
            .expect("o programa de apadrinhamento deveria estar configurado")
    }

    /// Pessoa do cenário que se inscreve ou consulta.
    ///
    /// # Panics
    ///
    /// Se nenhum step criou a pessoa.
    pub(crate) fn candidate(&self) -> Uuid {
        self.candidate
            .expect("o cenário deveria definir a pessoa que se inscreve")
    }

    /// Abre o programa como gestor.
    ///
    /// # Panics
    ///
    /// Se o programa não puder ser aberto.
    pub(crate) async fn open_program(&self, pool: &PgPool) {
        service(pool)
            .open(OpenProgram {
                actor: self.owner(),
                program_id: self.program_id(),
            })
            .await
            .expect("o programa deveria ser aberto");
    }

    /// Abre e encerra o programa como gestor.
    ///
    /// # Panics
    ///
    /// Se o programa não puder ser aberto ou encerrado.
    pub(crate) async fn close_program(&self, pool: &PgPool) {
        self.open_program(pool).await;
        service(pool)
            .close(CloseProgram {
                actor: self.owner(),
                program_id: self.program_id(),
            })
            .await
            .expect("o programa deveria ser encerrado");
    }

    /// Liga ou desliga o alcance multicurso como gestor, sem tocar no resultado
    /// de `reconfigure`.
    ///
    /// # Panics
    ///
    /// Se a reconfiguração for recusada.
    pub(crate) async fn set_allow_other_courses(&self, pool: &PgPool, allow: bool) {
        let mut config = config_of(&self.stored(pool).await);
        config.allow_other_courses = allow;
        service(pool)
            .configure(ConfigureProgram {
                actor: self.owner(),
                program_id: self.program_id(),
                config,
            })
            .await
            .expect("a reconfiguração do gestor deveria ser aceita");
    }

    /// Faz o CA do programa representar `course`.
    ///
    /// # Panics
    ///
    /// Se o curso não puder ser gravado.
    pub(crate) async fn represent_course(&self, pool: &PgPool, course: &str) {
        sqlx::query(
            "INSERT INTO academic_center_course (academic_center_id, course_name)
             SELECT $1, $2
             WHERE NOT EXISTS (
                 SELECT 1 FROM academic_center_course
                 WHERE academic_center_id = $1 AND course_name = $2
             )",
        )
        .bind(self.ca_id())
        .bind(course)
        .execute(pool)
        .await
        .expect("o curso representado deveria ser inserido");
    }

    /// Cria uma conta com verificação estudantil válida no curso, perante a
    /// instituição do CA do programa.
    ///
    /// # Panics
    ///
    /// Se a conta ou a verificação não puderem ser gravadas.
    pub(crate) async fn insert_student(&self, pool: &PgPool, course: &str) -> Uuid {
        let user = insert_user(pool).await;

        sqlx::query(
            "INSERT INTO institutional_verification
                 (user_id, microsoft_object_id, institution_id, microsoft_tenant_id,
                  microsoft_student_group_id, student_membership_confirmed, course_name,
                  checked_at, expires_at)
             SELECT $1, $1, i.id, i.microsoft_tenant_id, i.microsoft_student_group_id,
                    true, $3, now() - interval '2 hours', now() + interval '1 hour'
             FROM academic_center c JOIN institution i ON i.id = c.institution_id
             WHERE c.id = $2",
        )
        .bind(user)
        .bind(self.ca_id())
        .bind(course)
        .execute(pool)
        .await
        .expect("a verificação estudantil deveria ser inserida");
        user
    }

    /// Inscreve `user` como o próprio ator, no instante padrão dos cenários.
    pub(crate) async fn enroll(
        &self,
        pool: &PgPool,
        user: Uuid,
        role: MentorshipParticipantRole,
    ) -> Result<MentorshipParticipant, ProgramError> {
        enrollment_service(pool)
            .enroll(EnrollParticipant {
                actor: user,
                program_id: self.program_id(),
                role,
                now: enrollment_time(),
            })
            .await
    }

    /// Inscreve a pessoa do cenário e guarda o resultado.
    pub(crate) async fn enroll_candidate(
        &mut self,
        pool: &PgPool,
        role: MentorshipParticipantRole,
    ) {
        let result = self.enroll(pool, self.candidate(), role).await;
        self.enrollment = Some(result);
    }

    /// A pessoa do cenário sai do programa; guarda o resultado.
    pub(crate) async fn leave_candidate(&mut self, pool: &PgPool) {
        let result = enrollment_service(pool)
            .leave(LeaveProgram {
                actor: self.candidate(),
                program_id: self.program_id(),
                now: enrollment_time(),
            })
            .await;
        self.leaving = Some(result);
    }

    /// Lista os participantes como o ator do cenário; guarda o resultado.
    pub(crate) async fn list_as_actor(
        &mut self,
        pool: &PgPool,
        role: Option<MentorshipParticipantRole>,
    ) {
        let result = enrollment_service(pool)
            .list_participants(ListParticipants {
                actor: self.actor(),
                program_id: self.program_id(),
                role,
                status: None,
            })
            .await;
        self.listing = Some(result);
    }

    /// Retira `participant_id` do programa como o ator do cenário; guarda o resultado.
    pub(crate) async fn remove_as_actor(&mut self, pool: &PgPool, participant_id: Uuid) {
        let result = enrollment_service(pool)
            .remove(RemoveParticipant {
                actor: self.actor(),
                program_id: self.program_id(),
                participant_id,
                now: enrollment_time(),
            })
            .await;
        self.removal = Some(result);
    }

    /// A pessoa consulta os programas abertos do CA; guarda o resultado.
    pub(crate) async fn list_open_programs_of_candidate(&mut self, pool: &PgPool) {
        let result = enrollment_service(pool)
            .list_open_programs(ListOpenPrograms {
                actor: self.candidate(),
                ca_id: self.ca_id(),
                now: enrollment_time(),
            })
            .await;
        self.open_programs = Some(result);
    }

    /// Inscrição como está gravada agora, sem passar pela autorização.
    ///
    /// # Panics
    ///
    /// Se a leitura falhar.
    pub(crate) async fn stored_participation(
        &self,
        pool: &PgPool,
        user: Uuid,
    ) -> Option<MentorshipParticipant> {
        PgDatabase::new(pool.clone())
            .find_by_user(self.program_id(), user)
            .await
            .expect("a leitura da inscrição deveria funcionar")
    }

    /// Quantas inscrições existem no programa do cenário.
    ///
    /// # Panics
    ///
    /// Se a contagem falhar.
    pub(crate) async fn participant_count(&self, pool: &PgPool) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM mentorship_participant WHERE program_id = $1")
            .bind(self.program_id())
            .fetch_one(pool)
            .await
            .expect("a contagem de inscrições deveria funcionar")
    }

    /// Curso do vínculo acadêmico usado pela inscrição, como está gravado.
    ///
    /// # Panics
    ///
    /// Se o vínculo não existir.
    pub(crate) async fn enrollment_course(
        &self,
        pool: &PgPool,
        participant: &MentorshipParticipant,
    ) -> String {
        sqlx::query_scalar(
            "SELECT course_name FROM academic_enrollment WHERE id = $1 AND user_id = $2",
        )
        .bind(participant.enrollment_id())
        .bind(participant.user_id())
        .fetch_one(pool)
        .await
        .expect("o vínculo acadêmico da inscrição deveria existir")
    }

    // --- Pareamento manual (§ 9.2) ---------------------------------------------------

    /// Garante um programa aberto com um calouro de Medicina e um veterano de
    /// curso representado pelo CA, ambos inscritos pelo serviço de inscrição.
    ///
    /// Idempotente: só abre o programa se ainda estiver em rascunho e só inscreve
    /// quem ainda não foi inscrito pelo cenário.
    ///
    /// # Panics
    ///
    /// Se o programa não puder ser aberto ou as inscrições forem recusadas.
    pub(crate) async fn ensure_enrolled_pair(&mut self, pool: &PgPool) {
        if self.stored(pool).await.status() == MentorshipProgramStatus::Draft {
            self.open_program(pool).await;
        }
        self.represent_course(pool, "Ciência da Computação").await;
        if self.mentee.is_none() {
            let user = self.insert_student(pool, "Medicina").await;
            self.mentee = Some(
                self.enroll(pool, user, MentorshipParticipantRole::Calouro)
                    .await
                    .expect("a inscrição do calouro deveria ser aceita"),
            );
        }
        if self.mentor.is_none() {
            let user = self.insert_student(pool, "Ciência da Computação").await;
            self.mentor = Some(
                self.enroll(pool, user, MentorshipParticipantRole::Veterano)
                    .await
                    .expect("a inscrição do veterano deveria ser aceita"),
            );
        }
    }

    /// Inscrição do calouro preparada pelo cenário.
    ///
    /// # Panics
    ///
    /// Se o calouro ainda não foi inscrito.
    pub(crate) fn mentee_id(&self) -> Uuid {
        self.mentee.as_ref().expect("calouro inscrito").id()
    }

    /// Inscrição do veterano preparada pelo cenário.
    ///
    /// # Panics
    ///
    /// Se o veterano ainda não foi inscrito.
    pub(crate) fn mentor_id(&self) -> Uuid {
        self.mentor.as_ref().expect("veterano inscrito").id()
    }

    /// Quantos vínculos o programa do cenário tem, vigentes ou encerrados.
    ///
    /// # Panics
    ///
    /// Se a contagem falhar.
    pub(crate) async fn pairing_count(&self, pool: &PgPool) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM mentorship_match WHERE program_id = $1")
            .bind(self.program_id())
            .fetch_one(pool)
            .await
            .expect("a contagem de vínculos deveria funcionar")
    }

    /// Quantos vínculos têm a pessoa informada como padrinho ou afilhado.
    ///
    /// # Panics
    ///
    /// Se a contagem falhar.
    pub(crate) async fn pairing_count_of_user(&self, pool: &PgPool, user: Uuid) -> i64 {
        sqlx::query_scalar(
            "SELECT count(*) FROM mentorship_match m
             JOIN mentorship_participant p ON p.id IN (m.mentor_id, m.mentee_id)
             WHERE p.user_id = $1",
        )
        .bind(user)
        .fetch_one(pool)
        .await
        .expect("a contagem de vínculos da pessoa deveria funcionar")
    }

    /// Tenta formar o par como o ator do cenário e acrescenta o resultado a
    /// [`Self::pairings`]. Guarda quantos vínculos existiam antes da tentativa.
    pub(crate) async fn assign_as_actor(
        &mut self,
        pool: &PgPool,
        mentor_id: Option<Uuid>,
        mentee_id: Option<Uuid>,
    ) {
        self.pairings_before = Some(self.pairing_count(pool).await);
        let result = pairing_service(pool)
            .assign(AssignPairing {
                actor: self.actor(),
                program_id: self.program_id(),
                mentor_id,
                mentee_id,
                now: pairing_time(),
            })
            .await;
        self.pairings.push(result);
    }

    /// Lista os vínculos do programa como o gestor que o criou.
    ///
    /// # Panics
    ///
    /// Se a consulta for recusada.
    pub(crate) async fn list_pairings_as_owner(&self, pool: &PgPool) -> Vec<PairingSummary> {
        pairing_service(pool)
            .list_pairings(ListPairings {
                actor: self.owner(),
                program_id: self.program_id(),
                status: None,
            })
            .await
            .expect("o gestor deveria listar os pareamentos")
    }
}
