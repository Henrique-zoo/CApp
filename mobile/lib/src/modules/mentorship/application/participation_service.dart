/// Casos de uso da inscrição e do gerenciamento de participantes (§ 9.1).
///
/// O estudante lista os programas abertos do seu CA, declara o papel e se
/// inscreve, consulta a própria situação e pode sair. O gestor lista e remove
/// participantes. Sair ou remover apenas desativa a inscrição: vínculos
/// vigentes pertencem ao pareamento (§ 9.2) e não são encerrados aqui.
library;

import 'models/mentorship_participant.dart';
import 'models/open_program.dart';
import 'models/participant_role.dart';
import 'models/participant_status.dart';
import 'participation_failure.dart';
import 'ports/participation_gateway.dart';

/// Coordena inscrição, consulta, saída, listagem e remoção.
///
/// Elegibilidade, janela de inscrição e permissão de gestão são decididas pelo
/// servidor; este serviço não tenta reproduzi-las e delega ao
/// [ParticipationGateway]. Não guarda estado: cada chamada reflete o servidor.
final class ParticipationService {
  /// Cria o serviço sobre [gateway].
  ParticipationService(this._gateway);

  final ParticipationGateway _gateway;

  /// Programas do CA [caId] abertos à inscrição.
  ///
  /// Exige verificação estudantil válida; sem ela o servidor recusa com
  /// `ParticipationFailureReason.notEligible`.
  Future<List<OpenProgram>> listOpenPrograms(String caId) =>
      _gateway.listOpenPrograms(caId);

  /// Consulta o histórico divulgado pelo CA selecionado.
  Future<List<OpenProgram>> programHistory(String caId) =>
      _gateway.programHistory(caId);

  /// Inscreve a conta em [programId] com o [role] declarado.
  ///
  /// O papel não pode ser corrigido depois: a interface deve confirmá-lo antes
  /// de chamar este método.
  Future<MentorshipParticipant> enroll(
    String programId,
    ParticipantRole role,
  ) => _gateway.enroll(programId, role);

  /// Inscrição da própria conta em [programId], ou `null` se não inscrita.
  ///
  /// Inclui inscrições inativas, que permanecem como histórico.
  Future<MentorshipParticipant?> readOwn(String programId) async {
    try {
      return await _gateway.readOwn(programId);
    } on ParticipationFailure catch (failure) {
      if (failure.reason == ParticipationFailureReason.notEnrolled) return null;
      rethrow;
    }
  }

  /// A conta sai de [programId]; devolve a inscrição já inativa.
  Future<MentorshipParticipant> leave(String programId) =>
      _gateway.leave(programId);

  /// Lista os participantes de [programId] (somente gestor).
  Future<List<ParticipantSummary>> listParticipants(
    String programId, {
    ParticipantRole? role,
    ParticipantStatus? status,
  }) => _gateway.listParticipants(programId, role: role, status: status);

  /// O gestor retira [participantId] de [programId].
  Future<MentorshipParticipant> removeParticipant(
    String programId,
    String participantId,
  ) => _gateway.removeParticipant(programId, participantId);
}
