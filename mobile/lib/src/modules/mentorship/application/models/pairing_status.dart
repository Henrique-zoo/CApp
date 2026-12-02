/// Situação de um vínculo entre padrinho e afilhado (§ 9.2).
library;

/// Vigente ou encerrado.
enum PairingStatus {
  /// Vínculo em vigor; conta para o limite de padrinhos por calouro.
  active('active'),

  /// Vínculo encerrado; fica como histórico.
  ended('ended');

  const PairingStatus(this.wireName);

  /// Rótulo estável usado no contrato HTTP.
  final String wireName;

  /// Converte o rótulo do contrato; `null` quando o rótulo é desconhecido.
  static PairingStatus? fromWireName(String name) {
    for (final status in values) {
      if (status.wireName == name) return status;
    }
    return null;
  }
}
