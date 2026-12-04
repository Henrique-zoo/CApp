/// Papel de um participante no programa de apadrinhamento (§ 9.1).
library;

/// Calouro (afilhado) ou veterano (padrinho).
///
/// O próprio usuário declara o papel na inscrição e o servidor só valida a
/// elegibilidade. Depois da inscrição o papel não pode ser corrigido.
enum ParticipantRole {
  /// Estudante que recebe o apadrinhamento (afilhado).
  calouro('calouro'),

  /// Estudante que apadrinha (padrinho).
  veterano('veterano');

  const ParticipantRole(this.wireName);

  /// Rótulo estável usado no contrato HTTP.
  final String wireName;

  /// Converte o rótulo do contrato; `null` quando o rótulo é desconhecido.
  static ParticipantRole? fromWireName(String name) {
    for (final role in values) {
      if (role.wireName == name) return role;
    }
    return null;
  }
}
