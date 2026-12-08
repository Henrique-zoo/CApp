/// Porta de acesso à inscrição e aos participantes do apadrinhamento (§ 9.1).
library;

import '../models/mentorship_participant.dart';
import '../models/open_program.dart';
import '../models/participant_role.dart';
import '../models/participant_status.dart';

/// Contrato que a aplicação exige do armazenamento remoto de participantes.
///
/// As implementações lançam `ParticipationFailure` para as recusas e
/// indisponibilidades que a interface sabe tratar.
abstract interface class ParticipationGateway {
  /// Programas do CA [caId] que aceitam inscrição agora.
  Future<List<OpenProgram>> listOpenPrograms(String caId);

  /// Histórico de programas encerrados ou com inscrições terminadas no CA.
  Future<List<OpenProgram>> programHistory(String caId);

  /// Inscreve a conta no programa com o [role] declarado.
  Future<MentorshipParticipant> enroll(String programId, ParticipantRole role);

  /// Inscrição da própria conta, de qualquer situação.
  ///
  /// Lança falha `notEnrolled` se a conta não estiver inscrita.
  Future<MentorshipParticipant> readOwn(String programId);

  /// A conta sai do programa; devolve a inscrição já inativa.
  Future<MentorshipParticipant> leave(String programId);

  /// Lista os participantes (gestor), com filtros opcionais.
  Future<List<ParticipantSummary>> listParticipants(
    String programId, {
    ParticipantRole? role,
    ParticipantStatus? status,
  });

  /// O gestor retira um participante; devolve a inscrição já inativa.
  Future<MentorshipParticipant> removeParticipant(
    String programId,
    String participantId,
  );
}
