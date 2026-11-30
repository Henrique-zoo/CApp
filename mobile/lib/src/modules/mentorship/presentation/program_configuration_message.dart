/// Textos públicos da configuração do programa de apadrinhamento.
///
/// A interface escolhe a mensagem pelo motivo tipado da falha; o texto técnico
/// do servidor não faz parte do contrato e nunca é exibido.
library;

import '../application/models/matching_strategy.dart';
import '../application/models/program_status.dart';
import '../application/models/reconfiguration_effect.dart';
import '../application/program_configuration_failure.dart';

/// Rótulo apresentado para [strategy].
String matchingStrategyLabel(MatchingStrategy strategy) => switch (strategy) {
  MatchingStrategy.manual => 'Manual',
  MatchingStrategy.criteria => 'Por critérios',
  MatchingStrategy.secrets => 'Por segredos',
  MatchingStrategy.neural => 'Por rede neural',
};

/// Rótulo apresentado para [status].
String programStatusLabel(ProgramStatus status) => switch (status) {
  ProgramStatus.draft => 'Rascunho',
  ProgramStatus.open => 'Aberto',
  ProgramStatus.closed => 'Encerrado',
};

/// Mensagem para [failure], sem expor detalhes técnicos.
String programConfigurationFailureMessage(
  ProgramConfigurationFailure failure,
) => switch (failure.reason) {
  ProgramConfigurationFailureReason.invalidConfiguration =>
    'A configuração é inválida. Confira os valores e tente novamente.',
  ProgramConfigurationFailureReason.forbidden =>
    'Você não tem a permissão "Gerenciar o apadrinhamento" neste CA.',
  ProgramConfigurationFailureReason.notFound =>
    'O programa de apadrinhamento não foi encontrado.',
  ProgramConfigurationFailureReason.invalidState =>
    'Essa ação não é possível no estado atual do programa.',
  ProgramConfigurationFailureReason.strategyUnavailable =>
    failure.strategy == null
        ? 'Essa estratégia ainda não está disponível.'
        : 'A estratégia "${matchingStrategyLabel(failure.strategy!)}" '
              'ainda não está disponível.',
  ProgramConfigurationFailureReason.unauthorized =>
    'Sua sessão expirou. Entre novamente para continuar.',
  ProgramConfigurationFailureReason.unavailable =>
    'Não foi possível falar com o servidor. Tente novamente.',
  ProgramConfigurationFailureReason.unexpectedResponse =>
    'O servidor respondeu de forma inesperada. Tente novamente mais tarde.',
};

/// Avisos sobre o que a reconfiguração deixou intacto e vale revisar.
///
/// Mudanças não retroagem: valem para novas inscrições e novos vínculos.
List<String> reconfigurationNotes(ReconfigurationEffect effect) => [
  if (effect.strategyChanged)
    'Estratégia anterior: ${matchingStrategyLabel(effect.previousStrategy)}.',
  if (effect.mentorsPerMenteeReduced)
    'O limite de padrinhos por calouro era ${effect.previousMentorsPerMentee}. '
        'Vínculos vigentes continuam valendo.',
  if (effect.otherCoursesDisabled)
    'Veteranos de outros cursos já inscritos continuam no programa. '
        'A restrição vale para novas inscrições.',
];
