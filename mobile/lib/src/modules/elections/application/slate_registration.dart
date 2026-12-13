/// Dados da candidatura exibidos e enviados na seção de chapas da eleição.
///
/// Os cargos descrevem a gestão proposta. O servidor verifica seu catálogo
/// e identifica quem representa a chapa pela sessão autenticada.
library;

import 'package:uuid/uuid.dart';

typedef SlateRole = ({
  UuidValue id,
  String name,
  bool required,
  int maxMembers,
});

typedef RegisteredSlate = ({UuidValue id, String name, bool representative});

typedef SlateOptions = ({
  DateTime? registrationEndsAt,
  bool canRegister,
  List<SlateRole> roles,
  List<RegisteredSlate> slates,
});

typedef SlateDraft = ({
  String name,
  List<({UuidValue role, UuidValue account})> members,
});

/// Recusa pública devolvida ao tentar inscrever uma chapa.
final class SlateRegistrationFailure implements Exception {
  const SlateRegistrationFailure(this.message);

  final String message;
}

/// Conta que pode constar na composição proposta, identificada pelo apelido.
typedef SlateCandidate = ({UuidValue id, String nickname});
