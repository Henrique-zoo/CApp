/// Estado do ciclo de vida do programa de apadrinhamento.
library;

/// Rascunho, aberto ou encerrado.
enum ProgramStatus {
  /// Em configuração; ainda não aceita inscrições nem pareamentos.
  draft('draft'),

  /// Aberto para inscrições e pareamentos.
  open('open'),

  /// Encerrado; vínculos vigentes não são encerrados por isso.
  closed('closed');

  const ProgramStatus(this.wireName);

  /// Rótulo estável usado no contrato HTTP.
  final String wireName;

  /// Converte o rótulo do contrato; `null` quando o rótulo é desconhecido.
  static ProgramStatus? fromWireName(String name) {
    for (final status in values) {
      if (status.wireName == name) return status;
    }
    return null;
  }
}
