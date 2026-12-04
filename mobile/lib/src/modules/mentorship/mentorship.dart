/// Operações e modelos do apadrinhamento consumidos por outros módulos do CApp.
///
/// Expõe a configuração do programa (§ 9.4 e § 9.6) e a inscrição e o
/// gerenciamento de participantes (§ 9.1) e o pareamento manual (§ 9.2):
/// modelos, as portas dos gateways, as falhas tipadas e os serviços. Adaptadores concretos e DTOs de rede ficam
/// fora desta fachada e são ligados na raiz de composição.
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
export 'application/models/participant_role.dart' show ParticipantRole;
export 'application/models/participant_status.dart' show ParticipantStatus;
export 'application/models/mentorship_participant.dart'
    show MentorshipParticipant, ParticipantSummary;
export 'application/models/open_program.dart' show OpenProgram;
export 'application/participation_failure.dart'
    show ParticipationFailure, ParticipationFailureReason;
export 'application/ports/participation_gateway.dart' show ParticipationGateway;
export 'application/participation_service.dart' show ParticipationService;
export 'application/models/pairing_status.dart' show PairingStatus;
export 'application/models/mentorship_pairing.dart'
    show MentorshipPairing, PairingSummary;
export 'application/pairing_failure.dart'
    show PairingFailure, PairingFailureReason, PairingRefusal;
export 'application/ports/pairing_gateway.dart' show PairingGateway;
export 'application/pairing_service.dart' show PairingService;
