/// Falhas do pareamento manual de padrinhos e afilhados (§ 9.2).
library;

/// Motivo pelo qual uma operação de pareamento não foi concluída.
///
/// Mapeia o envelope `ApiError` do servidor e as recusas locais. A mensagem
/// técnica nunca é parte do contrato: a interface escolhe o texto pelo motivo
/// e, nas recusas de regra, pelo [PairingRefusal].
enum PairingFailureReason {
  /// Faltou escolher o padrinho, o afilhado ou os dois (400
  /// `pairing_selection_incomplete`, ou recusa local antes da rede).
  incompleteSelection,

  /// A conta não pode gerir o pareamento do programa (403).
  forbidden,

  /// Programa inexistente (404 `mentorship_not_found`).
  notFound,

  /// Padrinho ou afilhado não está inscrito no programa (404
  /// `participant_not_found`).
  participantNotFound,

  /// Estado impede o par: programa fora de operação, par repetido, capacidade
  /// esgotada ou participante inativo (409 `pairing_conflict`).
  pairingConflict,

  /// A seleção é inválida em si: mesmo participante ou papéis trocados (422
  /// `invalid_pairing`).
  invalidPairing,

  /// Pedido recusado pelo servidor como malformado (400).
  invalidRequest,

  /// Sem sessão válida (401).
  unauthorized,

  /// Rede ou servidor indisponível; vale tentar de novo.
  unavailable,

  /// Resposta fora do contrato.
  unexpectedResponse,
}

/// Regra específica que o servidor invocou ao recusar um par.
///
/// Acompanha `pairingConflict` e `invalidPairing` (campo `details.reason`).
enum PairingRefusal {
  /// Padrinho e afilhado são o mesmo participante (422).
  sameParticipant('same_participant'),

  /// O padrinho deve ser veterano e o afilhado, calouro (422).
  roleMismatch('role_mismatch'),

  /// Um dos participantes já saiu do programa (409).
  inactiveParticipant('inactive_participant'),

  /// O programa não está aberto para formar pares (409).
  programNotAcceptingPairings('program_not_accepting_pairings'),

  /// O padrinho e o afilhado já têm vínculo vigente (409).
  alreadyPaired('already_paired'),

  /// O afilhado já tem o máximo de padrinhos do programa (409).
  mentorCapacityReached('mentor_capacity_reached');

  const PairingRefusal(this.wireName);

  /// Rótulo estável usado no contrato HTTP.
  final String wireName;

  /// Converte o rótulo do contrato; `null` quando o rótulo é desconhecido.
  static PairingRefusal? fromWireName(String name) {
    for (final refusal in values) {
      if (refusal.wireName == name) return refusal;
    }
    return null;
  }
}

/// Exceção tipada das operações de `PairingService`.
final class PairingFailure implements Exception {
  /// Cria a falha, com a regra recusada quando o servidor a informou.
  const PairingFailure(this.reason, {this.refusal});

  /// Classificação para a interface.
  final PairingFailureReason reason;

  /// Regra específica da recusa; `null` quando o servidor não a informou ou o
  /// motivo não é uma recusa de regra.
  final PairingRefusal? refusal;

  @override
  String toString() => 'PairingFailure($reason, $refusal)';
}
