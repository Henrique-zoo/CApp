//! Contratos SQL do Apadrinhamento: PostgreSQL descartável com as migrations reais.
//!
//! Valida o mapeamento das entidades de domínio (`sqlx::FromRow`/`sqlx::Type`)
//! contra o esquema (enums, `jsonb`, `bytea`, `double precision` e `Option`) e as
//! regras que o banco impõe sozinho: unicidades, CHECKs, pares do mesmo programa,
//! papéis compatíveis, participantes ativos e o limite de padrinhos por calouro,
//! inclusive sob concorrência. Não há repositório nesta etapa: as entidades são
//! montadas pelos métodos de domínio, gravadas por SQL e relidas com `query_as`.

use crate::support::TestDatabase;
use backend::modules::mentorship::domain::entities::pairing::MatchConfirmation;
use backend::modules::mentorship::domain::entities::program::ProgramConfig;
use backend::modules::mentorship::domain::entities::secret::EncryptedValue;
use backend::modules::mentorship::domain::entities::{
    MatchingCriterion, MatchingRun, MatchingSecret, MatchingSuggestion, MentorshipMatch,
    MentorshipParticipant, MentorshipProgram,
};
use backend::modules::mentorship::domain::{
    MatchingRunStatus, MatchingStrategy, MatchingSuggestionStatus, MentorshipMatchStatus,
    MentorshipParticipantRole, MentorshipParticipantStatus, MentorshipProgramStatus,
};
use chrono::{DateTime, TimeZone, Utc};
use serde_json::{Value, json};
use sqlx::postgres::{PgQueryResult, PgRow};
use sqlx::{FromRow, PgExecutor, PgPool, Postgres};
use std::fmt::Debug;
use std::time::Duration;
use uuid::Uuid;

const VETERANO: MentorshipParticipantRole = MentorshipParticipantRole::Veterano;
const CALOURO: MentorshipParticipantRole = MentorshipParticipantRole::Calouro;

/// Instante determinístico, em segundos inteiros, para comparar sem perda de precisão.
fn at(year: i32, month: u32, day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(year, month, day, 12, 0, 0).unwrap()
}

/// CA e usuário criador exigidos pelas chaves estrangeiras dos programas.
struct Seed {
    ca_id: Uuid,
    creator_id: Uuid,
}

async fn seed_world(pool: &PgPool) -> Seed {
    let institution_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO institution (id, name, microsoft_tenant_id, microsoft_student_group_id) \
         VALUES ($1, 'Instituição de apadrinhamento', $2, $3)",
    )
    .bind(institution_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .execute(pool)
    .await
    .expect("should insert institution");

    let ca_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO academic_center (id, institution_id, name) VALUES ($1, $2, 'CA de teste')",
    )
    .bind(ca_id)
    .bind(institution_id)
    .execute(pool)
    .await
    .expect("should insert academic center");

    Seed {
        ca_id,
        creator_id: new_user(pool).await,
    }
}

async fn new_user(pool: &PgPool) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO app_user (id, firebase_uid) VALUES ($1, $2)")
        .bind(id)
        .bind(id.to_string())
        .execute(pool)
        .await
        .expect("should insert app user");
    id
}

/// Lê a linha de `table` pelo `id` com o mapeamento `FromRow` da entidade.
async fn load<T>(pool: &PgPool, table: &str, id: Uuid) -> T
where
    T: for<'r> FromRow<'r, PgRow> + Send + Unpin,
{
    let sql = format!("SELECT * FROM {table} WHERE id = $1");
    sqlx::query_as::<_, T>(&sql)
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap_or_else(|e| panic!("should load {table} row: {e}"))
}

/// As entidades não implementam `PartialEq`; o `Debug` derivado cobre todos os campos.
fn assert_same<T: Debug>(stored: &T, loaded: &T) {
    assert_eq!(format!("{stored:?}"), format!("{loaded:?}"));
}

/// Afirma que o banco rejeitou a operação com o SQLSTATE e o motivo esperados.
///
/// `needle` é procurado no nome da constraint e na mensagem, o que cobre tanto
/// CHECK/UNIQUE/FK quanto as exceções levantadas pelos triggers.
fn assert_db_error(result: Result<PgQueryResult, sqlx::Error>, code: &str, needle: &str) {
    let err = result.expect_err("o banco deveria rejeitar a operação");
    let db = err
        .as_database_error()
        .unwrap_or_else(|| panic!("erro deveria vir do banco: {err}"));
    assert_eq!(db.code().as_deref(), Some(code), "{db}");
    let detail = format!("{} {}", db.constraint().unwrap_or_default(), db.message());
    assert!(detail.contains(needle), "esperava `{needle}` em `{detail}`");
}

const UNIQUE: &str = "23505";
const FOREIGN_KEY: &str = "23503";
const CHECK: &str = "23514";

// --- Programa -------------------------------------------------------------------

async fn insert_program(pool: &PgPool, program: &MentorshipProgram) {
    sqlx::query(
        "INSERT INTO mentorship_program \
         (id, ca_id, created_by_id, name, status, matching_strategy, mentors_per_mentee, \
          allow_other_courses, starts_at, ends_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(program.id())
    .bind(program.ca_id())
    .bind(program.created_by_id())
    .bind(program.name())
    .bind(program.status())
    .bind(program.matching_strategy())
    .bind(program.mentors_per_mentee())
    .bind(program.allow_other_courses())
    .bind(program.starts_at())
    .bind(program.ends_at())
    .execute(pool)
    .await
    .expect("should insert mentorship program");
}

fn program_config(
    strategy: MatchingStrategy,
    mentors_per_mentee: i32,
    allow_other_courses: bool,
) -> ProgramConfig {
    ProgramConfig {
        name: "Apadrinhamento 2026.1".into(),
        matching_strategy: strategy,
        mentors_per_mentee,
        allow_other_courses,
        starts_at: at(2026, 3, 1),
        ends_at: Some(at(2026, 7, 1)),
    }
}

/// Programa aberto, dentro das datas, já gravado.
async fn persist_program(
    pool: &PgPool,
    seed: &Seed,
    strategy: MatchingStrategy,
    mentors_per_mentee: i32,
    allow_other_courses: bool,
) -> MentorshipProgram {
    let mut program = MentorshipProgram::draft(
        Uuid::new_v4(),
        seed.ca_id,
        seed.creator_id,
        program_config(strategy, mentors_per_mentee, allow_other_courses),
    )
    .unwrap();
    program.open().unwrap();
    insert_program(pool, &program).await;
    program
}

// --- Participante ---------------------------------------------------------------

/// Linha de participante para gravar estados que o domínio não produziria.
#[derive(Clone)]
struct RawParticipant {
    program_id: Uuid,
    user_id: Uuid,
    role: MentorshipParticipantRole,
    status: MentorshipParticipantStatus,
    include_other_courses_in_quiz: bool,
    joined_at: DateTime<Utc>,
    left_at: Option<DateTime<Utc>>,
}

impl RawParticipant {
    fn active(program_id: Uuid, user_id: Uuid, role: MentorshipParticipantRole) -> Self {
        Self {
            program_id,
            user_id,
            role,
            status: MentorshipParticipantStatus::Active,
            include_other_courses_in_quiz: false,
            joined_at: at(2026, 4, 1),
            left_at: None,
        }
    }
}

impl From<&MentorshipParticipant> for RawParticipant {
    fn from(p: &MentorshipParticipant) -> Self {
        Self {
            program_id: p.program_id(),
            user_id: p.user_id(),
            role: p.role(),
            status: p.status(),
            include_other_courses_in_quiz: p.include_other_courses_in_quiz(),
            joined_at: p.joined_at(),
            left_at: p.left_at(),
        }
    }
}

/// Vínculo acadêmico mínimo exigido pela FK de `mentorship_participant.enrollment_id`.
async fn new_enrollment(pool: &PgPool, user_id: Uuid) -> Uuid {
    let institution_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO institution (id, name, microsoft_tenant_id, microsoft_student_group_id) \
         VALUES ($1, 'Instituição do vínculo', $2, $3)",
    )
    .bind(institution_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .execute(pool)
    .await
    .expect("should insert institution");

    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO academic_enrollment (id, user_id, institution_id, course_name, \
         last_verified_at) VALUES ($1, $2, $3, 'Ciência da Computação', $4)",
    )
    .bind(id)
    .bind(user_id)
    .bind(institution_id)
    .bind(at(2026, 3, 1))
    .execute(pool)
    .await
    .expect("should insert academic enrollment");
    id
}

/// Vínculo para linhas cruas: o dono é o próprio usuário e, quando ele não existe
/// (caso de FK rejeitada), um usuário descartável, para a falha ser a da inscrição.
async fn enrollment_for_raw(pool: &PgPool, user_id: Uuid) -> Uuid {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM app_user WHERE id = $1)")
        .bind(user_id)
        .fetch_one(pool)
        .await
        .expect("should check app user");
    let owner = if exists {
        user_id
    } else {
        new_user(pool).await
    };
    new_enrollment(pool, owner).await
}

async fn try_insert_participant(
    pool: &PgPool,
    id: Uuid,
    p: &RawParticipant,
) -> Result<PgQueryResult, sqlx::Error> {
    let enrollment_id = enrollment_for_raw(pool, p.user_id).await;
    sqlx::query(
        "INSERT INTO mentorship_participant \
         (id, program_id, user_id, enrollment_id, role, status, include_other_courses_in_quiz, \
          joined_at, left_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(id)
    .bind(p.program_id)
    .bind(p.user_id)
    .bind(enrollment_id)
    .bind(p.role)
    .bind(p.status)
    .bind(p.include_other_courses_in_quiz)
    .bind(p.joined_at)
    .bind(p.left_at)
    .execute(pool)
    .await
}

/// Persiste a inscrição de domínio preservando o `enrollment_id` gerado por ela.
async fn insert_participant(pool: &PgPool, participant: &MentorshipParticipant) {
    let raw = RawParticipant::from(participant);
    sqlx::query(
        "INSERT INTO mentorship_participant \
         (id, program_id, user_id, enrollment_id, role, status, include_other_courses_in_quiz, \
          joined_at, left_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(participant.id())
    .bind(raw.program_id)
    .bind(raw.user_id)
    .bind(participant.enrollment_id())
    .bind(raw.role)
    .bind(raw.status)
    .bind(raw.include_other_courses_in_quiz)
    .bind(raw.joined_at)
    .bind(raw.left_at)
    .execute(pool)
    .await
    .expect("should insert mentorship participant");
}

/// Inscreve um usuário novo pelo domínio, sem gravar.
async fn build_participant(
    pool: &PgPool,
    program: &MentorshipProgram,
    role: MentorshipParticipantRole,
    include_other_courses_in_quiz: bool,
) -> MentorshipParticipant {
    let user_id = new_user(pool).await;
    MentorshipParticipant::enroll(
        Uuid::new_v4(),
        program,
        user_id,
        new_enrollment(pool, user_id).await,
        role,
        include_other_courses_in_quiz,
        at(2026, 4, 1),
        &[],
    )
    .unwrap()
}

async fn enroll(
    pool: &PgPool,
    program: &MentorshipProgram,
    role: MentorshipParticipantRole,
) -> MentorshipParticipant {
    let participant = build_participant(pool, program, role, false).await;
    insert_participant(pool, &participant).await;
    participant
}

/// Participante que já saiu do programa, gravado como `inactive`.
async fn enroll_inactive(
    pool: &PgPool,
    program: &MentorshipProgram,
    role: MentorshipParticipantRole,
) -> MentorshipParticipant {
    let mut participant = build_participant(pool, program, role, false).await;
    participant.leave(at(2026, 5, 1)).unwrap();
    insert_participant(pool, &participant).await;
    participant
}

// --- Execução, sugestão e vínculo -----------------------------------------------

/// Linha de execução para gravar estados que o domínio não produziria.
struct RawRun {
    program_id: Uuid,
    model_id: Option<Uuid>,
    requested_by_id: Option<Uuid>,
    strategy: MatchingStrategy,
    status: MatchingRunStatus,
    configuration_snapshot: Value,
    started_at: DateTime<Utc>,
    completed_at: Option<DateTime<Utc>>,
}

impl RawRun {
    fn pending(program_id: Uuid, strategy: MatchingStrategy) -> Self {
        Self {
            program_id,
            model_id: None,
            requested_by_id: None,
            strategy,
            status: MatchingRunStatus::Pending,
            configuration_snapshot: json!({"mentors_per_mentee": 1}),
            started_at: at(2026, 4, 2),
            completed_at: None,
        }
    }
}

async fn try_insert_run(pool: &PgPool, run: &RawRun) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO matching_run \
         (program_id, model_id, requested_by_id, strategy, status, configuration_snapshot, \
          started_at, completed_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(run.program_id)
    .bind(run.model_id)
    .bind(run.requested_by_id)
    .bind(run.strategy)
    .bind(run.status)
    .bind(&run.configuration_snapshot)
    .bind(run.started_at)
    .bind(run.completed_at)
    .execute(pool)
    .await
}

async fn insert_run(pool: &PgPool, run: &MatchingRun) {
    sqlx::query(
        "INSERT INTO matching_run \
         (id, program_id, model_id, requested_by_id, strategy, status, configuration_snapshot, \
          started_at, completed_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(run.id())
    .bind(run.program_id())
    .bind(run.model_id())
    .bind(run.requested_by_id())
    .bind(run.strategy())
    .bind(run.status())
    .bind(run.configuration_snapshot())
    .bind(run.started_at())
    .bind(run.completed_at())
    .execute(pool)
    .await
    .expect("should insert matching run");
}

/// Execução concluída com a estratégia ativa do programa, já gravada.
async fn persist_run(pool: &PgPool, program: &MentorshipProgram, seed: &Seed) -> MatchingRun {
    let model_id = (program.matching_strategy() == MatchingStrategy::Neural).then(Uuid::new_v4);
    let mut run = MatchingRun::request(
        Uuid::new_v4(),
        program,
        model_id,
        Some(seed.creator_id),
        json!({"mentors_per_mentee": program.mentors_per_mentee()}),
        at(2026, 4, 2),
    )
    .unwrap();
    run.start().unwrap();
    run.complete(at(2026, 4, 3)).unwrap();
    insert_run(pool, &run).await;
    run
}

/// Sugestão para gravar com o estado desejado, incluindo os que o domínio recusaria.
struct RawSuggestion {
    run_id: Uuid,
    mentor_id: Uuid,
    mentee_id: Uuid,
    score: Option<f64>,
    rank: i32,
    status: MatchingSuggestionStatus,
}

impl RawSuggestion {
    fn pending(run_id: Uuid, mentor_id: Uuid, mentee_id: Uuid) -> Self {
        Self {
            run_id,
            mentor_id,
            mentee_id,
            score: Some(0.5),
            rank: 1,
            status: MatchingSuggestionStatus::Pending,
        }
    }
}

impl From<&MatchingSuggestion> for RawSuggestion {
    fn from(s: &MatchingSuggestion) -> Self {
        Self {
            run_id: s.run_id(),
            mentor_id: s.mentor_id(),
            mentee_id: s.mentee_id(),
            score: s.score(),
            rank: s.rank(),
            status: s.status(),
        }
    }
}

async fn try_insert_suggestion(
    pool: &PgPool,
    id: Uuid,
    s: &RawSuggestion,
) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO matching_suggestion (id, run_id, mentor_id, mentee_id, score, rank, status) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(s.run_id)
    .bind(s.mentor_id)
    .bind(s.mentee_id)
    .bind(s.score)
    .bind(s.rank)
    .bind(s.status)
    .execute(pool)
    .await
}

async fn insert_suggestion(pool: &PgPool, suggestion: &MatchingSuggestion) {
    try_insert_suggestion(pool, suggestion.id(), &RawSuggestion::from(suggestion))
        .await
        .expect("should insert matching suggestion");
}

/// Vínculo para gravar com o estado desejado, incluindo os que o domínio recusaria.
#[derive(Clone)]
struct RawMatch {
    program_id: Uuid,
    mentor_id: Uuid,
    mentee_id: Uuid,
    suggestion_id: Option<Uuid>,
    confirmed_by_id: Uuid,
    status: MentorshipMatchStatus,
    starts_at: DateTime<Utc>,
    ends_at: Option<DateTime<Utc>>,
}

impl RawMatch {
    fn active(program: &MentorshipProgram, mentor: Uuid, mentee: Uuid, confirmed_by: Uuid) -> Self {
        Self {
            program_id: program.id(),
            mentor_id: mentor,
            mentee_id: mentee,
            suggestion_id: None,
            confirmed_by_id: confirmed_by,
            status: MentorshipMatchStatus::Active,
            starts_at: at(2026, 4, 10),
            ends_at: None,
        }
    }
}

impl From<&MentorshipMatch> for RawMatch {
    fn from(m: &MentorshipMatch) -> Self {
        Self {
            program_id: m.program_id(),
            mentor_id: m.mentor_id(),
            mentee_id: m.mentee_id(),
            suggestion_id: m.suggestion_id(),
            confirmed_by_id: m.confirmed_by_id(),
            status: m.status(),
            starts_at: m.starts_at(),
            ends_at: m.ends_at(),
        }
    }
}

async fn try_insert_match<'e, E: PgExecutor<'e>>(
    exec: E,
    id: Uuid,
    m: &RawMatch,
) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO mentorship_match \
         (id, program_id, mentor_id, mentee_id, suggestion_id, confirmed_by_id, status, \
          starts_at, ends_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(id)
    .bind(m.program_id)
    .bind(m.mentor_id)
    .bind(m.mentee_id)
    .bind(m.suggestion_id)
    .bind(m.confirmed_by_id)
    .bind(m.status)
    .bind(m.starts_at)
    .bind(m.ends_at)
    .execute(exec)
    .await
}

async fn insert_match(pool: &PgPool, m: &MentorshipMatch) {
    try_insert_match(pool, m.id(), &RawMatch::from(m))
        .await
        .expect("should insert mentorship match");
}

async fn end_match(pool: &PgPool, id: Uuid) {
    sqlx::query("UPDATE mentorship_match SET status = 'ended', ends_at = $2 WHERE id = $1")
        .bind(id)
        .bind(at(2026, 5, 1))
        .execute(pool)
        .await
        .expect("should end mentorship match");
}

async fn active_matches_of(pool: &PgPool, mentee_id: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM mentorship_match WHERE mentee_id = $1 AND status = 'active'",
    )
    .bind(mentee_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

// --- Tipos enumerados -------------------------------------------------------------

/// Todas as variantes viajam pelo tipo PostgreSQL e o banco não tem rótulos a mais.
async fn assert_enum_round_trip<T>(pool: &PgPool, pg_type: &str, variants: &[T])
where
    T: sqlx::Type<Postgres>
        + for<'q> sqlx::Encode<'q, Postgres>
        + for<'r> sqlx::Decode<'r, Postgres>
        + Copy
        + Send
        + Unpin
        + PartialEq
        + Debug
        + 'static,
{
    let labels: i64 = sqlx::query_scalar(&format!(
        "SELECT count(*) FROM unnest(enum_range(NULL::{pg_type}))"
    ))
    .fetch_one(pool)
    .await
    .unwrap_or_else(|e| panic!("tipo {pg_type} deveria existir: {e}"));
    assert_eq!(labels, variants.len() as i64, "rótulos de {pg_type}");

    let sql = format!("SELECT $1::{pg_type}");
    for variant in variants {
        let decoded: T = sqlx::query_scalar(&sql)
            .bind(*variant)
            .fetch_one(pool)
            .await
            .unwrap_or_else(|e| panic!("{variant:?} deveria ser aceito por {pg_type}: {e}"));
        assert_eq!(&decoded, variant);
    }
}

#[tokio::test]
async fn should_map_every_domain_enum_variant_to_its_postgres_type() {
    use MatchingRunStatus::*;
    use MatchingStrategy::*;
    use MatchingSuggestionStatus::{Accepted, Expired, Rejected};
    use MentorshipMatchStatus::Ended;
    use MentorshipParticipantStatus::Inactive;
    use MentorshipProgramStatus::{Closed, Draft, Open};

    let db = TestDatabase::new().await;
    let pool = &db.pool;

    assert_enum_round_trip(pool, "mentorship_program_status", &[Draft, Open, Closed]).await;
    assert_enum_round_trip(
        pool,
        "matching_strategy",
        &[Manual, Criteria, Secrets, Neural],
    )
    .await;
    assert_enum_round_trip(pool, "mentorship_participant_role", &[VETERANO, CALOURO]).await;
    assert_enum_round_trip(
        pool,
        "mentorship_participant_status",
        &[MentorshipParticipantStatus::Active, Inactive],
    )
    .await;
    assert_enum_round_trip(
        pool,
        "matching_run_status",
        &[Pending, Running, Completed, Failed],
    )
    .await;
    assert_enum_round_trip(
        pool,
        "matching_suggestion_status",
        &[
            MatchingSuggestionStatus::Pending,
            Accepted,
            Rejected,
            Expired,
        ],
    )
    .await;
    assert_enum_round_trip(
        pool,
        "mentorship_match_status",
        &[MentorshipMatchStatus::Active, Ended],
    )
    .await;

    db.close().await;
}

// --- Leitura e gravação das entidades -------------------------------------------

#[tokio::test]
async fn should_persist_and_retrieve_program_participants_criteria_and_secrets() {
    let db = TestDatabase::new().await;
    let pool = &db.pool;
    let seed = seed_world(pool).await;

    // Programa aberto com `ends_at` e outro em rascunho sem término.
    let program = persist_program(pool, &seed, MatchingStrategy::Criteria, 2, true).await;
    let draft = MentorshipProgram::draft(
        Uuid::new_v4(),
        seed.ca_id,
        seed.creator_id,
        ProgramConfig {
            name: "Apadrinhamento sem fim".into(),
            matching_strategy: MatchingStrategy::Secrets,
            mentors_per_mentee: 1,
            allow_other_courses: false,
            starts_at: at(2026, 8, 1),
            ends_at: None,
        },
    )
    .unwrap();
    insert_program(pool, &draft).await;

    let loaded: MentorshipProgram = load(pool, "mentorship_program", program.id()).await;
    assert_same(&program, &loaded);
    assert_eq!(loaded.status(), MentorshipProgramStatus::Open);
    assert_eq!(loaded.matching_strategy(), MatchingStrategy::Criteria);
    assert!(loaded.allow_other_courses());

    let loaded_draft: MentorshipProgram = load(pool, "mentorship_program", draft.id()).await;
    assert_same(&draft, &loaded_draft);
    assert_eq!(loaded_draft.status(), MentorshipProgramStatus::Draft);
    assert_eq!(loaded_draft.ends_at(), None);

    // Veterano ativo com alcance ampliado, calouro ativo e veterano que saiu.
    let mentor = build_participant(pool, &program, VETERANO, true).await;
    insert_participant(pool, &mentor).await;
    let mentee = enroll(pool, &program, CALOURO).await;
    let left = enroll_inactive(pool, &program, VETERANO).await;

    for stored in [&mentor, &mentee, &left] {
        let loaded: MentorshipParticipant = load(pool, "mentorship_participant", stored.id()).await;
        assert_same(stored, &loaded);
    }
    let loaded_mentor: MentorshipParticipant =
        load(pool, "mentorship_participant", mentor.id()).await;
    assert_eq!(loaded_mentor.role(), VETERANO);
    assert!(loaded_mentor.include_other_courses_in_quiz());
    assert_eq!(loaded_mentor.left_at(), None);
    let loaded_left: MentorshipParticipant = load(pool, "mentorship_participant", left.id()).await;
    assert_eq!(loaded_left.status(), MentorshipParticipantStatus::Inactive);
    assert_eq!(loaded_left.left_at(), Some(at(2026, 5, 1)));

    // Critérios: `jsonb` aninhado, peso negativo e critério desabilitado.
    let affinity = MatchingCriterion::register(
        Uuid::new_v4(),
        &program,
        "  afinidade ".into(),
        0.75,
        json!({"campos": ["hobby", "curso"], "limite": {"min": 1, "max": 5}}),
        true,
        &[],
    )
    .unwrap();
    let mut penalty = MatchingCriterion::register(
        Uuid::new_v4(),
        &program,
        "distancia".into(),
        -1.5,
        json!({}),
        true,
        std::slice::from_ref(&affinity),
    )
    .unwrap();
    penalty.set_enabled(false);
    for criterion in [&affinity, &penalty] {
        sqlx::query(
            "INSERT INTO matching_criterion (id, program_id, code, weight, parameters, enabled) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(criterion.id())
        .bind(criterion.program_id())
        .bind(criterion.code())
        .bind(criterion.weight())
        .bind(criterion.parameters())
        .bind(criterion.enabled())
        .execute(pool)
        .await
        .expect("should insert matching criterion");
    }
    for stored in [&affinity, &penalty] {
        let loaded: MatchingCriterion = load(pool, "matching_criterion", stored.id()).await;
        assert_same(stored, &loaded);
    }
    let loaded_affinity: MatchingCriterion = load(pool, "matching_criterion", affinity.id()).await;
    assert_eq!(loaded_affinity.code(), "afinidade");
    assert_eq!(loaded_affinity.parameters()["limite"]["max"], json!(5));
    let loaded_penalty: MatchingCriterion = load(pool, "matching_criterion", penalty.id()).await;
    assert_eq!(loaded_penalty.weight(), -1.5);
    assert!(!loaded_penalty.enabled());

    // Segredos: bytes arbitrários em `bytea`, versão descartada e versão vigente.
    let cipher_v1 = vec![0x00, 0xff, 0x10, 0x80, 0x7f];
    let cipher_v2 = vec![0xde, 0xad, 0xbe, 0xef];
    let mut secret_v1 = MatchingSecret::record(
        Uuid::new_v4(),
        &mentor,
        "hobby".into(),
        1,
        EncryptedValue {
            bytes: cipher_v1.clone(),
            key_ref: "kms/chave-1".into(),
        },
        at(2026, 4, 2),
        &[],
    )
    .unwrap();
    secret_v1.discard(at(2026, 4, 5)).unwrap();
    let secret_v2 = MatchingSecret::record(
        Uuid::new_v4(),
        &mentor,
        "hobby".into(),
        2,
        EncryptedValue {
            bytes: cipher_v2.clone(),
            key_ref: "kms/chave-1".into(),
        },
        at(2026, 4, 5),
        std::slice::from_ref(&secret_v1),
    )
    .unwrap();
    for secret in [&secret_v1, &secret_v2] {
        sqlx::query(
            "INSERT INTO matching_secret \
             (id, participant_id, field_key, version, encrypted_value, encryption_key_ref, \
              created_at, discarded_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(secret.id())
        .bind(secret.participant_id())
        .bind(secret.field_key())
        .bind(secret.version())
        .bind(secret.encrypted_value())
        .bind(secret.encryption_key_ref())
        .bind(secret.created_at())
        .bind(secret.discarded_at())
        .execute(pool)
        .await
        .expect("should insert matching secret");
    }
    for stored in [&secret_v1, &secret_v2] {
        let loaded: MatchingSecret = load(pool, "matching_secret", stored.id()).await;
        assert_same(stored, &loaded);
    }
    let loaded_v1: MatchingSecret = load(pool, "matching_secret", secret_v1.id()).await;
    assert_eq!(loaded_v1.encrypted_value(), cipher_v1.as_slice());
    assert_eq!(loaded_v1.discarded_at(), Some(at(2026, 4, 5)));
    let loaded_v2: MatchingSecret = load(pool, "matching_secret", secret_v2.id()).await;
    assert_eq!(loaded_v2.encrypted_value(), cipher_v2.as_slice());
    assert!(!loaded_v2.is_discarded());

    // O esquema só guarda o valor cifrado: não há coluna de valor em claro.
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns \
         WHERE table_name = 'matching_secret' ORDER BY column_name",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    assert_eq!(
        columns,
        [
            "created_at",
            "discarded_at",
            "encrypted_value",
            "encryption_key_ref",
            "field_key",
            "id",
            "participant_id",
            "version"
        ]
    );

    db.close().await;
}

#[tokio::test]
async fn should_persist_and_retrieve_runs_suggestions_and_matches() {
    let db = TestDatabase::new().await;
    let pool = &db.pool;
    let seed = seed_world(pool).await;

    let program = persist_program(pool, &seed, MatchingStrategy::Neural, 2, false).await;
    let mentor_a = enroll(pool, &program, VETERANO).await;
    let mentor_b = enroll(pool, &program, VETERANO).await;
    let mentor_c = enroll(pool, &program, VETERANO).await;
    let mentee_x = enroll(pool, &program, CALOURO).await;
    let mentee_y = enroll(pool, &program, CALOURO).await;

    // Execução neural concluída, com `model_id`, solicitante e snapshot `jsonb`.
    let model_id = Uuid::new_v4();
    let mut run = MatchingRun::request(
        Uuid::new_v4(),
        &program,
        Some(model_id),
        Some(seed.creator_id),
        json!({"estrategia": "neural", "criterios": [{"code": "afinidade", "peso": 0.5}]}),
        at(2026, 4, 2),
    )
    .unwrap();
    run.start().unwrap();
    run.complete(at(2026, 4, 3)).unwrap();
    insert_run(pool, &run).await;

    // Execução pendente de outro programa, sem modelo, solicitante nem término.
    let manual_program = persist_program(pool, &seed, MatchingStrategy::Manual, 1, false).await;
    let pending_run = MatchingRun::request(
        Uuid::new_v4(),
        &manual_program,
        None,
        None,
        json!({"estrategia": "manual"}),
        at(2026, 4, 2),
    )
    .unwrap();
    insert_run(pool, &pending_run).await;

    let loaded_run: MatchingRun = load(pool, "matching_run", run.id()).await;
    assert_same(&run, &loaded_run);
    assert_eq!(loaded_run.strategy(), MatchingStrategy::Neural);
    assert_eq!(loaded_run.status(), MatchingRunStatus::Completed);
    assert_eq!(loaded_run.model_id(), Some(model_id));
    assert_eq!(loaded_run.requested_by_id(), Some(seed.creator_id));
    assert_eq!(
        loaded_run.configuration_snapshot()["criterios"][0]["code"],
        json!("afinidade")
    );
    assert_eq!(loaded_run.completed_at(), Some(at(2026, 4, 3)));

    let loaded_pending: MatchingRun = load(pool, "matching_run", pending_run.id()).await;
    assert_same(&pending_run, &loaded_pending);
    assert_eq!(loaded_pending.status(), MatchingRunStatus::Pending);
    assert_eq!(loaded_pending.model_id(), None);
    assert_eq!(loaded_pending.requested_by_id(), None);
    assert_eq!(loaded_pending.completed_at(), None);

    // Sugestões: aceita (com pontuação), recusada (sem pontuação) e expirada (negativa).
    let mut accepted = MatchingSuggestion::propose(
        Uuid::new_v4(),
        &run,
        &mentor_a,
        &mentee_x,
        Some(0.875),
        1,
        &[],
    )
    .unwrap();
    let mut rejected = MatchingSuggestion::propose(
        Uuid::new_v4(),
        &run,
        &mentor_b,
        &mentee_x,
        None,
        2,
        std::slice::from_ref(&accepted),
    )
    .unwrap();
    rejected.reject().unwrap();
    let mut expired = MatchingSuggestion::propose(
        Uuid::new_v4(),
        &run,
        &mentor_c,
        &mentee_y,
        Some(-0.25),
        1,
        &[accepted.clone(), rejected.clone()],
    )
    .unwrap();
    expired.expire().unwrap();

    // Aceitar a sugestão gera o vínculo com `suggestion_id`; os demais são manuais.
    let from_suggestion = MentorshipMatch::accept_suggestion(
        &program,
        &run,
        &mut accepted,
        &mentor_a,
        &mentee_x,
        MatchConfirmation {
            id: Uuid::new_v4(),
            confirmed_by_id: seed.creator_id,
            starts_at: at(2026, 4, 4),
        },
        &[],
    )
    .unwrap();
    let mut ended_manual = MentorshipMatch::assign(
        Uuid::new_v4(),
        &program,
        &mentor_b,
        &mentee_x,
        seed.creator_id,
        at(2026, 4, 5),
        std::slice::from_ref(&from_suggestion),
    )
    .unwrap();
    ended_manual.end(at(2026, 5, 1)).unwrap();
    let active_manual = MentorshipMatch::assign(
        Uuid::new_v4(),
        &program,
        &mentor_c,
        &mentee_y,
        seed.creator_id,
        at(2026, 4, 6),
        &[],
    )
    .unwrap();

    for suggestion in [&accepted, &rejected, &expired] {
        insert_suggestion(pool, suggestion).await;
    }
    for m in [&from_suggestion, &ended_manual, &active_manual] {
        insert_match(pool, m).await;
    }

    for stored in [&accepted, &rejected, &expired] {
        let loaded: MatchingSuggestion = load(pool, "matching_suggestion", stored.id()).await;
        assert_same(stored, &loaded);
    }
    let loaded_accepted: MatchingSuggestion =
        load(pool, "matching_suggestion", accepted.id()).await;
    assert_eq!(loaded_accepted.status(), MatchingSuggestionStatus::Accepted);
    assert_eq!(loaded_accepted.score(), Some(0.875));
    let loaded_rejected: MatchingSuggestion =
        load(pool, "matching_suggestion", rejected.id()).await;
    assert_eq!(loaded_rejected.status(), MatchingSuggestionStatus::Rejected);
    assert_eq!(loaded_rejected.score(), None);
    let loaded_expired: MatchingSuggestion = load(pool, "matching_suggestion", expired.id()).await;
    assert_eq!(loaded_expired.status(), MatchingSuggestionStatus::Expired);
    assert_eq!(loaded_expired.score(), Some(-0.25));

    for stored in [&from_suggestion, &ended_manual, &active_manual] {
        let loaded: MentorshipMatch = load(pool, "mentorship_match", stored.id()).await;
        assert_same(stored, &loaded);
    }
    let loaded_from_suggestion: MentorshipMatch =
        load(pool, "mentorship_match", from_suggestion.id()).await;
    assert_eq!(loaded_from_suggestion.suggestion_id(), Some(accepted.id()));
    assert_eq!(
        loaded_from_suggestion.status(),
        MentorshipMatchStatus::Active
    );
    assert_eq!(loaded_from_suggestion.ends_at(), None);
    let loaded_ended: MentorshipMatch = load(pool, "mentorship_match", ended_manual.id()).await;
    assert_eq!(loaded_ended.suggestion_id(), None);
    assert_eq!(loaded_ended.status(), MentorshipMatchStatus::Ended);
    assert_eq!(loaded_ended.ends_at(), Some(at(2026, 5, 1)));

    db.close().await;
}

// --- Rejeições do banco: programa, critério, segredo e execução --------------------

#[tokio::test]
async fn should_reject_invalid_program_criterion_and_secret_rows() {
    let db = TestDatabase::new().await;
    let pool = &db.pool;
    let seed = seed_world(pool).await;

    let insert_program_row = |ca_id: Uuid,
                              created_by_id: Uuid,
                              name: &'static str,
                              mentors_per_mentee: i32,
                              ends_at: Option<DateTime<Utc>>| {
        sqlx::query(
            "INSERT INTO mentorship_program \
             (ca_id, created_by_id, name, matching_strategy, mentors_per_mentee, starts_at, \
              ends_at) \
             VALUES ($1, $2, $3, 'manual', $4, $5, $6)",
        )
        .bind(ca_id)
        .bind(created_by_id)
        .bind(name)
        .bind(mentors_per_mentee)
        .bind(at(2026, 3, 1))
        .bind(ends_at)
        .execute(pool)
    };
    let (ca, creator) = (seed.ca_id, seed.creator_id);

    insert_program_row(ca, creator, "Programa válido", 1, None)
        .await
        .expect("programa válido sem término deveria ser aceito");
    assert_db_error(
        insert_program_row(ca, creator, "   ", 1, None).await,
        CHECK,
        "chk_mentorship_program_name_not_empty",
    );
    assert_db_error(
        insert_program_row(ca, creator, " Nome sem aparar ", 1, None).await,
        CHECK,
        "chk_mentorship_program_name_not_empty",
    );
    assert_db_error(
        insert_program_row(ca, creator, "Sem padrinhos", 0, None).await,
        CHECK,
        "chk_mentorship_program_mentors_per_mentee_positive",
    );
    assert_db_error(
        insert_program_row(ca, creator, "Fim igual ao início", 1, Some(at(2026, 3, 1))).await,
        CHECK,
        "chk_mentorship_program_period",
    );
    assert_db_error(
        insert_program_row(ca, creator, "Fim antes do início", 1, Some(at(2026, 2, 1))).await,
        CHECK,
        "chk_mentorship_program_period",
    );
    assert_db_error(
        insert_program_row(Uuid::new_v4(), creator, "CA inexistente", 1, None).await,
        FOREIGN_KEY,
        "mentorship_program_ca_id_fkey",
    );
    assert_db_error(
        insert_program_row(ca, Uuid::new_v4(), "Criador inexistente", 1, None).await,
        FOREIGN_KEY,
        "mentorship_program_created_by_id_fkey",
    );

    // Critérios.
    let program = persist_program(pool, &seed, MatchingStrategy::Criteria, 1, false).await;
    let insert_criterion = |code: &'static str, weight: f64, parameters: Value| {
        sqlx::query(
            "INSERT INTO matching_criterion (program_id, code, weight, parameters) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(program.id())
        .bind(code)
        .bind(weight)
        .bind(parameters)
        .execute(pool)
    };

    insert_criterion("afinidade", 1.0, json!({}))
        .await
        .expect("critério válido deveria ser aceito");
    assert_db_error(
        insert_criterion("afinidade", 2.0, json!({})).await,
        UNIQUE,
        "uk_matching_criterion_program_code",
    );
    assert_db_error(
        insert_criterion("", 1.0, json!({})).await,
        CHECK,
        "chk_matching_criterion_code_not_empty",
    );
    assert_db_error(
        insert_criterion(" sem-aparar ", 1.0, json!({})).await,
        CHECK,
        "chk_matching_criterion_code_not_empty",
    );
    for weight in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_db_error(
            insert_criterion("peso-invalido", weight, json!({})).await,
            CHECK,
            "chk_matching_criterion_weight_finite",
        );
    }
    for parameters in [json!([1, 2]), json!("texto"), Value::Null] {
        assert_db_error(
            insert_criterion("parametros-invalidos", 1.0, parameters).await,
            CHECK,
            "chk_matching_criterion_parameters_object",
        );
    }
    // Outro programa pode reutilizar o código.
    let other_program = persist_program(pool, &seed, MatchingStrategy::Criteria, 1, false).await;
    sqlx::query(
        "INSERT INTO matching_criterion (program_id, code, weight) VALUES ($1, 'afinidade', 1)",
    )
    .bind(other_program.id())
    .execute(pool)
    .await
    .expect("código igual em outro programa deveria ser aceito");

    // Segredos.
    let participant = enroll(pool, &program, VETERANO).await;
    let insert_secret =
        |field_key: &'static str, version: i32, key_ref: &'static str, discarded_days: i32| {
            sqlx::query(
                "INSERT INTO matching_secret \
                 (participant_id, field_key, version, encrypted_value, encryption_key_ref, \
                  created_at, discarded_at) \
                 VALUES ($1, $2, $3, '\\xdeadbeef', $4, $5, \
                         CASE WHEN $6 = 0 THEN NULL ELSE $5 + make_interval(days => $6) END)",
            )
            .bind(participant.id())
            .bind(field_key)
            .bind(version)
            .bind(key_ref)
            .bind(at(2026, 4, 2))
            .bind(discarded_days)
            .execute(pool)
        };

    insert_secret("hobby", 1, "kms/chave-1", 0)
        .await
        .expect("segredo válido deveria ser aceito");
    assert_db_error(
        insert_secret("hobby", 1, "kms/chave-2", 0).await,
        UNIQUE,
        "uk_matching_secret_participant_field_version",
    );
    insert_secret("hobby", 2, "kms/chave-1", 0)
        .await
        .expect("nova versão do mesmo campo deveria ser aceita");
    assert_db_error(
        insert_secret("", 1, "kms/chave-1", 0).await,
        CHECK,
        "chk_matching_secret_field_key_not_empty",
    );
    assert_db_error(
        insert_secret("curso", 1, "  ", 0).await,
        CHECK,
        "chk_matching_secret_encryption_key_ref_not_empty",
    );
    assert_db_error(
        insert_secret("curso", 1, "kms/chave-1", -1).await,
        CHECK,
        "chk_matching_secret_discarded_at",
    );

    db.close().await;
}

#[tokio::test]
async fn should_reject_invalid_run_rows() {
    let db = TestDatabase::new().await;
    let pool = &db.pool;
    let seed = seed_world(pool).await;
    let program = persist_program(pool, &seed, MatchingStrategy::Neural, 1, false).await;
    let program_id = program.id();

    // Modelo obrigatório somente na estratégia neural (sem FK: a tabela é de outra task).
    let mut neural = RawRun::pending(program_id, MatchingStrategy::Neural);
    neural.model_id = Some(Uuid::new_v4());
    neural.requested_by_id = Some(seed.creator_id);
    try_insert_run(pool, &neural)
        .await
        .expect("execução neural com modelo deveria ser aceita");
    try_insert_run(
        pool,
        &RawRun::pending(program_id, MatchingStrategy::Criteria),
    )
    .await
    .expect("execução sem modelo fora da estratégia neural deveria ser aceita");

    assert_db_error(
        try_insert_run(pool, &RawRun::pending(program_id, MatchingStrategy::Neural)).await,
        CHECK,
        "chk_matching_run_model_only_for_neural",
    );
    for strategy in [
        MatchingStrategy::Manual,
        MatchingStrategy::Criteria,
        MatchingStrategy::Secrets,
    ] {
        let mut run = RawRun::pending(program_id, strategy);
        run.model_id = Some(Uuid::new_v4());
        assert_db_error(
            try_insert_run(pool, &run).await,
            CHECK,
            "chk_matching_run_model_only_for_neural",
        );
    }

    // `completed_at` somente nos estados terminais e nunca antes do início.
    for status in [MatchingRunStatus::Completed, MatchingRunStatus::Failed] {
        let mut run = RawRun::pending(program_id, MatchingStrategy::Criteria);
        run.status = status;
        assert_db_error(
            try_insert_run(pool, &run).await,
            CHECK,
            "chk_matching_run_completed_at",
        );
        run.completed_at = Some(at(2026, 4, 1));
        assert_db_error(
            try_insert_run(pool, &run).await,
            CHECK,
            "chk_matching_run_completed_at",
        );
        run.completed_at = Some(at(2026, 4, 3));
        try_insert_run(pool, &run)
            .await
            .expect("estado terminal com término posterior ao início deveria ser aceito");
    }
    for status in [MatchingRunStatus::Pending, MatchingRunStatus::Running] {
        let mut run = RawRun::pending(program_id, MatchingStrategy::Criteria);
        run.status = status;
        run.completed_at = Some(at(2026, 4, 3));
        assert_db_error(
            try_insert_run(pool, &run).await,
            CHECK,
            "chk_matching_run_completed_at",
        );
    }

    // Snapshot precisa ser um objeto JSON.
    for snapshot in [json!([]), json!("texto"), Value::Null] {
        let mut run = RawRun::pending(program_id, MatchingStrategy::Criteria);
        run.configuration_snapshot = snapshot;
        assert_db_error(
            try_insert_run(pool, &run).await,
            CHECK,
            "chk_matching_run_configuration_snapshot_object",
        );
    }

    // Referências existentes.
    let mut orphan_program = RawRun::pending(Uuid::new_v4(), MatchingStrategy::Criteria);
    assert_db_error(
        try_insert_run(pool, &orphan_program).await,
        FOREIGN_KEY,
        "matching_run_program_id_fkey",
    );
    orphan_program.program_id = program_id;
    orphan_program.requested_by_id = Some(Uuid::new_v4());
    assert_db_error(
        try_insert_run(pool, &orphan_program).await,
        FOREIGN_KEY,
        "matching_run_requested_by_id_fkey",
    );

    db.close().await;
}

// --- Rejeições do banco: participantes e sugestões ----------------------------------

#[tokio::test]
async fn should_reject_invalid_participant_rows() {
    let db = TestDatabase::new().await;
    let pool = &db.pool;
    let seed = seed_world(pool).await;
    let program = persist_program(pool, &seed, MatchingStrategy::Manual, 1, true).await;
    let other_program = persist_program(pool, &seed, MatchingStrategy::Manual, 1, true).await;

    let user = new_user(pool).await;
    let first = RawParticipant::active(program.id(), user, VETERANO);
    try_insert_participant(pool, Uuid::new_v4(), &first)
        .await
        .expect("primeira inscrição deveria ser aceita");

    // O mesmo usuário não se inscreve duas vezes no programa, mesmo com outro papel.
    let mut again = first.clone();
    again.role = CALOURO;
    assert_db_error(
        try_insert_participant(pool, Uuid::new_v4(), &again).await,
        UNIQUE,
        "uk_mentorship_participant_program_user",
    );
    // Em outro programa a mesma pessoa pode participar.
    again.program_id = other_program.id();
    try_insert_participant(pool, Uuid::new_v4(), &again)
        .await
        .expect("inscrição em outro programa deveria ser aceita");

    // `left_at` precisa acompanhar a situação.
    let leaving = |status, left_at| RawParticipant {
        status,
        left_at,
        ..RawParticipant::active(program.id(), Uuid::nil(), VETERANO)
    };
    for (status, left_at) in [
        (MentorshipParticipantStatus::Inactive, None),
        (MentorshipParticipantStatus::Inactive, Some(at(2026, 3, 1))),
        (MentorshipParticipantStatus::Active, Some(at(2026, 5, 1))),
    ] {
        let mut raw = leaving(status, left_at);
        raw.user_id = new_user(pool).await;
        assert_db_error(
            try_insert_participant(pool, Uuid::new_v4(), &raw).await,
            CHECK,
            "chk_mentorship_participant_left_at",
        );
    }

    // Preferência de outros cursos no quiz é exclusiva do veterano.
    let mut mentee = RawParticipant::active(program.id(), new_user(pool).await, CALOURO);
    mentee.include_other_courses_in_quiz = true;
    assert_db_error(
        try_insert_participant(pool, Uuid::new_v4(), &mentee).await,
        CHECK,
        "chk_mentorship_participant_other_courses_veterano",
    );
    let mut mentor = RawParticipant::active(program.id(), new_user(pool).await, VETERANO);
    mentor.include_other_courses_in_quiz = true;
    try_insert_participant(pool, Uuid::new_v4(), &mentor)
        .await
        .expect("veterano com alcance ampliado deveria ser aceito");

    // Referências existentes.
    assert_db_error(
        try_insert_participant(
            pool,
            Uuid::new_v4(),
            &RawParticipant::active(Uuid::new_v4(), new_user(pool).await, VETERANO),
        )
        .await,
        FOREIGN_KEY,
        "mentorship_participant_program_id_fkey",
    );
    assert_db_error(
        try_insert_participant(
            pool,
            Uuid::new_v4(),
            &RawParticipant::active(program.id(), Uuid::new_v4(), VETERANO),
        )
        .await,
        FOREIGN_KEY,
        "mentorship_participant_user_id_fkey",
    );

    // Programa, usuário e papel são imutáveis depois da inscrição.
    let enrolled = enroll(pool, &program, VETERANO).await;
    for (column, value) in [
        ("program_id", other_program.id()),
        ("user_id", new_user(pool).await),
    ] {
        let result = sqlx::query(&format!(
            "UPDATE mentorship_participant SET {column} = $2 WHERE id = $1"
        ))
        .bind(enrolled.id())
        .bind(value)
        .execute(pool)
        .await;
        assert_db_error(result, CHECK, "immutable");
    }
    let result = sqlx::query("UPDATE mentorship_participant SET role = 'calouro' WHERE id = $1")
        .bind(enrolled.id())
        .execute(pool)
        .await;
    assert_db_error(result, CHECK, "immutable");
    // Sair do programa continua permitido.
    sqlx::query(
        "UPDATE mentorship_participant SET status = 'inactive', left_at = $2 WHERE id = $1",
    )
    .bind(enrolled.id())
    .bind(at(2026, 5, 1))
    .execute(pool)
    .await
    .expect("saída do programa deveria ser aceita");

    db.close().await;
}

#[tokio::test]
async fn should_reject_invalid_suggestion_rows() {
    let db = TestDatabase::new().await;
    let pool = &db.pool;
    let seed = seed_world(pool).await;
    let program = persist_program(pool, &seed, MatchingStrategy::Criteria, 1, false).await;
    let run = persist_run(pool, &program, &seed).await;
    let mentor = enroll(pool, &program, VETERANO).await;
    let other_mentor = enroll(pool, &program, VETERANO).await;
    let mentee = enroll(pool, &program, CALOURO).await;

    let valid = RawSuggestion::pending(run.id(), mentor.id(), mentee.id());
    try_insert_suggestion(pool, Uuid::new_v4(), &valid)
        .await
        .expect("sugestão válida deveria ser aceita");

    // Par repetido na mesma execução, mas outro padrinho é aceito.
    assert_db_error(
        try_insert_suggestion(pool, Uuid::new_v4(), &valid).await,
        UNIQUE,
        "uk_matching_suggestion_run_pair",
    );
    let mut other = RawSuggestion::pending(run.id(), other_mentor.id(), mentee.id());
    other.rank = 2;
    other.score = None;
    try_insert_suggestion(pool, Uuid::new_v4(), &other)
        .await
        .expect("outro padrinho para o mesmo calouro deveria ser aceito");

    // Mesmo participante nos dois lados (o trigger de papéis dispara antes do CHECK).
    assert_db_error(
        try_insert_suggestion(
            pool,
            Uuid::new_v4(),
            &RawSuggestion::pending(run.id(), mentor.id(), mentor.id()),
        )
        .await,
        CHECK,
        "",
    );
    // Papéis invertidos.
    assert_db_error(
        try_insert_suggestion(
            pool,
            Uuid::new_v4(),
            &RawSuggestion::pending(run.id(), mentee.id(), mentor.id()),
        )
        .await,
        CHECK,
        "veterano mentor",
    );
    // Participante inativo.
    let inactive_mentor = enroll_inactive(pool, &program, VETERANO).await;
    assert_db_error(
        try_insert_suggestion(
            pool,
            Uuid::new_v4(),
            &RawSuggestion::pending(run.id(), inactive_mentor.id(), mentee.id()),
        )
        .await,
        CHECK,
        "active participants",
    );
    // Participante de outro programa.
    let other_program = persist_program(pool, &seed, MatchingStrategy::Criteria, 1, false).await;
    let foreign_mentor = enroll(pool, &other_program, VETERANO).await;
    let foreign_mentee = enroll(pool, &other_program, CALOURO).await;
    for (mentor_id, mentee_id) in [
        (foreign_mentor.id(), mentee.id()),
        (mentor.id(), foreign_mentee.id()),
    ] {
        assert_db_error(
            try_insert_suggestion(
                pool,
                Uuid::new_v4(),
                &RawSuggestion::pending(run.id(), mentor_id, mentee_id),
            )
            .await,
            CHECK,
            "run program",
        );
    }

    // Posição e pontuação.
    let spare_mentee = enroll(pool, &program, CALOURO).await;
    let mut bad_rank = RawSuggestion::pending(run.id(), mentor.id(), spare_mentee.id());
    for rank in [0, -1] {
        bad_rank.rank = rank;
        assert_db_error(
            try_insert_suggestion(pool, Uuid::new_v4(), &bad_rank).await,
            CHECK,
            "chk_matching_suggestion_rank_positive",
        );
    }
    bad_rank.rank = 1;
    for score in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        bad_rank.score = Some(score);
        assert_db_error(
            try_insert_suggestion(pool, Uuid::new_v4(), &bad_rank).await,
            CHECK,
            "chk_matching_suggestion_score_finite",
        );
    }

    // Referências existentes.
    assert_db_error(
        try_insert_suggestion(
            pool,
            Uuid::new_v4(),
            &RawSuggestion::pending(Uuid::new_v4(), mentor.id(), spare_mentee.id()),
        )
        .await,
        FOREIGN_KEY,
        "matching_suggestion_run_id_fkey",
    );
    assert_db_error(
        try_insert_suggestion(
            pool,
            Uuid::new_v4(),
            &RawSuggestion::pending(run.id(), Uuid::new_v4(), spare_mentee.id()),
        )
        .await,
        FOREIGN_KEY,
        "matching_suggestion_mentor_id_fkey",
    );

    db.close().await;
}

// --- Rejeições do banco: vínculos ---------------------------------------------------

#[tokio::test]
async fn should_reject_invalid_match_rows() {
    let db = TestDatabase::new().await;
    let pool = &db.pool;
    let seed = seed_world(pool).await;
    let creator = seed.creator_id;
    let program = persist_program(pool, &seed, MatchingStrategy::Criteria, 2, false).await;
    let mentor = enroll(pool, &program, VETERANO).await;
    let other_mentor = enroll(pool, &program, VETERANO).await;
    let mentee = enroll(pool, &program, CALOURO).await;
    let valid = RawMatch::active(&program, mentor.id(), mentee.id(), creator);

    try_insert_match(pool, Uuid::new_v4(), &valid)
        .await
        .expect("vínculo válido deveria ser aceito");

    // Par vigente repetido.
    assert_db_error(
        try_insert_match(pool, Uuid::new_v4(), &valid).await,
        UNIQUE,
        "uk_mentorship_match_active_pair",
    );
    // Mesmo participante nos dois lados e papéis invertidos.
    assert_db_error(
        try_insert_match(
            pool,
            Uuid::new_v4(),
            &RawMatch::active(&program, mentor.id(), mentor.id(), creator),
        )
        .await,
        CHECK,
        "",
    );
    assert_db_error(
        try_insert_match(
            pool,
            Uuid::new_v4(),
            &RawMatch::active(&program, mentee.id(), other_mentor.id(), creator),
        )
        .await,
        CHECK,
        "veterano mentor",
    );
    // Dois calouros e dois veteranos.
    let other_mentee = enroll(pool, &program, CALOURO).await;
    assert_db_error(
        try_insert_match(
            pool,
            Uuid::new_v4(),
            &RawMatch::active(&program, other_mentee.id(), mentee.id(), creator),
        )
        .await,
        CHECK,
        "veterano mentor",
    );
    assert_db_error(
        try_insert_match(
            pool,
            Uuid::new_v4(),
            &RawMatch::active(&program, mentor.id(), other_mentor.id(), creator),
        )
        .await,
        CHECK,
        "veterano mentor",
    );

    // Participante de outro programa em qualquer dos lados.
    let other_program = persist_program(pool, &seed, MatchingStrategy::Criteria, 2, false).await;
    let foreign_mentor = enroll(pool, &other_program, VETERANO).await;
    let foreign_mentee = enroll(pool, &other_program, CALOURO).await;
    assert_db_error(
        try_insert_match(
            pool,
            Uuid::new_v4(),
            &RawMatch::active(&program, mentor.id(), foreign_mentee.id(), creator),
        )
        .await,
        FOREIGN_KEY,
        "fk_mentorship_match_program_mentee",
    );
    assert_db_error(
        try_insert_match(
            pool,
            Uuid::new_v4(),
            &RawMatch::active(&program, foreign_mentor.id(), other_mentee.id(), creator),
        )
        .await,
        FOREIGN_KEY,
        "fk_mentorship_match_program_mentor",
    );

    // Participante que saiu do programa.
    let inactive_mentor = enroll_inactive(pool, &program, VETERANO).await;
    assert_db_error(
        try_insert_match(
            pool,
            Uuid::new_v4(),
            &RawMatch::active(&program, inactive_mentor.id(), other_mentee.id(), creator),
        )
        .await,
        CHECK,
        "active participants",
    );
    let inactive_mentee = enroll_inactive(pool, &program, CALOURO).await;
    assert_db_error(
        try_insert_match(
            pool,
            Uuid::new_v4(),
            &RawMatch::active(&program, other_mentor.id(), inactive_mentee.id(), creator),
        )
        .await,
        CHECK,
        "active participants",
    );

    // `ends_at` coerente com a situação.
    let mut ended_without_end =
        RawMatch::active(&program, other_mentor.id(), other_mentee.id(), creator);
    ended_without_end.status = MentorshipMatchStatus::Ended;
    assert_db_error(
        try_insert_match(pool, Uuid::new_v4(), &ended_without_end).await,
        CHECK,
        "chk_mentorship_match_ends_at",
    );
    ended_without_end.ends_at = Some(at(2026, 4, 1));
    assert_db_error(
        try_insert_match(pool, Uuid::new_v4(), &ended_without_end).await,
        CHECK,
        "chk_mentorship_match_ends_at",
    );
    let mut active_with_end =
        RawMatch::active(&program, other_mentor.id(), other_mentee.id(), creator);
    active_with_end.ends_at = Some(at(2026, 5, 1));
    assert_db_error(
        try_insert_match(pool, Uuid::new_v4(), &active_with_end).await,
        CHECK,
        "chk_mentorship_match_ends_at",
    );

    // Referência ao usuário que confirmou.
    assert_db_error(
        try_insert_match(
            pool,
            Uuid::new_v4(),
            &RawMatch::active(
                &program,
                other_mentor.id(),
                other_mentee.id(),
                Uuid::new_v4(),
            ),
        )
        .await,
        FOREIGN_KEY,
        "mentorship_match_confirmed_by_id_fkey",
    );

    db.close().await;
}

#[tokio::test]
async fn should_reject_matches_outside_the_program_window() {
    let db = TestDatabase::new().await;
    let pool = &db.pool;
    let seed = seed_world(pool).await;
    let program = persist_program(pool, &seed, MatchingStrategy::Manual, 1, false).await;
    let mentor = enroll(pool, &program, VETERANO).await;
    let mentee = enroll(pool, &program, CALOURO).await;
    let valid = RawMatch::active(&program, mentor.id(), mentee.id(), seed.creator_id);

    // Antes do início e a partir do término da vigência.
    for starts_at in [at(2026, 2, 1), at(2026, 7, 1), at(2026, 8, 1)] {
        let mut m = valid.clone();
        m.starts_at = starts_at;
        assert_db_error(
            try_insert_match(pool, Uuid::new_v4(), &m).await,
            CHECK,
            "does not accept matches",
        );
    }
    // Programa em rascunho ou encerrado.
    for status in ["draft", "closed"] {
        sqlx::query(&format!(
            "UPDATE mentorship_program SET status = '{status}' WHERE id = $1"
        ))
        .bind(program.id())
        .execute(pool)
        .await
        .unwrap();
        assert_db_error(
            try_insert_match(pool, Uuid::new_v4(), &valid).await,
            CHECK,
            "does not accept matches",
        );
    }
    // Reaberto, o mesmo vínculo é aceito.
    sqlx::query("UPDATE mentorship_program SET status = 'open' WHERE id = $1")
        .bind(program.id())
        .execute(pool)
        .await
        .unwrap();
    try_insert_match(pool, Uuid::new_v4(), &valid)
        .await
        .expect("programa aberto dentro da vigência deveria aceitar o vínculo");

    db.close().await;
}

#[tokio::test]
async fn should_enforce_mentors_per_mentee_and_release_capacity_when_a_match_ends() {
    let db = TestDatabase::new().await;
    let pool = &db.pool;
    let seed = seed_world(pool).await;
    let creator = seed.creator_id;
    let program = persist_program(pool, &seed, MatchingStrategy::Manual, 1, false).await;
    let mentor_a = enroll(pool, &program, VETERANO).await;
    let mentor_b = enroll(pool, &program, VETERANO).await;
    let mentee_x = enroll(pool, &program, CALOURO).await;
    let mentee_y = enroll(pool, &program, CALOURO).await;

    let first = Uuid::new_v4();
    try_insert_match(
        pool,
        first,
        &RawMatch::active(&program, mentor_a.id(), mentee_x.id(), creator),
    )
    .await
    .expect("primeiro padrinho deveria ser aceito");

    // Segundo padrinho para o mesmo calouro excede o limite do programa.
    let second = RawMatch::active(&program, mentor_b.id(), mentee_x.id(), creator);
    assert_db_error(
        try_insert_match(pool, Uuid::new_v4(), &second).await,
        CHECK,
        "maximum number of active mentors",
    );
    // O limite é por calouro: o mesmo veterano apadrinha outro calouro.
    try_insert_match(
        pool,
        Uuid::new_v4(),
        &RawMatch::active(&program, mentor_a.id(), mentee_y.id(), creator),
    )
    .await
    .expect("veterano não tem limite de afilhados");

    // Encerrar o vínculo libera a vaga do calouro e preserva o histórico.
    end_match(pool, first).await;
    try_insert_match(pool, Uuid::new_v4(), &second)
        .await
        .expect("vaga liberada deveria aceitar novo padrinho");
    assert_eq!(active_matches_of(pool, mentee_x.id()).await, 1);
    let total: i64 =
        sqlx::query_scalar("SELECT count(*) FROM mentorship_match WHERE mentee_id = $1")
            .bind(mentee_x.id())
            .fetch_one(pool)
            .await
            .unwrap();
    assert_eq!(total, 2);

    // O par de um vínculo encerrado só volta se houver vaga para o calouro.
    let ended_pair = RawMatch::active(&program, mentor_a.id(), mentee_x.id(), creator);
    assert_db_error(
        try_insert_match(pool, Uuid::new_v4(), &ended_pair).await,
        CHECK,
        "maximum number of active mentors",
    );

    // Reativar um vínculo encerrado também respeita o limite.
    let reactivate =
        sqlx::query("UPDATE mentorship_match SET status = 'active', ends_at = NULL WHERE id = $1")
            .bind(first)
            .execute(pool)
            .await;
    assert_db_error(reactivate, CHECK, "maximum number of active mentors");

    db.close().await;
}

#[tokio::test]
async fn should_serialize_concurrent_matches_for_the_same_mentee() {
    let db = TestDatabase::new().await;
    let pool = &db.pool;
    let seed = seed_world(pool).await;
    let creator = seed.creator_id;
    let program = persist_program(pool, &seed, MatchingStrategy::Manual, 1, false).await;
    let mentor_a = enroll(pool, &program, VETERANO).await;
    let mentor_b = enroll(pool, &program, VETERANO).await;
    let mentee = enroll(pool, &program, CALOURO).await;

    let first = RawMatch::active(&program, mentor_a.id(), mentee.id(), creator);
    let second = RawMatch::active(&program, mentor_b.id(), mentee.id(), creator);

    // A primeira transação mantém o vínculo sem confirmar enquanto a segunda tenta o seu.
    // Sem a trava na linha do calouro, a segunda não enxergaria o vínculo pendente e passaria.
    let winner = tokio::spawn({
        let pool = pool.clone();
        async move {
            let mut tx = pool.begin().await.unwrap();
            try_insert_match(&mut *tx, Uuid::new_v4(), &first)
                .await
                .expect("primeira transação deveria ser aceita");
            tokio::time::sleep(Duration::from_millis(600)).await;
            tx.commit().await.unwrap();
        }
    });
    tokio::time::sleep(Duration::from_millis(200)).await;
    let loser = tokio::spawn({
        let pool = pool.clone();
        async move {
            let mut tx = pool.begin().await.unwrap();
            let result = try_insert_match(&mut *tx, Uuid::new_v4(), &second).await;
            tx.rollback().await.unwrap();
            result
        }
    });

    winner.await.unwrap();
    assert_db_error(
        loser.await.unwrap(),
        CHECK,
        "maximum number of active mentors",
    );
    assert_eq!(active_matches_of(pool, mentee.id()).await, 1);

    db.close().await;
}

#[tokio::test]
async fn should_enforce_suggestion_pair_and_single_use_on_matches() {
    let db = TestDatabase::new().await;
    let pool = &db.pool;
    let seed = seed_world(pool).await;
    let creator = seed.creator_id;
    let program = persist_program(pool, &seed, MatchingStrategy::Criteria, 2, false).await;
    let run = persist_run(pool, &program, &seed).await;
    let mentor_a = enroll(pool, &program, VETERANO).await;
    let mentor_b = enroll(pool, &program, VETERANO).await;
    let mentee = enroll(pool, &program, CALOURO).await;

    let suggestion = Uuid::new_v4();
    try_insert_suggestion(
        pool,
        suggestion,
        &RawSuggestion::pending(run.id(), mentor_a.id(), mentee.id()),
    )
    .await
    .expect("sugestão válida deveria ser aceita");

    // O vínculo precisa ter o mesmo par da sugestão que o originou.
    let mut mismatched = RawMatch::active(&program, mentor_b.id(), mentee.id(), creator);
    mismatched.suggestion_id = Some(suggestion);
    assert_db_error(
        try_insert_match(pool, Uuid::new_v4(), &mismatched).await,
        FOREIGN_KEY,
        "fk_mentorship_match_suggestion_pair",
    );
    let mut unknown = RawMatch::active(&program, mentor_a.id(), mentee.id(), creator);
    unknown.suggestion_id = Some(Uuid::new_v4());
    assert_db_error(
        try_insert_match(pool, Uuid::new_v4(), &unknown).await,
        FOREIGN_KEY,
        "fk_mentorship_match_suggestion_pair",
    );

    // Com o par certo o vínculo é aceito, mas a sugestão só gera um vínculo.
    let mut matching = RawMatch::active(&program, mentor_a.id(), mentee.id(), creator);
    matching.suggestion_id = Some(suggestion);
    let first = Uuid::new_v4();
    try_insert_match(pool, first, &matching)
        .await
        .expect("vínculo com a sugestão do mesmo par deveria ser aceito");
    end_match(pool, first).await;
    assert_db_error(
        try_insert_match(pool, Uuid::new_v4(), &matching).await,
        UNIQUE,
        "uk_mentorship_match_suggestion",
    );

    db.close().await;
}
