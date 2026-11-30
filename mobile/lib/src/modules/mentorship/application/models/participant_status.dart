/// Situação da inscrição de um participante (§ 9.1).
library;

/// Ativa ou inativa.
enum ParticipantStatus {
  /// Inscrição vigente.
  active('active'),

  /// Participante que saiu ou foi removido; a inscrição fica como histórico.
  inactive('inactive');

  const ParticipantStatus(this.wireName);

  /// Rótulo estável usado no contrato HTTP.
  final String wireName;

  /// Converte o rótulo do contrato; `null` quando o rótulo é desconhecido.
  static ParticipantStatus? fromWireName(String name) {
    for (final status in values) {
      if (status.wireName == name) return status;
    }
    return null;
  }
}
