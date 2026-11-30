/// API de apresentação do módulo de apadrinhamento.
///
/// Expõe a tela de configuração do programa (§ 9.4) para a camada app, sem
/// revelar o caminho interno nem adaptadores de rede. A composição entrega o
/// serviço já construído e os identificadores do programa ou do CA.
library;

export 'presentation/program_configuration_page.dart'
    show ProgramConfigurationPage;
