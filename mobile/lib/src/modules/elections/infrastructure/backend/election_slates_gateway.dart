/// Adapta a consulta e a inscrição de chapas ao contrato da API eleitoral.
library;

import 'package:dio/dio.dart';
import 'package:uuid/uuid.dart';

import '../../../../infrastructure/backend/elections/ballot_api.dart';
import '../../application/slate_registration.dart';

final class BackendElectionSlatesGateway {
  const BackendElectionSlatesGateway(this._api);

  final BallotApi _api;

  /// Recupera as candidaturas e os cargos disponíveis para a conta atual.
  Future<SlateOptions> options(UuidValue id) => _api.slateOptions(id);

  /// Registra a chapa e traduz a mensagem pública quando a inscrição é recusada.
  Future<void> register(
    UuidValue id,
    SlateDraft draft, {
    UuidValue? slate,
    Map<String, Object>? credential,
  }) async {
    try {
      await _api.registerSlate(id, {
        'name': draft.name,
        if (slate != null) 'slateId': slate.uuid,
        'credential': ?credential,
        'members': [
          for (final member in draft.members)
            {'roleId': member.role.uuid, 'accountId': member.account.uuid},
        ],
      });
    } on DioException catch (error) {
      if (error.response?.data case {
        'error': {'message': final String message},
      }) {
        throw SlateRegistrationFailure(message);
      }
      rethrow;
    }
  }
}
