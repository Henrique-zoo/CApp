/// Vínculo entre padrinho e afilhado como a aplicação o vê (§ 9.2).
library;

import 'pairing_status.dart';

/// Par confirmado pela gestão, com situação e vigência.
final class MentorshipPairing {
  /// Reúne os dados já validados pelo gateway.
  const MentorshipPairing({
    required this.id,
    required this.programId,
    required this.mentorId,
    required this.menteeId,
    required this.suggestionId,
    required this.confirmedById,
    required this.status,
    required this.startsAt,
    required this.endsAt,
  });

  /// Identificador do vínculo.
  final String id;

  /// Programa do vínculo.
  final String programId;

  /// Inscrição do padrinho (veterano), não a conta.
  final String mentorId;

  /// Inscrição do afilhado (calouro), não a conta.
  final String menteeId;

  /// Sugestão que originou o vínculo; `null` no pareamento manual.
  final String? suggestionId;

  /// Conta que confirmou o vínculo.
  final String confirmedById;

  /// Situação do vínculo.
  final PairingStatus status;

  /// Início do vínculo.
  final DateTime startsAt;

  /// Encerramento; `null` enquanto o vínculo está vigente.
  final DateTime? endsAt;

  /// Se o vínculo ainda está vigente.
  bool get isActive => status == PairingStatus.active;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is MentorshipPairing &&
          other.id == id &&
          other.programId == programId &&
          other.mentorId == mentorId &&
          other.menteeId == menteeId &&
          other.suggestionId == suggestionId &&
          other.confirmedById == confirmedById &&
          other.status == status &&
          other.startsAt == startsAt &&
          other.endsAt == endsAt;

  @override
  int get hashCode => Object.hash(
    id,
    programId,
    mentorId,
    menteeId,
    suggestionId,
    confirmedById,
    status,
    startsAt,
    endsAt,
  );
}

/// Linha da listagem do gestor: o vínculo e o nome e o curso de cada lado.
final class PairingSummary {
  /// Reúne o vínculo e os dados de identificação dos dois lados.
  const PairingSummary({
    required this.pairing,
    required this.mentorDisplayName,
    required this.mentorCourseName,
    required this.menteeDisplayName,
    required this.menteeCourseName,
  });

  /// O vínculo.
  final MentorshipPairing pairing;

  /// Apelido ou nome do padrinho.
  final String mentorDisplayName;

  /// Curso verificado do padrinho.
  final String mentorCourseName;

  /// Apelido ou nome do afilhado.
  final String menteeDisplayName;

  /// Curso verificado do afilhado.
  final String menteeCourseName;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PairingSummary &&
          other.pairing == pairing &&
          other.mentorDisplayName == mentorDisplayName &&
          other.mentorCourseName == mentorCourseName &&
          other.menteeDisplayName == menteeDisplayName &&
          other.menteeCourseName == menteeCourseName;

  @override
  int get hashCode => Object.hash(
    pairing,
    mentorDisplayName,
    mentorCourseName,
    menteeDisplayName,
    menteeCourseName,
  );
}
