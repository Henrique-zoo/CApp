/// Estratégia de formação de pares do programa (§ 9.4).
///
/// Os quatro valores existem no contrato mesmo que só [manual] esteja habilitada
/// no MVP. Quais estratégias o servidor aceita ativar hoje vem em
/// `MentorshipProgram.enabledStrategies`; a interface não duplica essa regra.
library;

/// Como padrinhos e afilhados são pareados.
enum MatchingStrategy {
  /// O gestor forma os pares manualmente.
  manual('manual'),

  /// Pareamento por critérios (pós-MVP).
  criteria('criteria'),

  /// Pareamento por segredos (pós-MVP).
  secrets('secrets'),

  /// Pareamento por rede neural (pós-MVP).
  neural('neural');

  const MatchingStrategy(this.wireName);

  /// Rótulo estável usado no contrato HTTP.
  final String wireName;

  /// Converte o rótulo do contrato; `null` quando o rótulo é desconhecido.
  static MatchingStrategy? fromWireName(String name) {
    for (final strategy in values) {
      if (strategy.wireName == name) return strategy;
    }
    return null;
  }
}
