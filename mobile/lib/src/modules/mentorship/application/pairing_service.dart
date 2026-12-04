/// Casos de uso do pareamento manual de padrinhos e afilhados (§ 9.2).
///
/// A gestão escolhe um veterano e um calouro inscritos, confirma o par e
/// consulta os vínculos do programa. Encerrar vínculos e o pareamento
/// automático ficam fora deste serviço.
library;

import 'models/mentorship_pairing.dart';
import 'models/pairing_status.dart';
import 'pairing_failure.dart';
import 'ports/pairing_gateway.dart';

/// Coordena a confirmação do par e a listagem de vínculos.
///
/// Permissão de gestão, papéis, situação dos participantes, janela do programa
/// e limite de padrinhos por calouro são decididos pelo servidor; este serviço
/// só recusa localmente a seleção incompleta, que não precisa de rede. Não
/// guarda estado: cada chamada reflete o servidor.
final class PairingService {
  /// Cria o serviço sobre [gateway].
  PairingService(this._gateway);

  final PairingGateway _gateway;

  /// Confirma o par formado pelas inscrições [mentorId] e [menteeId].
  ///
  /// Lança `PairingFailureReason.incompleteSelection`, sem chamar o servidor,
  /// se faltar o padrinho, o afilhado ou os dois (nulos ou vazios).
  Future<MentorshipPairing> assign(
    String programId, {
    required String? mentorId,
    required String? menteeId,
  }) {
    if (mentorId == null ||
        mentorId.isEmpty ||
        menteeId == null ||
        menteeId.isEmpty) {
      throw const PairingFailure(PairingFailureReason.incompleteSelection);
    }
    return _gateway.assign(programId, mentorId: mentorId, menteeId: menteeId);
  }

  /// Lista os vínculos de [programId] (somente gestor).
  ///
  /// Sem [status], devolve vigentes e encerrados.
  Future<List<PairingSummary>> listPairings(
    String programId, {
    PairingStatus? status,
  }) => _gateway.list(programId, status: status);
}
