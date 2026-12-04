/// Fachada do protocolo HTTP do apadrinhamento.
///
/// Reúne [MentorshipApi] e os DTOs trocados com o backend. Fica na
/// infraestrutura compartilhada, separada da fachada de aplicação do módulo
/// `mentorship`, que possui modelos de nomes semelhantes. O gateway do módulo
/// consome estes tipos e os converte antes de entregá-los ao caso de uso.
///
/// Importar a fachada não cria Dio, obtém tokens nem inicia chamadas HTTP.
library;

export 'mentorship_api.dart' show MentorshipApi;
export 'dto/program_configuration_request.dart'
    show ProgramConfigurationRequest;
export 'dto/program_response.dart' show ProgramResponse;
export 'dto/reconfiguration_effect_response.dart'
    show ReconfigurationEffectResponse;
export 'dto/configured_program_response.dart' show ConfiguredProgramResponse;
export 'dto/enrollment_request.dart' show EnrollmentRequest;
export 'dto/open_program_response.dart' show OpenProgramResponse;
export 'dto/open_program_list_response.dart' show OpenProgramListResponse;
export 'dto/participant_response.dart' show ParticipantResponse;
export 'dto/participant_summary_response.dart' show ParticipantSummaryResponse;
export 'dto/participant_list_response.dart' show ParticipantListResponse;
export 'dto/assign_pairing_request.dart' show AssignPairingRequest;
export 'dto/pairing_response.dart' show PairingResponse;
export 'dto/pairing_summary_response.dart' show PairingSummaryResponse;
export 'dto/pairing_list_response.dart' show PairingListResponse;
