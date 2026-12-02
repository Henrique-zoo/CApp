/// Textos públicos do pareamento manual de padrinhos e afilhados (§ 9.2).
///
/// A interface escolhe a mensagem pelo motivo tipado da falha e, nas recusas de
/// regra, pela regra invocada; o texto técnico do servidor não faz parte do
/// contrato e nunca é exibido.
library;

import '../application/models/pairing_status.dart';
import '../application/pairing_failure.dart';

/// Rótulo apresentado para [status].
String pairingStatusLabel(PairingStatus status) => switch (status) {
  PairingStatus.active => 'Vigente',
  PairingStatus.ended => 'Encerrado',
};

/// Mensagem da regra [refusal] que impediu o par.
String pairingRefusalMessage(PairingRefusal refusal) => switch (refusal) {
  PairingRefusal.sameParticipant =>
    'O padrinho e o afilhado precisam ser pessoas diferentes.',
  PairingRefusal.roleMismatch =>
    'O padrinho deve ser um veterano e o afilhado, um calouro.',
  PairingRefusal.inactiveParticipant =>
    'Um dos participantes saiu do programa e não pode ser pareado.',
  PairingRefusal.programNotAcceptingPairings =>
    'O programa não está aberto para formar pares no momento.',
  PairingRefusal.alreadyPaired =>
    'Este padrinho e este afilhado já têm um vínculo vigente.',
  PairingRefusal.mentorCapacityReached =>
    'O afilhado já tem o número máximo de padrinhos do programa.',
};

/// Mensagem para [failure], sem expor detalhes técnicos.
String pairingFailureMessage(PairingFailure failure) {
  switch (failure.reason) {
    case PairingFailureReason.pairingConflict:
    case PairingFailureReason.invalidPairing:
      if (failure.refusal case final refusal?) {
        return pairingRefusalMessage(refusal);
      }
      return failure.reason == PairingFailureReason.invalidPairing
          ? 'A seleção não forma um par válido. Escolha um veterano e um '
                'calouro diferentes.'
          : 'O estado atual do programa ou dos participantes impede este '
                'pareamento.';
    case PairingFailureReason.incompleteSelection:
      return 'Escolha um padrinho e um afilhado antes de confirmar o par.';
    case PairingFailureReason.forbidden:
      return 'Você não tem a permissão "Gerenciar o apadrinhamento" neste CA.';
    case PairingFailureReason.notFound:
      return 'O programa de apadrinhamento não foi encontrado.';
    case PairingFailureReason.participantNotFound:
      return 'Um dos participantes escolhidos não está inscrito neste '
          'programa.';
    case PairingFailureReason.invalidRequest:
      return 'O pedido foi recusado. Confira os dados e tente novamente.';
    case PairingFailureReason.unauthorized:
      return 'Sua sessão expirou. Entre novamente para continuar.';
    case PairingFailureReason.unavailable:
      return 'Não foi possível falar com o servidor. Tente novamente.';
    case PairingFailureReason.unexpectedResponse:
      return 'O servidor respondeu de forma inesperada. Tente novamente mais '
          'tarde.';
  }
}
