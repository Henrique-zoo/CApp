/// Inscrição de um usuário no programa de apadrinhamento como a aplicação a vê.
library;

import 'participant_role.dart';
import 'participant_status.dart';

/// Inscrição com papel, situação e datas de entrada e saída.
final class MentorshipParticipant {
  /// Reúne os dados já validados pelo gateway.
  const MentorshipParticipant({
    required this.id,
    required this.programId,
    required this.userId,
    required this.role,
    required this.status,
    required this.includeOtherCoursesInQuiz,
    required this.joinedAt,
    required this.leftAt,
  });

  /// Identificador da inscrição.
  final String id;

  /// Programa em que a conta está inscrita.
  final String programId;

  /// Conta inscrita.
  final String userId;

  /// Papel declarado na inscrição; não muda depois.
  final ParticipantRole role;

  /// Situação da inscrição.
  final ParticipantStatus status;

  /// Preferência do quiz (pós-MVP); fica `false` por enquanto.
  final bool includeOtherCoursesInQuiz;

  /// Instante da inscrição.
  final DateTime joinedAt;

  /// Instante da saída; `null` enquanto a inscrição está ativa.
  final DateTime? leftAt;

  /// Se a inscrição ainda está vigente.
  bool get isActive => status == ParticipantStatus.active;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is MentorshipParticipant &&
          other.id == id &&
          other.programId == programId &&
          other.userId == userId &&
          other.role == role &&
          other.status == status &&
          other.includeOtherCoursesInQuiz == includeOtherCoursesInQuiz &&
          other.joinedAt == joinedAt &&
          other.leftAt == leftAt;

  @override
  int get hashCode => Object.hash(
    id,
    programId,
    userId,
    role,
    status,
    includeOtherCoursesInQuiz,
    joinedAt,
    leftAt,
  );
}

/// Linha da listagem do gestor: a inscrição, o nome de exibição e o curso.
final class ParticipantSummary {
  /// Reúne a inscrição e os dados de identificação.
  const ParticipantSummary({
    required this.participant,
    required this.displayName,
    required this.courseName,
  });

  /// A inscrição.
  final MentorshipParticipant participant;

  /// Apelido ou nome do participante.
  final String displayName;

  /// Curso verificado do participante.
  final String courseName;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ParticipantSummary &&
          other.participant == participant &&
          other.displayName == displayName &&
          other.courseName == courseName;

  @override
  int get hashCode => Object.hash(participant, displayName, courseName);
}
