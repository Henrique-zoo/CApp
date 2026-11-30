//! Contratos HTTP da configuração do programa de apadrinhamento (§ 9.4).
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
    application::services::ConfiguredProgram,
    domain::{
        MatchingStrategy, MentorshipProgramStatus,
        entities::{
            MentorshipProgram,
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
}
