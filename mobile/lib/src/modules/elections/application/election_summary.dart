/// Informações necessárias para escolher uma eleição do CA ativo.
///
/// O catálogo navega pelo identificador. A eleição aberta recupera e verifica
/// seus próprios dados de votação e evidências públicas.
library;

import 'package:uuid/uuid.dart';

/// Identificação, datas planejadas e estado exibidos no catálogo eleitoral.
typedef ElectionSummary = ({
  UuidValue id,
  DateTime startsAt,
  DateTime endsAt,
  String status,
});

/// Indicação feita pela gestão, ainda sem datas ou chapas definidas.
typedef ElectionPreparation = ({
  UuidValue id,
  String representative,
  bool canConfigure,
});

/// Configuração enviada por quem representa a comissão.
typedef ElectionSetupDraft = ({
  DateTime startsAt,
  DateTime endsAt,
  List<({String name, UuidValue account})> slates,
});
