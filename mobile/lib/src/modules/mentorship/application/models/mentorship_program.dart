/// Programa de apadrinhamento como a aplicação o enxerga.
library;

import 'matching_strategy.dart';
import 'program_configuration.dart';
import 'program_status.dart';

/// Programa com configuração vigente, estado e estratégias habilitadas.
final class MentorshipProgram {
  /// Reúne os dados já validados pelo gateway.
  const MentorshipProgram({
    required this.id,
    required this.caId,
    required this.createdById,
    required this.status,
    required this.configuration,
    required this.enabledStrategies,
  });

  /// Identificador do programa.
  final String id;

  /// Centro acadêmico dono do programa.
  final String caId;

  /// Conta que criou o programa.
  final String createdById;

  /// Estado do ciclo de vida.
  final ProgramStatus status;

  /// Configuração vigente.
  final ProgramConfiguration configuration;

  /// Estratégias que o servidor aceita ativar hoje. A interface desativa as
  /// demais em vez de repetir a regra do servidor.
  final Set<MatchingStrategy> enabledStrategies;

  /// Se a configuração ainda pode ser alterada (não encerrado).
  bool get canReconfigure => status != ProgramStatus.closed;

  /// Se pode ser aberto: só um rascunho.
  bool get canOpen => status == ProgramStatus.draft;

  /// Se pode ser encerrado: só um programa aberto.
  bool get canClose => status == ProgramStatus.open;

  /// Se [strategy] pode ser escolhida agora.
  bool isStrategyEnabled(MatchingStrategy strategy) =>
      enabledStrategies.contains(strategy);

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is MentorshipProgram &&
          other.id == id &&
          other.caId == caId &&
          other.createdById == createdById &&
          other.status == status &&
          other.configuration == configuration &&
          other.enabledStrategies.length == enabledStrategies.length &&
          other.enabledStrategies.containsAll(enabledStrategies);

  @override
  int get hashCode => Object.hash(
    id,
    caId,
    createdById,
    status,
    configuration,
    Object.hashAllUnordered(enabledStrategies),
  );
}
