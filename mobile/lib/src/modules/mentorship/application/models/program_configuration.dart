/// Configuração editável do programa de apadrinhamento (§ 9.4 e § 9.6).
library;

import 'matching_strategy.dart';

/// Valores que o gestor define para um programa.
///
/// É o mesmo conjunto para criar e para reconfigurar: a reconfiguração substitui
/// tudo, então [endsAt] nulo remove o término da vigência. Mudanças não
/// retroagem sobre participantes e vínculos existentes; valem para novas
/// inscrições e novos vínculos.
final class ProgramConfiguration {
  /// Reúne os valores sem validá-los; use [isValid] ou o serviço.
  const ProgramConfiguration({
    required this.name,
    required this.matchingStrategy,
    required this.mentorsPerMentee,
    required this.allowOtherCourses,
    required this.startsAt,
    this.endsAt,
  });

  /// Nome apresentado do programa.
  final String name;

  /// Estratégia ativa.
  final MatchingStrategy matchingStrategy;

  /// Máximo de padrinhos vigentes por calouro; deve ser pelo menos 1.
  final int mentorsPerMentee;

  /// Se aceita veteranos de outros cursos (§ 9.6, Código 51).
  final bool allowOtherCourses;

  /// Início da vigência.
  final DateTime startsAt;

  /// Término da vigência, ou `null` quando não há.
  final DateTime? endsAt;

  /// Maior valor aceito pelo servidor para [mentorsPerMentee] (inteiro de 32 bits).
  static const maxMentorsPerMentee = 2147483647;

  /// Espelha a validação do servidor para recusar o óbvio antes da rede.
  ///
  /// Nome não vazio após `trim`, [mentorsPerMentee] entre 1 e
  /// [maxMentorsPerMentee] e [endsAt] estritamente posterior a [startsAt]. O
  /// servidor continua sendo a autoridade; a estratégia habilitada só ele sabe.
  bool get isValid =>
      name.trim().isNotEmpty &&
      mentorsPerMentee >= 1 &&
      mentorsPerMentee <= maxMentorsPerMentee &&
      (endsAt == null || endsAt!.isAfter(startsAt));

  /// Cópia com alterações. [endsAt] nulo explícito remove o término; use
  /// [withoutEnd] para isso.
  ProgramConfiguration copyWith({
    String? name,
    MatchingStrategy? matchingStrategy,
    int? mentorsPerMentee,
    bool? allowOtherCourses,
    DateTime? startsAt,
    DateTime? endsAt,
  }) => ProgramConfiguration(
    name: name ?? this.name,
    matchingStrategy: matchingStrategy ?? this.matchingStrategy,
    mentorsPerMentee: mentorsPerMentee ?? this.mentorsPerMentee,
    allowOtherCourses: allowOtherCourses ?? this.allowOtherCourses,
    startsAt: startsAt ?? this.startsAt,
    endsAt: endsAt ?? this.endsAt,
  );

  /// Cópia sem término de vigência.
  ProgramConfiguration withoutEnd() => ProgramConfiguration(
    name: name,
    matchingStrategy: matchingStrategy,
    mentorsPerMentee: mentorsPerMentee,
    allowOtherCourses: allowOtherCourses,
    startsAt: startsAt,
  );

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ProgramConfiguration &&
          other.name == name &&
          other.matchingStrategy == matchingStrategy &&
          other.mentorsPerMentee == mentorsPerMentee &&
          other.allowOtherCourses == allowOtherCourses &&
          other.startsAt == startsAt &&
          other.endsAt == endsAt;

  @override
  int get hashCode => Object.hash(
    name,
    matchingStrategy,
    mentorsPerMentee,
    allowOtherCourses,
    startsAt,
    endsAt,
  );
}
