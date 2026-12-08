/// Informações da gestão usadas na página de um Centro Acadêmico.
///
/// A página apresenta o período e os integrantes que ainda compõem o
/// mandato vigente do CA selecionado.
library;

/// Nome e cargo de um integrante em exercício na gestão.
typedef CurrentMandateMember = ({String name, String role});

/// Período e composição do mandato vigente, com título quando cadastrado.
typedef CurrentMandate = ({
  String? title,
  DateTime startDate,
  DateTime endDate,
  List<CurrentMandateMember> members,
});

/// Período e composição histórica de uma gestão anterior.
typedef MandateHistoryEntry = ({
  String? title,
  DateTime startDate,
  DateTime endDate,
  List<({String name, String role, DateTime? leftAt})> members,
});
