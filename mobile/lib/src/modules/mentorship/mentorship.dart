/// Operações e modelos do apadrinhamento consumidos por outros módulos do CApp.
///
/// Expõe a configuração do programa (§ 9.4 e § 9.6): modelos, a porta do
/// gateway, as falhas tipadas e o serviço. Adaptadores concretos e DTOs de rede
/// ficam fora desta fachada e são ligados na raiz de composição.
library;

export 'application/models/matching_strategy.dart' show MatchingStrategy;
export 'application/models/program_status.dart' show ProgramStatus;
export 'application/models/program_configuration.dart'
    show ProgramConfiguration;
export 'application/models/mentorship_program.dart' show MentorshipProgram;
export 'application/models/reconfiguration_effect.dart'
    show ReconfigurationEffect, ConfiguredProgram;
export 'application/program_configuration_failure.dart'
    show ProgramConfigurationFailure, ProgramConfigurationFailureReason;
export 'application/ports/program_configuration_gateway.dart'
    show ProgramConfigurationGateway;
export 'application/program_configuration_service.dart'
    show ProgramConfigurationService;
