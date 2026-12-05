//! Casos de uso de configuração do programa de apadrinhamento (§ 9.4).
//!
//! Cada operação confere a permissão pela porta [`MentorshipAuthorization`] antes
//! de validar o conteúdo, para que quem não pode gerir não descubra regras nem
//! estados. Alterações em programa existente leem sob bloqueio
//! ([`MentorshipProgramRepository::lock`]), de modo que configuração, abertura e
//! encerramento não corram entre si.
//!
//! Nenhuma mudança retroage sobre participantes ou vínculos existentes: o
//! [`ReconfigurationEffect`] devolvido por [`ProgramConfigurationService::configure`]
//! só informa o que merece revisão.

use uuid::Uuid;

use super::super::{
    commands::{CloseProgram, ConfigureProgram, CreateProgram, OpenProgram},
    error::ProgramError,
    ports::{MentorshipAuthorization, MentorshipProgramRepository, ProgramTransaction},
    queries::GetProgramConfiguration,
};
use crate::modules::mentorship::domain::MentorshipProgramStatus;
use crate::modules::mentorship::domain::entities::MentorshipProgram;
use crate::modules::mentorship::domain::entities::program::ReconfigurationEffect;

/// Programa reconfigurado e o que a mudança alterou.
#[derive(Debug, Clone)]
pub struct ConfiguredProgram {
    /// Estado gravado após a reconfiguração.
    pub program: MentorshipProgram,
    /// Indicadores para revisar participantes e vínculos existentes.
    pub effect: ReconfigurationEffect,
}

/// Coordena domínio, autorização e persistência da configuração do programa.
#[derive(Debug, Clone)]
pub struct ProgramConfigurationService<R, A> {
    repository: R,
    authorization: A,
}

impl<R, A> ProgramConfigurationService<R, A>
where
    R: MentorshipProgramRepository,
    A: MentorshipAuthorization,
{
    /// Monta o serviço sobre as portas de persistência e autorização.
    pub fn new(repository: R, authorization: A) -> Self {
        Self {
            repository,
            authorization,
        }
    }

    /// Lista os programas do CA depois de verificar a permissão de gestão.
    pub async fn list_programs(
        &self,
        actor: Uuid,
        ca_id: Uuid,
    ) -> Result<Vec<MentorshipProgram>, ProgramError> {
        if !self.authorization.can_create_program(actor, ca_id).await? {
            return Err(ProgramError::Forbidden);
        }
        self.repository.list_for_management(ca_id).await
    }

    /// Cria um programa em rascunho com a configuração inicial.
    ///
    /// # Erros
    ///
    /// - [`ProgramError::Forbidden`] se o ator não pode criar programas no CA.
    /// - [`ProgramError::StrategyUnavailable`] se a estratégia não está habilitada.
    /// - [`ProgramError::InvalidConfiguration`] para nome vazio, limite não
    ///   positivo ou datas inválidas.
    /// - [`ProgramError::NotFound`] se o CA não existe.
    pub async fn create(&self, command: CreateProgram) -> Result<MentorshipProgram, ProgramError> {
        if !self
            .authorization
            .can_create_program(command.actor, command.ca_id)
            .await?
        {
            return Err(ProgramError::Forbidden);
        }
        command.config.ensure_strategy_enabled()?;
        let program =
            MentorshipProgram::draft(Uuid::new_v4(), command.ca_id, command.actor, command.config)
                .map_err(|_| ProgramError::InvalidConfiguration)?;

        self.repository.insert(&program).await?;
        Ok(program)
    }

    /// Lê a configuração e o estado do programa.
    ///
    /// # Erros
    ///
    /// [`ProgramError::NotFound`] se o programa não existe e
    /// [`ProgramError::Forbidden`] se o ator não pode geri-lo.
    pub async fn get_configuration(
        &self,
        query: GetProgramConfiguration,
    ) -> Result<MentorshipProgram, ProgramError> {
        let program = self
            .repository
            .find(query.program_id)
            .await?
            .ok_or(ProgramError::NotFound)?;
        self.ensure_can_manage(query.actor, &program).await?;
        Ok(program)
    }

    /// Substitui a configuração de um programa em rascunho ou aberto.
    ///
    /// # Erros
    ///
    /// - [`ProgramError::NotFound`] e [`ProgramError::Forbidden`], como em
    ///   [`Self::get_configuration`].
    /// - [`ProgramError::InvalidState`] se o programa está encerrado.
    /// - [`ProgramError::StrategyUnavailable`] se a estratégia não está habilitada.
    /// - [`ProgramError::InvalidConfiguration`] pelas regras de
    ///   [`MentorshipProgram::reconfigure`].
    ///
    /// Em erro nada é gravado.
    pub async fn configure(
        &self,
        command: ConfigureProgram,
    ) -> Result<ConfiguredProgram, ProgramError> {
        let (mut program, transaction) = self
            .lock_manageable(command.actor, command.program_id)
            .await?;
        if program.status() == MentorshipProgramStatus::Closed {
            return Err(ProgramError::InvalidState);
        }

        let effect = program.reconfigure_enabled(command.config)?;
        transaction.save(&program).await?;
        Ok(ConfiguredProgram { program, effect })
    }

    /// Abre um programa em rascunho.
    ///
    /// # Erros
    ///
    /// [`ProgramError::NotFound`], [`ProgramError::Forbidden`] e
    /// [`ProgramError::InvalidState`] se o programa não está em rascunho.
    pub async fn open(&self, command: OpenProgram) -> Result<MentorshipProgram, ProgramError> {
        let (mut program, transaction) = self
            .lock_manageable(command.actor, command.program_id)
            .await?;
        program.open().map_err(|_| ProgramError::InvalidState)?;
        transaction.save(&program).await?;
        Ok(program)
    }

    /// Encerra um programa aberto. Vínculos vigentes não são encerrados.
    ///
    /// # Erros
    ///
    /// [`ProgramError::NotFound`], [`ProgramError::Forbidden`] e
    /// [`ProgramError::InvalidState`] se o programa não está aberto.
    pub async fn close(&self, command: CloseProgram) -> Result<MentorshipProgram, ProgramError> {
        let (mut program, transaction) = self
            .lock_manageable(command.actor, command.program_id)
            .await?;
        program.close().map_err(|_| ProgramError::InvalidState)?;
        transaction.save(&program).await?;
        Ok(program)
    }

    async fn ensure_can_manage(
        &self,
        actor: Uuid,
        program: &MentorshipProgram,
    ) -> Result<(), ProgramError> {
        if self
            .authorization
            .can_manage_program(actor, program)
            .await?
        {
            Ok(())
        } else {
            Err(ProgramError::Forbidden)
        }
    }

    /// Bloqueia o programa e confere a permissão. Em recusa, descarta a transação.
    async fn lock_manageable(
        &self,
        actor: Uuid,
        program_id: Uuid,
    ) -> Result<(MentorshipProgram, R::Transaction), ProgramError> {
        let (program, transaction) = self
            .repository
            .lock(program_id)
            .await?
            .ok_or(ProgramError::NotFound)?;
        self.ensure_can_manage(actor, &program).await?;
        Ok((program, transaction))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::mentorship::domain::MatchingStrategy;
    use crate::modules::mentorship::domain::entities::program::ProgramConfig;
    use chrono::{TimeZone, Utc};
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    type Store = Arc<Mutex<HashMap<Uuid, MentorshipProgram>>>;

    /// Repositório em memória. `known_cas` simula a FK do banco.
    #[derive(Clone, Default)]
    struct FakeRepository {
        programs: Store,
        known_cas: Arc<Mutex<Vec<Uuid>>>,
        fail_save: bool,
    }

    struct FakeTransaction {
        programs: Store,
        fail: bool,
    }

    #[async_trait::async_trait]
    impl MentorshipProgramRepository for FakeRepository {
        type Transaction = FakeTransaction;

        async fn insert(&self, program: &MentorshipProgram) -> Result<(), ProgramError> {
            if !self.known_cas.lock().unwrap().contains(&program.ca_id()) {
                return Err(ProgramError::NotFound);
            }
            self.programs
                .lock()
                .unwrap()
                .insert(program.id(), program.clone());
            Ok(())
        }

        async fn list_for_management(
            &self,
            _ca_id: Uuid,
        ) -> Result<Vec<MentorshipProgram>, ProgramError> {
            Ok(Vec::new())
        }

        async fn find(&self, id: Uuid) -> Result<Option<MentorshipProgram>, ProgramError> {
            Ok(self.programs.lock().unwrap().get(&id).cloned())
        }

        async fn lock(
            &self,
            id: Uuid,
        ) -> Result<Option<(MentorshipProgram, FakeTransaction)>, ProgramError> {
            Ok(self.programs.lock().unwrap().get(&id).cloned().map(|p| {
                (
                    p,
                    FakeTransaction {
                        programs: self.programs.clone(),
                        fail: self.fail_save,
                    },
                )
            }))
        }
    }

    #[async_trait::async_trait]
    impl ProgramTransaction for FakeTransaction {
        async fn save(self, program: &MentorshipProgram) -> Result<(), ProgramError> {
            if self.fail {
                return Err(ProgramError::Storage("falha simulada".into()));
            }
            self.programs
                .lock()
                .unwrap()
                .insert(program.id(), program.clone());
            Ok(())
        }
    }

    /// Autoriza a conta definida pela fixture.
    #[derive(Clone)]
    struct FakeAuthorization {
        allowed: Uuid,
    }

    #[async_trait::async_trait]
    impl MentorshipAuthorization for FakeAuthorization {
        async fn can_create_program(
            &self,
            actor: Uuid,
            _ca_id: Uuid,
        ) -> Result<bool, ProgramError> {
            Ok(actor == self.allowed)
        }

        async fn can_manage_program(
            &self,
            actor: Uuid,
            _program: &MentorshipProgram,
        ) -> Result<bool, ProgramError> {
            Ok(actor == self.allowed)
        }
    }

    struct Fixture {
        service: ProgramConfigurationService<FakeRepository, FakeAuthorization>,
        repository: FakeRepository,
        manager: Uuid,
        ca_id: Uuid,
    }

    fn fixture() -> Fixture {
        let manager = Uuid::new_v4();
        let ca_id = Uuid::new_v4();
        let repository = FakeRepository::default();
        repository.known_cas.lock().unwrap().push(ca_id);
        Fixture {
            service: ProgramConfigurationService::new(
                repository.clone(),
                FakeAuthorization { allowed: manager },
            ),
            repository,
            manager,
            ca_id,
        }
    }

    fn config() -> ProgramConfig {
        ProgramConfig {
            name: "Apadrinhamento 2026.1".into(),
            matching_strategy: MatchingStrategy::Manual,
            mentors_per_mentee: 2,
            allow_other_courses: true,
            starts_at: Utc.with_ymd_and_hms(2026, 3, 1, 12, 0, 0).unwrap(),
            ends_at: None,
        }
    }

    async fn created(f: &Fixture) -> MentorshipProgram {
        f.service
            .create(CreateProgram {
                actor: f.manager,
                ca_id: f.ca_id,
                config: config(),
            })
            .await
            .unwrap()
    }

    fn stored(f: &Fixture, id: Uuid) -> MentorshipProgram {
        f.repository
            .programs
            .lock()
            .unwrap()
            .get(&id)
            .cloned()
            .unwrap()
    }

    #[tokio::test]
    async fn create_persists_draft_with_actor_as_creator() {
        let f = fixture();
        let program = created(&f).await;

        assert_eq!(program.status(), MentorshipProgramStatus::Draft);
        assert_eq!(program.created_by_id(), f.manager);
        assert_eq!(program.ca_id(), f.ca_id);
        assert_eq!(stored(&f, program.id()).mentors_per_mentee(), 2);
    }

    #[tokio::test]
    async fn create_refuses_unauthorized_unavailable_invalid_and_unknown_ca() {
        let f = fixture();
        let command = |actor, ca_id, config| CreateProgram {
            actor,
            ca_id,
            config,
        };

        let forbidden = f
            .service
            .create(command(Uuid::new_v4(), f.ca_id, config()))
            .await;
        assert!(matches!(forbidden, Err(ProgramError::Forbidden)));

        for strategy in [
            MatchingStrategy::Criteria,
            MatchingStrategy::Secrets,
            MatchingStrategy::Neural,
        ] {
            let result = f
                .service
                .create(command(
                    f.manager,
                    f.ca_id,
                    ProgramConfig {
                        matching_strategy: strategy,
                        ..config()
                    },
                ))
                .await;
            assert!(matches!(result, Err(ProgramError::StrategyUnavailable(s)) if s == strategy));
        }

        for mentors_per_mentee in [0, -3] {
            let result = f
                .service
                .create(command(
                    f.manager,
                    f.ca_id,
                    ProgramConfig {
                        mentors_per_mentee,
                        ..config()
                    },
                ))
                .await;
            assert!(matches!(result, Err(ProgramError::InvalidConfiguration)));
        }

        let unknown_ca = f
            .service
            .create(command(f.manager, Uuid::new_v4(), config()))
            .await;
        assert!(matches!(unknown_ca, Err(ProgramError::NotFound)));
        assert!(f.repository.programs.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn configure_updates_stored_program_and_reports_effect() {
        let f = fixture();
        let program = created(&f).await;

        let configured = f
            .service
            .configure(ConfigureProgram {
                actor: f.manager,
                program_id: program.id(),
                config: ProgramConfig {
                    mentors_per_mentee: 1,
                    allow_other_courses: false,
                    ..config()
                },
            })
            .await
            .unwrap();

        assert!(configured.effect.mentors_per_mentee_reduced());
        assert!(configured.effect.other_courses_disabled());
        let saved = stored(&f, program.id());
        assert_eq!(saved.mentors_per_mentee(), 1);
        assert!(!saved.allow_other_courses());
    }

    #[tokio::test]
    async fn configure_refuses_without_changing_stored_program() {
        let f = fixture();
        let program = created(&f).await;
        let command = |actor, config| ConfigureProgram {
            actor,
            program_id: program.id(),
            config,
        };

        let forbidden = f.service.configure(command(Uuid::new_v4(), config())).await;
        assert!(matches!(forbidden, Err(ProgramError::Forbidden)));

        let unavailable = f
            .service
            .configure(command(
                f.manager,
                ProgramConfig {
                    matching_strategy: MatchingStrategy::Neural,
                    ..config()
                },
            ))
            .await;
        assert!(matches!(
            unavailable,
            Err(ProgramError::StrategyUnavailable(MatchingStrategy::Neural))
        ));

        let invalid = f
            .service
            .configure(command(
                f.manager,
                ProgramConfig {
                    mentors_per_mentee: 0,
                    ..config()
                },
            ))
            .await;
        assert!(matches!(invalid, Err(ProgramError::InvalidConfiguration)));

        let missing = f
            .service
            .configure(ConfigureProgram {
                actor: f.manager,
                program_id: Uuid::new_v4(),
                config: config(),
            })
            .await;
        assert!(matches!(missing, Err(ProgramError::NotFound)));

        assert_eq!(stored(&f, program.id()).mentors_per_mentee(), 2);
    }

    #[tokio::test]
    async fn open_and_close_follow_lifecycle_and_reject_invalid_transitions() {
        let f = fixture();
        let program = created(&f).await;
        let open = OpenProgram {
            actor: f.manager,
            program_id: program.id(),
        };
        let close = CloseProgram {
            actor: f.manager,
            program_id: program.id(),
        };

        assert!(matches!(
            f.service.close(close).await,
            Err(ProgramError::InvalidState)
        ));
        assert!(matches!(
            f.service
                .open(OpenProgram {
                    actor: Uuid::new_v4(),
                    ..open
                })
                .await,
            Err(ProgramError::Forbidden)
        ));
        assert_eq!(
            stored(&f, program.id()).status(),
            MentorshipProgramStatus::Draft
        );

        f.service.open(open).await.unwrap();
        assert_eq!(
            stored(&f, program.id()).status(),
            MentorshipProgramStatus::Open
        );
        assert!(matches!(
            f.service.open(open).await,
            Err(ProgramError::InvalidState)
        ));

        f.service.close(close).await.unwrap();
        assert_eq!(
            stored(&f, program.id()).status(),
            MentorshipProgramStatus::Closed
        );

        let reconfigure = f
            .service
            .configure(ConfigureProgram {
                actor: f.manager,
                program_id: program.id(),
                config: config(),
            })
            .await;
        assert!(matches!(reconfigure, Err(ProgramError::InvalidState)));
    }

    #[tokio::test]
    async fn get_configuration_requires_management_permission() {
        let f = fixture();
        let program = created(&f).await;

        let read = f
            .service
            .get_configuration(GetProgramConfiguration {
                actor: f.manager,
                program_id: program.id(),
            })
            .await
            .unwrap();
        assert_eq!(read.id(), program.id());
        assert_eq!(read.matching_strategy(), MatchingStrategy::Manual);

        assert!(matches!(
            f.service
                .get_configuration(GetProgramConfiguration {
                    actor: Uuid::new_v4(),
                    program_id: program.id(),
                })
                .await,
            Err(ProgramError::Forbidden)
        ));
        assert!(matches!(
            f.service
                .get_configuration(GetProgramConfiguration {
                    actor: f.manager,
                    program_id: Uuid::new_v4(),
                })
                .await,
            Err(ProgramError::NotFound)
        ));
    }

    #[tokio::test]
    async fn storage_failure_is_propagated_and_does_not_persist() {
        let mut f = fixture();
        let program = created(&f).await;
        f.repository.fail_save = true;
        let service = ProgramConfigurationService::new(
            f.repository.clone(),
            FakeAuthorization { allowed: f.manager },
        );

        let result = service
            .open(OpenProgram {
                actor: f.manager,
                program_id: program.id(),
            })
            .await;

        assert!(matches!(result, Err(ProgramError::Storage(_))));
        assert_eq!(
            stored(&f, program.id()).status(),
            MentorshipProgramStatus::Draft
        );
    }
}
