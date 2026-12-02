/// Falhas da configuração do programa que a apresentação trata de forma distinta.
library;

import 'models/matching_strategy.dart';

/// Motivo pelo qual uma operação de configuração não foi concluída.
///
/// Mapeia o envelope `ApiError` do servidor e as recusas locais. A mensagem
/// técnica nunca é parte do contrato: a interface escolhe o texto pelo motivo.
enum ProgramConfigurationFailureReason {
  /// Valores recusados antes do envio ou pelo servidor (400).
  invalidConfiguration,

  /// A conta não tem a permissão "Gerenciar o apadrinhamento" (403).
  forbidden,

  /// Programa ou centro acadêmico inexistente (404).
  notFound,

  /// A operação não cabe no estado atual do programa (409).
  invalidState,

  /// A estratégia existe, mas ainda não está habilitada (422).
  strategyUnavailable,

  /// Sem sessão válida (401).
  unauthorized,

  /// Rede ou servidor indisponível; vale tentar de novo.
  unavailable,

  /// Resposta fora do contrato.
  unexpectedResponse,
}

/// Exceção tipada das operações de [ProgramConfigurationService].
final class ProgramConfigurationFailure implements Exception {
  /// Cria a falha; [strategy] só acompanha [strategyUnavailable].
  const ProgramConfigurationFailure(this.reason, {this.strategy});

  /// Classificação para a interface.
  final ProgramConfigurationFailureReason reason;

  /// Estratégia recusada, quando o servidor a informa.
  final MatchingStrategy? strategy;

  @override
  String toString() => 'ProgramConfigurationFailure($reason)';
}
