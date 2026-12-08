/// API de apresentação do módulo de apadrinhamento.
///
/// Expõe as telas de configuração do programa (§ 9.4), de inscrição do
/// estudante e de gerenciamento de participantes (§ 9.1) e de pareamento manual (§ 9.2) para a camada app, sem
/// revelar o caminho interno nem adaptadores de rede. A composição entrega o
/// serviço já construído e os identificadores do programa ou do CA.
library;

export 'presentation/program_configuration_page.dart'
    show ProgramConfigurationPage;
export 'presentation/participation_page.dart' show ParticipationPage;
export 'presentation/participants_management_page.dart'
    show ParticipantsManagementPage;
export 'presentation/manual_pairing_page.dart' show ManualPairingPage;
export 'presentation/mentorship_management_page.dart'
    show MentorshipManagementPage;
export 'presentation/mentorship_section.dart' show MentorshipSection;
