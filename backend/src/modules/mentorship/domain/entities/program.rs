//! Programa de apadrinhamento definido por um CA.
//!
//! Guarda a configuração e aplica as invariantes de estado, datas, limite de
//! padrinhos por calouro e alcance entre cursos. Não cria participantes, vínculos
//! nem execuções de matching; esses registros consultam os predicados desta
//! entidade. CA e usuário criador chegam como `Uuid` — não são criados aqui.

use crate::modules::mentorship::domain::{MatchingStrategy, MentorshipProgramStatus};
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Fotografia persistida do programa de apadrinhamento. Não é um contrato HTTP.
///
/// Campos privados expõem leitura por métodos e alteração pelos caminhos
/// validados de criação, abertura, encerramento e reconfiguração. A reconstituição
/// PostgreSQL usa o mapeamento `sqlx::FromRow` adotado no projeto.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MentorshipProgram {
    id: Uuid,
    ca_id: Uuid,
    created_by_id: Uuid,
    name: String,
    status: MentorshipProgramStatus,
    matching_strategy: MatchingStrategy,
    mentors_per_mentee: i32,
    allow_other_courses: bool,
    starts_at: DateTime<Utc>,
    ends_at: Option<DateTime<Utc>>,
}

/// Dados exigidos para criar ou reconfigurar um programa.
///
/// Criar este agrupamento, inclusive com `Default`, não comprova validade.
/// A existência do CA e a permissão de gestão pertencem ao caso de uso.
#[derive(Debug, Clone)]
pub struct ProgramConfig {
    /// Nome apresentado do programa; será aparado antes da persistência.
    pub name: String,
    /// Método ativo de formação de sugestões ou pares.
    pub matching_strategy: MatchingStrategy,
    /// Quantidade máxima de padrinhos vigentes por calouro; deve ser positiva.
    pub mentors_per_mentee: i32,
    /// Se o programa admite veteranos de outros cursos.
    pub allow_other_courses: bool,
    /// Início da vigência operacional do programa.
    pub starts_at: DateTime<Utc>,
    /// Término opcional; quando presente, deve ser estritamente posterior a `starts_at`.
    pub ends_at: Option<DateTime<Utc>>,
}

impl ProgramConfig {
    /// Confere se a estratégia é uma das habilitadas no MVP.
    ///
    /// Serve à criação e à reconfiguração expostas ao usuário. Não valida o
    /// restante da configuração.
    ///
    /// # Erros
    ///
    /// Retorna [`UnavailableStrategy`] se a estratégia não está em
    /// [`MatchingStrategy::ENABLED_IN_MVP`].
    pub fn ensure_strategy_enabled(&self) -> Result<(), UnavailableStrategy> {
        if self.matching_strategy.is_enabled() {
            Ok(())
        } else {
            Err(UnavailableStrategy(self.matching_strategy))
        }
    }
}

/// Uma criação, transição ou reconfiguração que não preservaria as regras do programa.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("Configuração ou transição de programa inválida")]
pub struct InvalidProgram;

/// Estratégia existente no tipo, mas ainda não habilitada no MVP.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("Estratégia de matching indisponível: {}", .0.as_str())]
pub struct UnavailableStrategy(pub MatchingStrategy);

/// Falha de [`MentorshipProgram::reconfigure_enabled`].
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ReconfigurationError {
    /// Configuração ou estado do programa inválido.
    #[error(transparent)]
    Invalid(#[from] InvalidProgram),
    /// Estratégia ainda não habilitada.
    #[error(transparent)]
    StrategyUnavailable(#[from] UnavailableStrategy),
}

/// O que uma reconfiguração aceita alterou, sem tocar participantes ou vínculos.
///
/// As entidades de participante e vínculo vivem em outras linhas; o caso de uso
/// usa estes indicadores para revisá-las. Nada aqui é retroativo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReconfigurationEffect {
    previous_strategy: MatchingStrategy,
    strategy_changed: bool,
    previous_mentors_per_mentee: i32,
    mentors_per_mentee_reduced: bool,
    other_courses_disabled: bool,
}

impl ReconfigurationEffect {
    /// Estratégia ativa antes da mudança.
    pub fn previous_strategy(&self) -> MatchingStrategy {
        self.previous_strategy
    }

    /// Se a estratégia ativa mudou. Execuções existentes mantêm a anterior.
    pub fn strategy_changed(&self) -> bool {
        self.strategy_changed
    }

    /// Limite de padrinhos por calouro antes da mudança.
    pub fn previous_mentors_per_mentee(&self) -> i32 {
        self.previous_mentors_per_mentee
    }

    /// Se o limite diminuiu. Vínculos vigentes acima dele permanecem; só deixam
    /// de caber novos.
    pub fn mentors_per_mentee_reduced(&self) -> bool {
        self.mentors_per_mentee_reduced
    }

    /// Se `allow_other_courses` passou de verdadeiro para falso. Vale para novas
    /// inscrições; veteranos já inscritos não são removidos.
    pub fn other_courses_disabled(&self) -> bool {
        self.other_courses_disabled
    }

    /// Se participantes ou vínculos existentes merecem revisão após a mudança.
    pub fn requires_existing_review(&self) -> bool {
        self.mentors_per_mentee_reduced || self.other_courses_disabled
    }
}

impl MentorshipProgram {
    /// Identificador interno estável deste programa.
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// CA que define o contexto do programa.
    pub fn ca_id(&self) -> Uuid {
        self.ca_id
    }

    /// Usuário que criou o registro.
    pub fn created_by_id(&self) -> Uuid {
        self.created_by_id
    }

    /// Nome normalizado usado para identificar e apresentar o programa.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Estado persistido do ciclo de vida.
    pub fn status(&self) -> MentorshipProgramStatus {
        self.status
    }

    /// Método ativo de matching neste momento.
    pub fn matching_strategy(&self) -> MatchingStrategy {
        self.matching_strategy
    }

    /// Limite de padrinhos vigentes por calouro.
    pub fn mentors_per_mentee(&self) -> i32 {
        self.mentors_per_mentee
    }

    /// Indica se veteranos de outros cursos podem participar.
    pub fn allow_other_courses(&self) -> bool {
        self.allow_other_courses
    }

    /// Início da vigência operacional.
    pub fn starts_at(&self) -> DateTime<Utc> {
        self.starts_at
    }

    /// Término opcional da vigência operacional.
    pub fn ends_at(&self) -> Option<DateTime<Utc>> {
        self.ends_at
    }

    /// Cria o programa em rascunho com a configuração inicial validada.
    ///
    /// # Parâmetros e pré-condições
    ///
    /// - `id`, `ca_id` e `created_by_id` são identidades escolhidas pelo chamador.
    /// - `config`: nome não vazio após `trim`, `mentors_per_mentee` positivo e
    ///   `ends_at` estritamente posterior a `starts_at` quando informado.
    ///
    /// Não consulta o CA, não verifica permissão e não grava no banco.
    ///
    /// # Erros
    ///
    /// Retorna [`InvalidProgram`] para nome vazio, limite não positivo ou janela
    /// de datas inválida. A validação precede a construção.
    pub fn draft(
        id: Uuid,
        ca_id: Uuid,
        created_by_id: Uuid,
        config: ProgramConfig,
    ) -> Result<Self, InvalidProgram> {
        let (name, mentors_per_mentee, starts_at, ends_at) = validate_config(&config)?;

        Ok(Self {
            id,
            ca_id,
            created_by_id,
            name,
            status: MentorshipProgramStatus::Draft,
            matching_strategy: config.matching_strategy,
            mentors_per_mentee,
            allow_other_courses: config.allow_other_courses,
            starts_at,
            ends_at,
        })
    }

    /// Abre o programa: somente `draft` → `open`.
    ///
    /// Em `Ok(())`, muda o estado para [`MentorshipProgramStatus::Open`]. A
    /// configuração e as identidades não mudam. Abrir não implica aceitar
    /// inscrição imediatamente: a vigência das datas continua sendo conferida.
    ///
    /// # Erros
    ///
    /// Retorna [`InvalidProgram`] se o programa não estiver em rascunho.
    pub fn open(&mut self) -> Result<(), InvalidProgram> {
        if self.status != MentorshipProgramStatus::Draft {
            return Err(InvalidProgram);
        }
        self.status = MentorshipProgramStatus::Open;
        Ok(())
    }

    /// Encerra o programa: somente `open` → `closed`.
    ///
    /// Em `Ok(())`, muda o estado para [`MentorshipProgramStatus::Closed`].
    /// Vínculos vigentes não são encerrados por esta transição; o tratamento
    /// deles pertence à política do fluxo.
    ///
    /// # Erros
    ///
    /// Retorna [`InvalidProgram`] se o programa não estiver aberto.
    pub fn close(&mut self) -> Result<(), InvalidProgram> {
        if self.status != MentorshipProgramStatus::Open {
            return Err(InvalidProgram);
        }
        self.status = MentorshipProgramStatus::Closed;
        Ok(())
    }

    /// Atualiza a configuração enquanto o programa não estiver encerrado.
    ///
    /// Não consulta participantes nem vínculos, e a mudança não retroage:
    ///
    /// - Reduzir `mentors_per_mentee` não encerra vínculos já vigentes; apenas
    ///   altera o limite usado nas próximas checagens.
    /// - Desligar `allow_other_courses` não remove participantes. Vale só para
    ///   novas inscrições; veteranos já inscritos com a preferência de outros
    ///   cursos ficam marcados como incompatíveis
    ///   ([`MentorshipParticipant::conflicts_with_course_policy`](crate::modules::mentorship::domain::entities::MentorshipParticipant::conflicts_with_course_policy)).
    /// - Trocar a estratégia não altera execuções já criadas, que congelam a
    ///   estratégia e o snapshot da época.
    ///
    /// Este método não restringe a estratégia ao que o MVP habilita; quem expõe a
    /// configuração ao usuário deve usar [`Self::reconfigure_enabled`].
    ///
    /// Estado e identidades permanecem intactos. O [`ReconfigurationEffect`]
    /// devolvido descreve o que mudou, para o chamador revisar participantes e
    /// vínculos existentes.
    ///
    /// # Erros
    ///
    /// Retorna [`InvalidProgram`] para programa encerrado, nome vazio, limite
    /// não positivo ou janela de datas inválida. Em erro, o objeto fica intacto.
    pub fn reconfigure(
        &mut self,
        config: ProgramConfig,
    ) -> Result<ReconfigurationEffect, InvalidProgram> {
        if self.status == MentorshipProgramStatus::Closed {
            return Err(InvalidProgram);
        }

        let (name, mentors_per_mentee, starts_at, ends_at) = validate_config(&config)?;

        let effect = ReconfigurationEffect {
            previous_strategy: self.matching_strategy,
            strategy_changed: self.matching_strategy != config.matching_strategy,
            previous_mentors_per_mentee: self.mentors_per_mentee,
            mentors_per_mentee_reduced: mentors_per_mentee < self.mentors_per_mentee,
            other_courses_disabled: self.allow_other_courses && !config.allow_other_courses,
        };

        self.name = name;
        self.matching_strategy = config.matching_strategy;
        self.mentors_per_mentee = mentors_per_mentee;
        self.allow_other_courses = config.allow_other_courses;
        self.starts_at = starts_at;
        self.ends_at = ends_at;
        Ok(effect)
    }

    /// Como [`Self::reconfigure`], mas recusa estratégia não habilitada no MVP.
    ///
    /// A estratégia é conferida antes de qualquer alteração. Para manter uma
    /// estratégia já gravada que deixou de ser habilitada, a configuração
    /// precisa informar uma habilitada.
    ///
    /// # Erros
    ///
    /// [`ReconfigurationError::StrategyUnavailable`] se a estratégia não está em
    /// [`MatchingStrategy::ENABLED_IN_MVP`]; [`ReconfigurationError::Invalid`]
    /// pelos motivos de [`Self::reconfigure`]. Em erro, o objeto fica intacto.
    pub fn reconfigure_enabled(
        &mut self,
        config: ProgramConfig,
    ) -> Result<ReconfigurationEffect, ReconfigurationError> {
        config.ensure_strategy_enabled()?;
        Ok(self.reconfigure(config)?)
    }

    /// Fotografia da configuração para gravar em `matching_run.configuration_snapshot`.
    ///
    /// Objeto JSON com estratégia, padrinhos por calouro, alcance entre cursos e
    /// vigência. Não contém segredos nem dados de participantes. Gravada na
    /// execução, impede que reconfigurações futuras reescrevam o histórico.
    pub fn configuration_snapshot(&self) -> serde_json::Value {
        serde_json::json!({
            "matching_strategy": self.matching_strategy.as_str(),
            "mentors_per_mentee": self.mentors_per_mentee,
            "allow_other_courses": self.allow_other_courses,
            "starts_at": self.starts_at.to_rfc3339(),
            "ends_at": self.ends_at.map(|ends_at| ends_at.to_rfc3339()),
        })
    }

    /// Indica se novas inscrições são aceitas neste instante.
    ///
    /// Exige status [`MentorshipProgramStatus::Open`] e instante dentro da
    /// vigência: a partir de `starts_at` e, quando houver `ends_at`, antes dele.
    pub fn accepts_enrollment(&self, now: DateTime<Utc>) -> bool {
        self.accepts_activity(now)
    }

    /// Indica se novos vínculos são aceitos neste instante.
    ///
    /// Mesmas condições de [`Self::accepts_enrollment`]: programa aberto e
    /// dentro das datas. Rascunho e encerrado recusam.
    pub fn accepts_match(&self, now: DateTime<Utc>) -> bool {
        self.accepts_activity(now)
    }

    /// Indica se uma nova execução de matching é aceita neste instante.
    ///
    /// Mesmas condições de [`Self::accepts_enrollment`]: programa aberto e
    /// dentro das datas. Rascunho e encerrado recusam.
    pub fn accepts_new_run(&self, now: DateTime<Utc>) -> bool {
        self.accepts_activity(now)
    }

    /// Programa aberto e instante dentro da vigência operacional.
    fn accepts_activity(&self, now: DateTime<Utc>) -> bool {
        self.status == MentorshipProgramStatus::Open && self.is_within_window(now)
    }

    /// `now >= starts_at` e, se houver término, `now < ends_at`.
    fn is_within_window(&self, now: DateTime<Utc>) -> bool {
        now >= self.starts_at && self.ends_at.is_none_or(|ends_at| now < ends_at)
    }
}

/// Configuração normalizada: nome aparado, padrinhos por calouro, início e término.
type NormalizedConfig = (String, i32, DateTime<Utc>, Option<DateTime<Utc>>);

/// Valida e normaliza a configuração compartilhada por criação e reconfiguração.
fn validate_config(config: &ProgramConfig) -> Result<NormalizedConfig, InvalidProgram> {
    let name = config.name.trim();
    if name.is_empty() || config.mentors_per_mentee < 1 {
        return Err(InvalidProgram);
    }
    if config
        .ends_at
        .is_some_and(|ends_at| ends_at <= config.starts_at)
    {
        return Err(InvalidProgram);
    }

    Ok((
        name.to_owned(),
        config.mentors_per_mentee,
        config.starts_at,
        config.ends_at,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(year: i32, month: u32, day: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, 12, 0, 0).unwrap()
    }

    fn config() -> ProgramConfig {
        ProgramConfig {
            name: " Apadrinhamento 2026.1 ".into(),
            matching_strategy: MatchingStrategy::Manual,
            mentors_per_mentee: 2,
            allow_other_courses: false,
            starts_at: at(2026, 3, 1),
            ends_at: Some(at(2026, 7, 1)),
        }
    }

    fn draft_program() -> MentorshipProgram {
        MentorshipProgram::draft(Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), config()).unwrap()
    }

    #[test]
    fn draft_normalizes_name_and_rejects_invalid_config() {
        let program = draft_program();
        assert_eq!(program.name(), "Apadrinhamento 2026.1");
        assert_eq!(program.status(), MentorshipProgramStatus::Draft);
        assert_eq!(program.matching_strategy(), MatchingStrategy::Manual);
        assert_eq!(program.mentors_per_mentee(), 2);
        assert!(!program.allow_other_courses());

        for (name, mentors, ends_at) in [
            (" ", 2, Some(at(2026, 7, 1))),
            ("ok", 0, Some(at(2026, 7, 1))),
            ("ok", -1, Some(at(2026, 7, 1))),
            ("ok", 1, Some(at(2026, 3, 1))),
            ("ok", 1, Some(at(2026, 2, 1))),
        ] {
            let result = MentorshipProgram::draft(
                Uuid::new_v4(),
                Uuid::new_v4(),
                Uuid::new_v4(),
                ProgramConfig {
                    name: name.into(),
                    mentors_per_mentee: mentors,
                    ends_at,
                    ..config()
                },
            );
            assert_eq!(result.err(), Some(InvalidProgram));
        }
    }

    #[test]
    fn open_and_close_follow_draft_open_closed() {
        let mut program = draft_program();
        let now = at(2026, 4, 1);

        assert!(!program.accepts_enrollment(now));
        assert!(!program.accepts_match(now));
        assert!(!program.accepts_new_run(now));

        assert!(program.close().is_err());
        assert_eq!(program.status(), MentorshipProgramStatus::Draft);

        program.open().unwrap();
        assert_eq!(program.status(), MentorshipProgramStatus::Open);
        assert!(program.accepts_enrollment(now));
        assert!(program.accepts_match(now));
        assert!(program.accepts_new_run(now));

        assert!(program.open().is_err());

        program.close().unwrap();
        assert_eq!(program.status(), MentorshipProgramStatus::Closed);
        assert!(!program.accepts_enrollment(now));
        assert!(!program.accepts_match(now));
        assert!(!program.accepts_new_run(now));
        assert!(program.close().is_err());
        assert!(program.open().is_err());
    }

    #[test]
    fn open_program_respects_activity_window() {
        let mut program = draft_program();
        program.open().unwrap();

        assert!(!program.accepts_enrollment(at(2026, 2, 28)));
        assert!(program.accepts_enrollment(at(2026, 3, 1)));
        assert!(program.accepts_match(at(2026, 6, 30)));
        assert!(!program.accepts_new_run(at(2026, 7, 1)));
        assert!(!program.accepts_enrollment(at(2026, 8, 1)));
    }

    #[test]
    fn open_program_without_end_accepts_after_start() {
        let mut program = MentorshipProgram::draft(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            ProgramConfig {
                ends_at: None,
                ..config()
            },
        )
        .unwrap();
        program.open().unwrap();

        assert!(program.accepts_enrollment(at(2026, 3, 1)));
        assert!(program.accepts_match(at(2030, 1, 1)));
    }

    #[test]
    fn reconfigure_works_until_closed_and_preserves_existing_limit_semantics() {
        let mut program = draft_program();

        program
            .reconfigure(ProgramConfig {
                name: " Novo nome ".into(),
                matching_strategy: MatchingStrategy::Criteria,
                mentors_per_mentee: 1,
                allow_other_courses: true,
                starts_at: at(2026, 4, 1),
                ends_at: None,
            })
            .unwrap();

        assert_eq!(program.name(), "Novo nome");
        assert_eq!(program.matching_strategy(), MatchingStrategy::Criteria);
        assert_eq!(program.mentors_per_mentee(), 1);
        assert!(program.allow_other_courses());
        assert_eq!(program.starts_at(), at(2026, 4, 1));
        assert!(program.ends_at().is_none());
        assert_eq!(program.status(), MentorshipProgramStatus::Draft);

        program.open().unwrap();
        program
            .reconfigure(ProgramConfig {
                mentors_per_mentee: 3,
                ..config()
            })
            .unwrap();
        assert_eq!(program.mentors_per_mentee(), 3);

        program.close().unwrap();
        let before = program.clone();
        assert!(program.reconfigure(config()).is_err());
        assert_eq!(program.name(), before.name());
        assert_eq!(program.mentors_per_mentee(), before.mentors_per_mentee());
        assert_eq!(program.status(), MentorshipProgramStatus::Closed);
    }

    #[test]
    fn only_manual_strategy_is_enabled_in_mvp() {
        assert!(MatchingStrategy::Manual.is_enabled());
        for strategy in [
            MatchingStrategy::Criteria,
            MatchingStrategy::Secrets,
            MatchingStrategy::Neural,
        ] {
            assert!(!strategy.is_enabled());
            let config = ProgramConfig {
                matching_strategy: strategy,
                ..config()
            };
            assert_eq!(
                config.ensure_strategy_enabled(),
                Err(UnavailableStrategy(strategy))
            );
        }
        assert!(config().ensure_strategy_enabled().is_ok());
    }

    #[test]
    fn reconfigure_enabled_rejects_unavailable_strategy_and_leaves_program_intact() {
        let mut program = draft_program();
        let before = program.clone();

        let result = program.reconfigure_enabled(ProgramConfig {
            name: "Outro nome".into(),
            matching_strategy: MatchingStrategy::Neural,
            mentors_per_mentee: 5,
            ..config()
        });

        assert_eq!(
            result.err(),
            Some(ReconfigurationError::StrategyUnavailable(
                UnavailableStrategy(MatchingStrategy::Neural)
            ))
        );
        assert_eq!(program.name(), before.name());
        assert_eq!(program.matching_strategy(), MatchingStrategy::Manual);
        assert_eq!(program.mentors_per_mentee(), before.mentors_per_mentee());

        let invalid = program.reconfigure_enabled(ProgramConfig {
            mentors_per_mentee: 0,
            ..config()
        });
        assert_eq!(
            invalid.err(),
            Some(ReconfigurationError::Invalid(InvalidProgram))
        );

        assert!(
            program
                .reconfigure_enabled(ProgramConfig {
                    mentors_per_mentee: 4,
                    ..config()
                })
                .is_ok()
        );
        assert_eq!(program.mentors_per_mentee(), 4);
    }

    #[test]
    fn reconfigure_reports_effect_on_existing_participants_and_matches() {
        let mut program = MentorshipProgram::draft(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            ProgramConfig {
                allow_other_courses: true,
                mentors_per_mentee: 3,
                ..config()
            },
        )
        .unwrap();
        program.open().unwrap();

        let unchanged = program
            .reconfigure(ProgramConfig {
                allow_other_courses: true,
                mentors_per_mentee: 3,
                ..config()
            })
            .unwrap();
        assert!(!unchanged.strategy_changed());
        assert!(!unchanged.mentors_per_mentee_reduced());
        assert!(!unchanged.other_courses_disabled());
        assert!(!unchanged.requires_existing_review());

        let raised = program
            .reconfigure(ProgramConfig {
                allow_other_courses: true,
                mentors_per_mentee: 5,
                ..config()
            })
            .unwrap();
        assert!(!raised.mentors_per_mentee_reduced());
        assert_eq!(raised.previous_mentors_per_mentee(), 3);

        let restricted = program
            .reconfigure(ProgramConfig {
                matching_strategy: MatchingStrategy::Criteria,
                allow_other_courses: false,
                mentors_per_mentee: 1,
                ..config()
            })
            .unwrap();
        assert!(restricted.strategy_changed());
        assert_eq!(restricted.previous_strategy(), MatchingStrategy::Manual);
        assert!(restricted.mentors_per_mentee_reduced());
        assert_eq!(restricted.previous_mentors_per_mentee(), 5);
        assert!(restricted.other_courses_disabled());
        assert!(restricted.requires_existing_review());
        assert_eq!(program.status(), MentorshipProgramStatus::Open);

        // Ligar de novo não é uma restrição.
        let reopened_scope = program
            .reconfigure(ProgramConfig {
                matching_strategy: MatchingStrategy::Criteria,
                allow_other_courses: true,
                mentors_per_mentee: 1,
                ..config()
            })
            .unwrap();
        assert!(!reopened_scope.other_courses_disabled());
    }

    #[test]
    fn configuration_snapshot_describes_current_configuration() {
        let mut program = draft_program();
        let snapshot = program.configuration_snapshot();

        assert_eq!(snapshot["matching_strategy"], "manual");
        assert_eq!(snapshot["mentors_per_mentee"], 2);
        assert_eq!(snapshot["allow_other_courses"], false);
        assert_eq!(snapshot["starts_at"], at(2026, 3, 1).to_rfc3339());
        assert_eq!(snapshot["ends_at"], at(2026, 7, 1).to_rfc3339());

        program
            .reconfigure(ProgramConfig {
                mentors_per_mentee: 1,
                ends_at: None,
                ..config()
            })
            .unwrap();

        // Fotografia anterior não muda; a nova reflete a reconfiguração.
        assert_eq!(snapshot["mentors_per_mentee"], 2);
        let updated = program.configuration_snapshot();
        assert_eq!(updated["mentors_per_mentee"], 1);
        assert!(updated["ends_at"].is_null());
    }
}
