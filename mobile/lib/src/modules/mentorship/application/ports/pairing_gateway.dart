/// Porta de acesso ao pareamento manual do apadrinhamento (§ 9.2).
library;

import '../models/mentorship_pairing.dart';
import '../models/pairing_status.dart';

/// Contrato que a aplicação exige do armazenamento remoto de vínculos.
///
/// As implementações lançam `PairingFailure` para as recusas e
/// indisponibilidades que a interface sabe tratar.
abstract interface class PairingGateway {
  /// A gestão confirma o par formado por [mentorId] e [menteeId].
  ///
  /// Os identificadores são das inscrições no programa, não das contas.
  Future<MentorshipPairing> assign(
    String programId, {
    required String mentorId,
    required String menteeId,
  });

  /// Lista os vínculos do programa (gestor), com filtro opcional de situação.
  Future<List<PairingSummary>> list(String programId, {PairingStatus? status});
}
