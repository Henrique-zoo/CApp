/// Efeito de uma reconfiguração sobre o que já existe no programa (§ 9.4 e § 9.6).
library;

import 'matching_strategy.dart';
import 'mentorship_program.dart';

/// O que a reconfiguração alterou, para o gestor revisar.
///
/// Nada retroage: participantes e vínculos existentes não são alterados.
/// Reduzir os padrinhos por calouro só limita novos vínculos, e desligar o
/// alcance entre cursos (§ 9.6) só vale para novas inscrições.
final class ReconfigurationEffect {
  /// Reúne os indicadores recebidos do servidor.
  const ReconfigurationEffect({
    required this.previousStrategy,
    required this.strategyChanged,
    required this.previousMentorsPerMentee,
    required this.mentorsPerMenteeReduced,
    required this.otherCoursesDisabled,
    required this.requiresExistingReview,
  });

  /// Estratégia anterior.
  final MatchingStrategy previousStrategy;

  /// Se a estratégia mudou.
  final bool strategyChanged;

  /// Limite de padrinhos por calouro antes da mudança.
  final int previousMentorsPerMentee;

  /// Se o limite foi reduzido (vínculos vigentes seguem valendo).
  final bool mentorsPerMenteeReduced;

  /// Se o alcance multicurso foi desligado (participantes existentes ficam).
  final bool otherCoursesDisabled;

  /// Se há algo existente que o gestor deve revisar.
  final bool requiresExistingReview;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ReconfigurationEffect &&
          other.previousStrategy == previousStrategy &&
          other.strategyChanged == strategyChanged &&
          other.previousMentorsPerMentee == previousMentorsPerMentee &&
          other.mentorsPerMenteeReduced == mentorsPerMenteeReduced &&
          other.otherCoursesDisabled == otherCoursesDisabled &&
          other.requiresExistingReview == requiresExistingReview;

  @override
  int get hashCode => Object.hash(
    previousStrategy,
    strategyChanged,
    previousMentorsPerMentee,
    mentorsPerMenteeReduced,
    otherCoursesDisabled,
    requiresExistingReview,
  );
}

/// Resultado de uma reconfiguração: programa gravado e efeito da mudança.
final class ConfiguredProgram {
  /// Reúne os dois resultados.
  const ConfiguredProgram({required this.program, required this.effect});

  /// Programa com a configuração gravada.
  final MentorshipProgram program;

  /// Efeito da mudança sobre o que já existe.
  final ReconfigurationEffect effect;
}
