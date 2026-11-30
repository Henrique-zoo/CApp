/// Programa aberto à inscrição, como o estudante o vê.
library;

/// Dados de um programa aberto que o estudante precisa para se inscrever.
///
/// Omite dados de gestão (criador, estratégias habilitadas). O alcance
/// multicurso ([allowOtherCourses]) só importa para quem se inscreve como
/// veterano.
final class OpenProgram {
  /// Reúne os dados já validados pelo gateway.
  const OpenProgram({
    required this.id,
    required this.caId,
    required this.name,
    required this.mentorsPerMentee,
    required this.allowOtherCourses,
    required this.startsAt,
    required this.endsAt,
  });

  /// Identificador do programa.
  final String id;

  /// Centro acadêmico dono do programa.
  final String caId;

  /// Nome apresentado do programa.
  final String name;

  /// Máximo de padrinhos vigentes por calouro.
  final int mentorsPerMentee;

  /// Se aceita veteranos de outros cursos (§ 9.6).
  final bool allowOtherCourses;

  /// Início da vigência.
  final DateTime startsAt;

  /// Término da vigência; `null` quando não há.
  final DateTime? endsAt;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is OpenProgram &&
          other.id == id &&
          other.caId == caId &&
          other.name == name &&
          other.mentorsPerMentee == mentorsPerMentee &&
          other.allowOtherCourses == allowOtherCourses &&
          other.startsAt == startsAt &&
          other.endsAt == endsAt;

  @override
  int get hashCode => Object.hash(
    id,
    caId,
    name,
    mentorsPerMentee,
    allowOtherCourses,
    startsAt,
    endsAt,
  );
}
