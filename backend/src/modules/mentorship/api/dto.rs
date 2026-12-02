//! Contratos HTTP da configuração do programa (§ 9.4), da inscrição e gestão
//! de participantes (§ 9.1) e do pareamento manual (§ 9.2) do apadrinhamento.
//!
//! Separam a mensagem da API do modelo de domínio: nomes em `camelCase`,
//! estratégia e estado como textos estáveis e datas em RFC 3339 (UTC). As
//! regras (limite positivo, janela de datas, estratégia habilitada) pertencem
//! ao domínio e ao serviço de aplicação, não a estes tipos.
//!
//! O corpo de criação e o de reconfiguração são o mesmo: `PUT` substitui a
//! configuração inteira, então `endsAt` ausente ou `null` remove o término.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::mentorship::{
    application::{
        ports::{PairingSummary, ParticipantSummary},
        services::ConfiguredProgram,
    },
    domain::{
        MatchingStrategy, MentorshipMatchStatus, MentorshipParticipantRole,
        MentorshipParticipantStatus, MentorshipProgramStatus,
        entities::{
            MentorshipMatch, MentorshipParticipant, MentorshipProgram,
            program::{ProgramConfig, ReconfigurationEffect},
        },
    },
};

/// Estratégia de matching como trafega na API.
///
/// Os quatro rótulos existem no contrato mesmo que só `manual` esteja
/// habilitada: recusar uma estratégia indisponível é decisão do serviço, e o
/// cliente distingue "desconhecida" (400) de "ainda não habilitada" (422).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum MatchingStrategyDto {
    Manual,
    Criteria,
    Secrets,
    Neural,
}

impl From<MatchingStrategy> for MatchingStrategyDto {
    fn from(strategy: MatchingStrategy) -> Self {
        match strategy {
            MatchingStrategy::Manual => Self::Manual,
            MatchingStrategy::Criteria => Self::Criteria,
            MatchingStrategy::Secrets => Self::Secrets,
            MatchingStrategy::Neural => Self::Neural,
        }
    }
}

impl From<MatchingStrategyDto> for MatchingStrategy {
    fn from(strategy: MatchingStrategyDto) -> Self {
        match strategy {
            MatchingStrategyDto::Manual => Self::Manual,
            MatchingStrategyDto::Criteria => Self::Criteria,
            MatchingStrategyDto::Secrets => Self::Secrets,
            MatchingStrategyDto::Neural => Self::Neural,
        }
    }
}

/// Estado do ciclo de vida do programa como trafega na API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum ProgramStatusDto {
    Draft,
    Open,
    Closed,
}

impl From<MentorshipProgramStatus> for ProgramStatusDto {
    fn from(status: MentorshipProgramStatus) -> Self {
        match status {
            MentorshipProgramStatus::Draft => Self::Draft,
            MentorshipProgramStatus::Open => Self::Open,
            MentorshipProgramStatus::Closed => Self::Closed,
        }
    }
}

/// Configuração completa enviada para criar ou reconfigurar um programa.
///
/// Campos desconhecidos são recusados, para que um erro de digitação não vire
/// um valor padrão silencioso. `mentorsPerMentee` fora de `i32` também é
/// recusado na desserialização.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ProgramConfigurationRequest {
    /// Nome apresentado do programa.
    pub(super) name: String,
    /// Estratégia ativa; no MVP, somente `manual` é aceita pelo serviço.
    pub(super) matching_strategy: MatchingStrategyDto,
    /// Máximo de padrinhos vigentes por calouro (≥ 1).
    pub(super) mentors_per_mentee: i32,
    /// Se aceita veteranos de outros cursos (§ 9.6).
    pub(super) allow_other_courses: bool,
    /// Início da vigência.
    pub(super) starts_at: DateTime<Utc>,
    /// Término da vigência; ausente ou `null` significa sem término.
    #[serde(default)]
    pub(super) ends_at: Option<DateTime<Utc>>,
}

impl From<ProgramConfigurationRequest> for ProgramConfig {
    fn from(request: ProgramConfigurationRequest) -> Self {
        Self {
            name: request.name,
            matching_strategy: request.matching_strategy.into(),
            mentors_per_mentee: request.mentors_per_mentee,
            allow_other_courses: request.allow_other_courses,
            starts_at: request.starts_at,
            ends_at: request.ends_at,
        }
    }
}

/// Programa de apadrinhamento com sua configuração e estado.
///
/// `enabledStrategies` informa ao cliente quais estratégias o servidor aceita
/// hoje, para desativar as demais na interface sem duplicar a regra.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProgramResponse {
    id: Uuid,
    ca_id: Uuid,
    created_by_id: Uuid,
    name: String,
    status: ProgramStatusDto,
    matching_strategy: MatchingStrategyDto,
    mentors_per_mentee: i32,
    allow_other_courses: bool,
    starts_at: DateTime<Utc>,
    ends_at: Option<DateTime<Utc>>,
    enabled_strategies: Vec<MatchingStrategyDto>,
}

impl From<&MentorshipProgram> for ProgramResponse {
    fn from(program: &MentorshipProgram) -> Self {
        Self {
            id: program.id(),
            ca_id: program.ca_id(),
            created_by_id: program.created_by_id(),
            name: program.name().to_owned(),
            status: program.status().into(),
            matching_strategy: program.matching_strategy().into(),
            mentors_per_mentee: program.mentors_per_mentee(),
            allow_other_courses: program.allow_other_courses(),
            starts_at: program.starts_at(),
            ends_at: program.ends_at(),
            enabled_strategies: MatchingStrategy::ENABLED_IN_MVP
                .iter()
                .copied()
                .map(Into::into)
                .collect(),
        }
    }
}

/// O que uma reconfiguração aceita alterou, para o gestor revisar o que já existe.
///
/// Nada disso retroage: participantes e vínculos existentes não são alterados.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ReconfigurationEffectResponse {
    previous_strategy: MatchingStrategyDto,
    strategy_changed: bool,
    previous_mentors_per_mentee: i32,
    mentors_per_mentee_reduced: bool,
    other_courses_disabled: bool,
    requires_existing_review: bool,
}

impl From<ReconfigurationEffect> for ReconfigurationEffectResponse {
    fn from(effect: ReconfigurationEffect) -> Self {
        Self {
            previous_strategy: effect.previous_strategy().into(),
            strategy_changed: effect.strategy_changed(),
            previous_mentors_per_mentee: effect.previous_mentors_per_mentee(),
            mentors_per_mentee_reduced: effect.mentors_per_mentee_reduced(),
            other_courses_disabled: effect.other_courses_disabled(),
            requires_existing_review: effect.requires_existing_review(),
        }
    }
}

/// Resposta do `PUT` de configuração: o programa gravado e o efeito da mudança.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ConfiguredProgramResponse {
    program: ProgramResponse,
    effect: ReconfigurationEffectResponse,
}

impl From<ConfiguredProgram> for ConfiguredProgramResponse {
    fn from(configured: ConfiguredProgram) -> Self {
        Self {
            program: ProgramResponse::from(&configured.program),
            effect: configured.effect.into(),
        }
    }
}

/// Papel do participante como trafega na API: `veterano` (padrinho) ou `calouro`
/// (afilhado). Rótulos idênticos aos do enum PostgreSQL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum ParticipantRoleDto {
    Veterano,
    Calouro,
}

impl From<MentorshipParticipantRole> for ParticipantRoleDto {
    fn from(role: MentorshipParticipantRole) -> Self {
        match role {
            MentorshipParticipantRole::Veterano => Self::Veterano,
            MentorshipParticipantRole::Calouro => Self::Calouro,
        }
    }
}

impl From<ParticipantRoleDto> for MentorshipParticipantRole {
    fn from(role: ParticipantRoleDto) -> Self {
        match role {
            ParticipantRoleDto::Veterano => Self::Veterano,
            ParticipantRoleDto::Calouro => Self::Calouro,
        }
    }
}

/// Situação da inscrição como trafega na API: `active` ou `inactive`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum ParticipantStatusDto {
    Active,
    Inactive,
}

impl From<MentorshipParticipantStatus> for ParticipantStatusDto {
    fn from(status: MentorshipParticipantStatus) -> Self {
        match status {
            MentorshipParticipantStatus::Active => Self::Active,
            MentorshipParticipantStatus::Inactive => Self::Inactive,
        }
    }
}

impl From<ParticipantStatusDto> for MentorshipParticipantStatus {
    fn from(status: ParticipantStatusDto) -> Self {
        match status {
            ParticipantStatusDto::Active => Self::Active,
            ParticipantStatusDto::Inactive => Self::Inactive,
        }
    }
}

/// Corpo da inscrição: o próprio usuário declara o papel.
///
/// O servidor só valida a elegibilidade; papel desconhecido, ausente ou campo
/// extra é recusado na desserialização.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct EnrollmentRequest {
    pub(super) role: ParticipantRoleDto,
}

/// Filtros opcionais da listagem de participantes (`?role=&status=`).
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ParticipantListQuery {
    pub(super) role: Option<ParticipantRoleDto>,
    pub(super) status: Option<ParticipantStatusDto>,
}

/// Inscrição de um usuário no programa.
///
/// `leftAt` só aparece preenchido depois da saída. O vínculo acadêmico interno
/// não é exposto.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ParticipantResponse {
    id: Uuid,
    program_id: Uuid,
    user_id: Uuid,
    role: ParticipantRoleDto,
    status: ParticipantStatusDto,
    include_other_courses_in_quiz: bool,
    joined_at: DateTime<Utc>,
    left_at: Option<DateTime<Utc>>,
}

impl From<&MentorshipParticipant> for ParticipantResponse {
    fn from(participant: &MentorshipParticipant) -> Self {
        Self {
            id: participant.id(),
            program_id: participant.program_id(),
            user_id: participant.user_id(),
            role: participant.role().into(),
            status: participant.status().into(),
            include_other_courses_in_quiz: participant.include_other_courses_in_quiz(),
            joined_at: participant.joined_at(),
            left_at: participant.left_at(),
        }
    }
}

/// Linha da listagem do gestor: a inscrição, o nome de exibição e o curso.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ParticipantSummaryResponse {
    #[serde(flatten)]
    participant: ParticipantResponse,
    display_name: String,
    course_name: String,
}

impl From<ParticipantSummary> for ParticipantSummaryResponse {
    fn from(summary: ParticipantSummary) -> Self {
        Self {
            participant: ParticipantResponse::from(&summary.participant),
            display_name: summary.display_name,
            course_name: summary.course_name,
        }
    }
}

/// Resposta da listagem do gestor.
#[derive(Debug, Serialize)]
pub(super) struct ParticipantListResponse {
    participants: Vec<ParticipantSummaryResponse>,
}

impl From<Vec<ParticipantSummary>> for ParticipantListResponse {
    fn from(summaries: Vec<ParticipantSummary>) -> Self {
        Self {
            participants: summaries.into_iter().map(Into::into).collect(),
        }
    }
}

/// Situação do vínculo como trafega na API: `active` ou `ended`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum PairingStatusDto {
    Active,
    Ended,
}

impl From<MentorshipMatchStatus> for PairingStatusDto {
    fn from(status: MentorshipMatchStatus) -> Self {
        match status {
            MentorshipMatchStatus::Active => Self::Active,
            MentorshipMatchStatus::Ended => Self::Ended,
        }
    }
}

impl From<PairingStatusDto> for MentorshipMatchStatus {
    fn from(status: PairingStatusDto) -> Self {
        match status {
            PairingStatusDto::Active => Self::Active,
            PairingStatusDto::Ended => Self::Ended,
        }
    }
}

/// Corpo do pareamento manual: as inscrições do padrinho e do afilhado.
///
/// Os identificadores são opcionais na desserialização para a seleção
/// incompleta chegar ao serviço, que a recusa com um motivo próprio (400
/// `pairing_selection_incomplete`). Campo desconhecido ou identificador
/// malformado é recusado aqui.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct AssignPairingRequest {
    #[serde(default)]
    pub(super) mentor_id: Option<Uuid>,
    #[serde(default)]
    pub(super) mentee_id: Option<Uuid>,
}

/// Filtro opcional da listagem de pareamentos (`?status=`).
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PairingListQuery {
    pub(super) status: Option<PairingStatusDto>,
}

/// Vínculo entre um padrinho e um afilhado.
///
/// `mentorId` e `menteeId` são as inscrições no programa, não as contas.
/// `endsAt` só vem preenchido depois do encerramento e `suggestionId` é nulo no
/// pareamento manual.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PairingResponse {
    id: Uuid,
    program_id: Uuid,
    mentor_id: Uuid,
    mentee_id: Uuid,
    suggestion_id: Option<Uuid>,
    confirmed_by_id: Uuid,
    status: PairingStatusDto,
    starts_at: DateTime<Utc>,
    ends_at: Option<DateTime<Utc>>,
}

impl From<&MentorshipMatch> for PairingResponse {
    fn from(pairing: &MentorshipMatch) -> Self {
        Self {
            id: pairing.id(),
            program_id: pairing.program_id(),
            mentor_id: pairing.mentor_id(),
            mentee_id: pairing.mentee_id(),
            suggestion_id: pairing.suggestion_id(),
            confirmed_by_id: pairing.confirmed_by_id(),
            status: pairing.status().into(),
            starts_at: pairing.starts_at(),
            ends_at: pairing.ends_at(),
        }
    }
}

/// Linha da listagem do gestor: o vínculo e o nome e o curso de cada lado.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PairingSummaryResponse {
    #[serde(flatten)]
    pairing: PairingResponse,
    mentor_display_name: String,
    mentor_course_name: String,
    mentee_display_name: String,
    mentee_course_name: String,
}

impl From<PairingSummary> for PairingSummaryResponse {
    fn from(summary: PairingSummary) -> Self {
        Self {
            pairing: PairingResponse::from(&summary.pairing),
            mentor_display_name: summary.mentor_display_name,
            mentor_course_name: summary.mentor_course_name,
            mentee_display_name: summary.mentee_display_name,
            mentee_course_name: summary.mentee_course_name,
        }
    }
}

/// Resposta da listagem de pareamentos do programa.
#[derive(Debug, Serialize)]
pub(super) struct PairingListResponse {
    pairings: Vec<PairingSummaryResponse>,
}

impl From<Vec<PairingSummary>> for PairingListResponse {
    fn from(summaries: Vec<PairingSummary>) -> Self {
        Self {
            pairings: summaries.into_iter().map(Into::into).collect(),
        }
    }
}

/// Programa aberto à inscrição, como o estudante o vê.
///
/// Omite dados de gestão (criador, estratégias habilitadas): o estudante só
/// precisa saber o que escolher e se o alcance multicurso vale para veteranos.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct OpenProgramResponse {
    id: Uuid,
    ca_id: Uuid,
    name: String,
    mentors_per_mentee: i32,
    allow_other_courses: bool,
    starts_at: DateTime<Utc>,
    ends_at: Option<DateTime<Utc>>,
}

impl From<&MentorshipProgram> for OpenProgramResponse {
    fn from(program: &MentorshipProgram) -> Self {
        Self {
            id: program.id(),
            ca_id: program.ca_id(),
            name: program.name().to_owned(),
            mentors_per_mentee: program.mentors_per_mentee(),
            allow_other_courses: program.allow_other_courses(),
            starts_at: program.starts_at(),
            ends_at: program.ends_at(),
        }
    }
}

/// Resposta da listagem de programas abertos.
#[derive(Debug, Serialize)]
pub(super) struct OpenProgramListResponse {
    programs: Vec<OpenProgramResponse>,
}

impl From<&[MentorshipProgram]> for OpenProgramListResponse {
    fn from(programs: &[MentorshipProgram]) -> Self {
        Self {
            programs: programs.iter().map(Into::into).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn request(value: serde_json::Value) -> Result<ProgramConfigurationRequest, serde_json::Error> {
        serde_json::from_value(value)
    }

    fn valid() -> serde_json::Value {
        json!({
            "name": "Apadrinhamento 2026.1",
            "matchingStrategy": "manual",
            "mentorsPerMentee": 2,
            "allowOtherCourses": true,
            "startsAt": "2026-03-01T12:00:00Z",
        })
    }

    #[test]
    fn request_converts_to_domain_config_and_defaults_missing_end() {
        let config: ProgramConfig = request(valid()).unwrap().into();

        assert_eq!(config.name, "Apadrinhamento 2026.1");
        assert_eq!(config.matching_strategy, MatchingStrategy::Manual);
        assert_eq!(config.mentors_per_mentee, 2);
        assert!(config.allow_other_courses);
        assert_eq!(config.ends_at, None);
    }

    #[test]
    fn request_accepts_null_and_explicit_end() {
        let mut body = valid();
        body["endsAt"] = json!(null);
        assert_eq!(request(body.clone()).unwrap().ends_at, None);

        body["endsAt"] = json!("2026-07-01T12:00:00Z");
        assert!(request(body).unwrap().ends_at.is_some());
    }

    #[test]
    fn request_rejects_unknown_fields_strategies_and_wrong_types() {
        let mut body = valid();
        body["extra"] = json!(1);
        assert!(request(body).is_err());

        let mut body = valid();
        body["matchingStrategy"] = json!("quantum");
        assert!(request(body).is_err());

        let mut body = valid();
        body["mentorsPerMentee"] = json!("2");
        assert!(request(body).is_err());

        let mut body = valid();
        body["mentorsPerMentee"] = json!(i64::MAX);
        assert!(request(body).is_err());

        let mut body = valid();
        body.as_object_mut().unwrap().remove("allowOtherCourses");
        assert!(request(body).is_err());
    }

    #[test]
    fn every_domain_strategy_has_a_matching_wire_label() {
        for (strategy, label) in [
            (MatchingStrategy::Manual, "manual"),
            (MatchingStrategy::Criteria, "criteria"),
            (MatchingStrategy::Secrets, "secrets"),
            (MatchingStrategy::Neural, "neural"),
        ] {
            let dto = MatchingStrategyDto::from(strategy);
            assert_eq!(serde_json::to_value(dto).unwrap(), json!(label));
            assert_eq!(MatchingStrategy::from(dto), strategy);
            assert_eq!(strategy.as_str(), label);
        }
    }

    #[test]
    fn response_exposes_camel_case_fields_and_enabled_strategies() {
        let program = MentorshipProgram::draft(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            request(valid()).unwrap().into(),
        )
        .unwrap();

        let value = serde_json::to_value(ProgramResponse::from(&program)).unwrap();

        assert_eq!(value["status"], "draft");
        assert_eq!(value["matchingStrategy"], "manual");
        assert_eq!(value["mentorsPerMentee"], 2);
        assert_eq!(value["allowOtherCourses"], true);
        assert_eq!(value["endsAt"], json!(null));
        assert_eq!(value["startsAt"], "2026-03-01T12:00:00Z");
        assert_eq!(value["enabledStrategies"], json!(["manual"]));
    }

    fn open_program() -> MentorshipProgram {
        let mut program = MentorshipProgram::draft(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            request(valid()).unwrap().into(),
        )
        .unwrap();
        program.open().unwrap();
        program
    }

    fn enrolled(program: &MentorshipProgram) -> MentorshipParticipant {
        MentorshipParticipant::enroll(
            Uuid::new_v4(),
            program,
            Uuid::new_v4(),
            Uuid::new_v4(),
            MentorshipParticipantRole::Calouro,
            false,
            "2026-03-02T12:00:00Z".parse().unwrap(),
            &[],
        )
        .unwrap()
    }

    #[test]
    fn enrollment_request_accepts_only_known_roles_and_fields() {
        let ok = |value| serde_json::from_value::<EnrollmentRequest>(value);

        assert_eq!(
            MentorshipParticipantRole::from(ok(json!({ "role": "veterano" })).unwrap().role),
            MentorshipParticipantRole::Veterano
        );
        assert_eq!(
            MentorshipParticipantRole::from(ok(json!({ "role": "calouro" })).unwrap().role),
            MentorshipParticipantRole::Calouro
        );
        assert!(ok(json!({ "role": "admin" })).is_err());
        assert!(ok(json!({ "role": "Calouro" })).is_err());
        assert!(ok(json!({ "role": null })).is_err());
        assert!(ok(json!({})).is_err());
        assert!(ok(json!({ "role": "calouro", "userId": "x" })).is_err());
    }

    #[test]
    fn participant_labels_match_the_domain_labels() {
        for role in [
            MentorshipParticipantRole::Veterano,
            MentorshipParticipantRole::Calouro,
        ] {
            let dto = ParticipantRoleDto::from(role);
            assert_eq!(serde_json::to_value(dto).unwrap(), json!(role.as_str()));
            assert_eq!(MentorshipParticipantRole::from(dto), role);
        }
        for (status, label) in [
            (MentorshipParticipantStatus::Active, "active"),
            (MentorshipParticipantStatus::Inactive, "inactive"),
        ] {
            let dto = ParticipantStatusDto::from(status);
            assert_eq!(serde_json::to_value(dto).unwrap(), json!(label));
            assert_eq!(MentorshipParticipantStatus::from(dto), status);
        }
    }

    #[test]
    fn participant_response_is_camel_case_and_hides_the_enrollment() {
        let program = open_program();
        let participant = enrolled(&program);

        let value = serde_json::to_value(ParticipantResponse::from(&participant)).unwrap();

        assert_eq!(value["role"], "calouro");
        assert_eq!(value["status"], "active");
        assert_eq!(value["includeOtherCoursesInQuiz"], false);
        assert_eq!(value["joinedAt"], "2026-03-02T12:00:00Z");
        assert_eq!(value["leftAt"], json!(null));
        assert_eq!(value["programId"], json!(program.id()));
        assert!(value.get("enrollmentId").is_none());
    }

    #[test]
    fn summary_flattens_the_participant_next_to_the_display_fields() {
        let program = open_program();
        let participant = enrolled(&program);
        let list = ParticipantListResponse::from(vec![ParticipantSummary {
            participant,
            display_name: "Ana".into(),
            course_name: "Ciência da Computação".into(),
        }]);

        let value = serde_json::to_value(list).unwrap();
        let item = &value["participants"][0];

        assert_eq!(item["displayName"], "Ana");
        assert_eq!(item["courseName"], "Ciência da Computação");
        assert_eq!(item["role"], "calouro");
    }

    #[test]
    fn open_program_response_omits_management_data() {
        let program = open_program();

        let value = serde_json::to_value(OpenProgramListResponse::from(std::slice::from_ref(
            &program,
        )))
        .unwrap();
        let item = &value["programs"][0];

        assert_eq!(item["id"], json!(program.id()));
        assert_eq!(item["allowOtherCourses"], true);
        assert_eq!(item["mentorsPerMentee"], 2);
        assert!(item.get("createdById").is_none());
        assert!(item.get("enabledStrategies").is_none());
    }

    fn paired(program: &MentorshipProgram) -> MentorshipMatch {
        let enroll = |role| {
            MentorshipParticipant::enroll(
                Uuid::new_v4(),
                program,
                Uuid::new_v4(),
                Uuid::new_v4(),
                role,
                false,
                "2026-03-02T12:00:00Z".parse().unwrap(),
                &[],
            )
            .unwrap()
        };
        MentorshipMatch::assign(
            Uuid::new_v4(),
            program,
            &enroll(MentorshipParticipantRole::Veterano),
            &enroll(MentorshipParticipantRole::Calouro),
            Uuid::new_v4(),
            "2026-03-03T12:00:00Z".parse().unwrap(),
            &[],
        )
        .unwrap()
    }

    #[test]
    fn pairing_request_keeps_missing_ids_for_the_service_to_refuse() {
        let ok = |value| serde_json::from_value::<AssignPairingRequest>(value);
        let id = Uuid::new_v4();

        let full = ok(json!({ "mentorId": id, "menteeId": id })).unwrap();
        assert_eq!((full.mentor_id, full.mentee_id), (Some(id), Some(id)));
        let partial = ok(json!({ "mentorId": id })).unwrap();
        assert_eq!((partial.mentor_id, partial.mentee_id), (Some(id), None));
        let nulls = ok(json!({ "mentorId": null, "menteeId": null })).unwrap();
        assert_eq!((nulls.mentor_id, nulls.mentee_id), (None, None));
        assert!(ok(json!({})).is_ok());
    }

    #[test]
    fn pairing_request_rejects_unknown_fields_and_malformed_ids() {
        let bad = |value| serde_json::from_value::<AssignPairingRequest>(value).is_err();
        let id = Uuid::new_v4();

        assert!(bad(json!({ "mentorId": "x", "menteeId": id })));
        assert!(bad(json!({ "mentorId": 1, "menteeId": id })));
        assert!(bad(
            json!({ "mentorId": id, "menteeId": id, "status": "active" })
        ));
    }

    #[test]
    fn pairing_status_labels_match_the_domain() {
        for (status, label) in [
            (MentorshipMatchStatus::Active, "active"),
            (MentorshipMatchStatus::Ended, "ended"),
        ] {
            let dto = PairingStatusDto::from(status);
            assert_eq!(serde_json::to_value(dto).unwrap(), json!(label));
            assert_eq!(MentorshipMatchStatus::from(dto), status);
        }
        let query = |value| serde_json::from_value::<PairingListQuery>(value);
        assert!(query(json!({})).unwrap().status.is_none());
        assert!(
            query(json!({ "status": "ended" }))
                .unwrap()
                .status
                .is_some()
        );
        assert!(query(json!({ "status": "pending" })).is_err());
        assert!(query(json!({ "role": "calouro" })).is_err());
    }

    #[test]
    fn pairing_response_is_camel_case_and_summary_flattens_the_pair() {
        let program = open_program();
        let pairing = paired(&program);

        let value = serde_json::to_value(PairingResponse::from(&pairing)).unwrap();
        assert_eq!(value["status"], "active");
        assert_eq!(value["startsAt"], "2026-03-03T12:00:00Z");
        assert_eq!(value["endsAt"], json!(null));
        assert_eq!(value["suggestionId"], json!(null));
        assert_eq!(value["mentorId"], json!(pairing.mentor_id()));
        assert_eq!(value["menteeId"], json!(pairing.mentee_id()));
        assert_eq!(value["confirmedById"], json!(pairing.confirmed_by_id()));
        assert_eq!(value["programId"], json!(program.id()));

        let list = PairingListResponse::from(vec![PairingSummary {
            pairing,
            mentor_display_name: "Bia".into(),
            mentor_course_name: "Direito".into(),
            mentee_display_name: "Caio".into(),
            mentee_course_name: "Medicina".into(),
        }]);
        let value = serde_json::to_value(list).unwrap();
        let item = &value["pairings"][0];
        assert_eq!(item["mentorDisplayName"], "Bia");
        assert_eq!(item["mentorCourseName"], "Direito");
        assert_eq!(item["menteeDisplayName"], "Caio");
        assert_eq!(item["menteeCourseName"], "Medicina");
        assert_eq!(item["status"], "active");
    }
}
