/// Casos de uso da configuração do programa de apadrinhamento (§ 9.4 e § 9.6).
///
/// A configuração cobre a estratégia ativa, os padrinhos por calouro, o alcance
/// entre cursos (§ 9.6) e a vigência. Reconfigurar não retroage sobre
/// participantes e vínculos existentes.
library;

import 'models/mentorship_program.dart';
import 'models/program_configuration.dart';
import 'models/reconfiguration_effect.dart';
import 'ports/program_configuration_gateway.dart';
import 'program_configuration_failure.dart';

/// Coordena criação, leitura, reconfiguração, abertura e encerramento.
///
/// Recusa localmente configuração claramente inválida, poupando a ida ao
/// servidor, e delega ao [ProgramConfigurationGateway]. A permissão e a
/// estratégia habilitada continuam sendo decididas pelo servidor; este serviço
/// não tenta reproduzi-las. Não guarda estado: cada chamada reflete o servidor.
final class ProgramConfigurationService {
  /// Cria o serviço sobre [gateway].
  ProgramConfigurationService(this._gateway);

  final ProgramConfigurationGateway _gateway;

  /// Consulta os programas da gestão do CA, incluindo rascunhos e encerrados.
  Future<List<MentorshipProgram>> listPrograms(String caId) =>
      _gateway.listPrograms(caId);

  /// Cria um programa em rascunho para o CA [caId].
  ///
  /// Lança [ProgramConfigurationFailure] com `invalidConfiguration` se
  /// [config] não passar em [ProgramConfiguration.isValid].
  Future<MentorshipProgram> create(
    String caId,
    ProgramConfiguration config,
  ) async {
    _requireValid(config);
    return _gateway.create(caId, config);
  }

  /// Lê a configuração e o estado do programa [programId].
  Future<MentorshipProgram> read(String programId) => _gateway.read(programId);

  /// Substitui a configuração de [programId] e informa o efeito da mudança.
  ///
  /// Mesma validação local de [create]. Reduzir o limite de padrinhos ou
  /// desligar o alcance multicurso não altera vínculos nem participantes
  /// existentes; o [ReconfigurationEffect] devolvido diz o que revisar.
  Future<ConfiguredProgram> configure(
    String programId,
    ProgramConfiguration config,
  ) async {
    _requireValid(config);
    return _gateway.configure(programId, config);
  }

  /// Abre um programa em rascunho.
  Future<MentorshipProgram> open(String programId) => _gateway.open(programId);

  /// Encerra um programa aberto. Vínculos vigentes não são encerrados.
  Future<MentorshipProgram> close(String programId) =>
      _gateway.close(programId);

  void _requireValid(ProgramConfiguration config) {
    if (!config.isValid) {
      throw const ProgramConfigurationFailure(
        ProgramConfigurationFailureReason.invalidConfiguration,
      );
    }
  }
}
