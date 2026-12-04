/// Adaptador HTTP da porta de pareamento manual do apadrinhamento.
///
/// Converte os DTOs de rede em modelos de aplicação e traduz o envelope
/// `ApiError` e as falhas de transporte em [PairingFailure]. Não repete
/// requisições nem guarda estado.
library;

import 'package:dio/dio.dart';
import 'package:json_annotation/json_annotation.dart'
    show CheckedFromJsonException;
import 'package:uuid/uuid.dart';

import '../../../../infrastructure/backend/mentorship/mentorship.dart';
import '../../application/models/mentorship_pairing.dart';
import '../../application/models/pairing_status.dart';
import '../../application/pairing_failure.dart';
import '../../application/ports/pairing_gateway.dart';

/// Implementação de [PairingGateway] sobre [MentorshipApi].
final class BackendPairingGateway implements PairingGateway {
  /// Cria o adaptador sobre o cliente HTTP já configurado.
  BackendPairingGateway(this._api);

  final MentorshipApi _api;

  @override
  Future<MentorshipPairing> assign(
    String programId, {
    required String mentorId,
    required String menteeId,
  }) => _request(() async {
    final response = await _api.assignPairing(
      _uuid(programId),
      AssignPairingRequest(
        mentorId: _uuid(mentorId),
        menteeId: _uuid(menteeId),
      ),
    );
    return _toPairing(
      id: response.id,
      programId: response.programId,
      mentorId: response.mentorId,
      menteeId: response.menteeId,
      suggestionId: response.suggestionId,
      confirmedById: response.confirmedById,
      status: response.status,
      startsAt: response.startsAt,
      endsAt: response.endsAt,
    );
  });

  @override
  Future<List<PairingSummary>> list(
    String programId, {
    PairingStatus? status,
  }) => _request(() async {
    final response = await _api.listPairings(
      _uuid(programId),
      status: status?.wireName,
    );
    return [for (final summary in response.pairings) _toSummary(summary)];
  });

  static UuidValue _uuid(String id) => UuidValue.withValidation(id);

  /// Traduz falhas de transporte, de contrato e do envelope de erro.
  ///
  /// Identificador local malformado (`FormatException` antes da rede) e corpo
  /// de sucesso fora do contrato viram `unexpectedResponse`; a distinção entre
  /// recusas do servidor vem do código público, não só do status HTTP.
  Future<T> _request<T>(Future<T> Function() call) async {
    try {
      return await call();
    } on PairingFailure {
      rethrow;
    } on DioException catch (error) {
      if (error.error is FormatException) {
        throw const PairingFailure(PairingFailureReason.unexpectedResponse);
      }
      throw _classify(error);
    } on FormatException {
      throw const PairingFailure(PairingFailureReason.unexpectedResponse);
    } on CheckedFromJsonException {
      throw const PairingFailure(PairingFailureReason.unexpectedResponse);
    }
  }

  PairingFailure _classify(DioException error) {
    final status = error.response?.statusCode;
    final body = error.response?.data;
    final (code, details) = switch (body) {
      {
        'error': {'code': final String code, 'details': final Object? details},
      } =>
        (code, details),
      {'error': {'code': final String code}} => (code, null),
      _ => (null, null),
    };

    final refusal = switch (details) {
      {'reason': final String reason} => PairingRefusal.fromWireName(reason),
      _ => null,
    };

    switch (code) {
      case 'pairing_selection_incomplete':
        return const PairingFailure(PairingFailureReason.incompleteSelection);
      case 'pairing_conflict':
        return PairingFailure(
          PairingFailureReason.pairingConflict,
          refusal: refusal,
        );
      case 'invalid_pairing':
        return PairingFailure(
          PairingFailureReason.invalidPairing,
          refusal: refusal,
        );
      case 'mentorship_forbidden':
        return const PairingFailure(PairingFailureReason.forbidden);
      case 'mentorship_not_found':
        return const PairingFailure(PairingFailureReason.notFound);
      case 'participant_not_found':
        return const PairingFailure(PairingFailureReason.participantNotFound);
      case 'invalid_pairing_request':
      case 'invalid_pairing_filter':
      case 'payload_too_large':
      case 'unsupported_media_type':
        return const PairingFailure(PairingFailureReason.invalidRequest);
    }

    return PairingFailure(switch (status) {
      401 => PairingFailureReason.unauthorized,
      null || 408 || 429 || >= 500 => PairingFailureReason.unavailable,
      _ => PairingFailureReason.unexpectedResponse,
    });
  }

  PairingSummary _toSummary(PairingSummaryResponse response) => PairingSummary(
    pairing: _toPairing(
      id: response.id,
      programId: response.programId,
      mentorId: response.mentorId,
      menteeId: response.menteeId,
      suggestionId: response.suggestionId,
      confirmedById: response.confirmedById,
      status: response.status,
      startsAt: response.startsAt,
      endsAt: response.endsAt,
    ),
    mentorDisplayName: response.mentorDisplayName,
    mentorCourseName: response.mentorCourseName,
    menteeDisplayName: response.menteeDisplayName,
    menteeCourseName: response.menteeCourseName,
  );

  /// Situação desconhecida é resposta fora do contrato.
  MentorshipPairing _toPairing({
    required UuidValue id,
    required UuidValue programId,
    required UuidValue mentorId,
    required UuidValue menteeId,
    required String? suggestionId,
    required UuidValue confirmedById,
    required String status,
    required DateTime startsAt,
    required DateTime? endsAt,
  }) {
    final parsedStatus = PairingStatus.fromWireName(status);
    if (parsedStatus == null) {
      throw const FormatException('Situação do vínculo desconhecida');
    }
    return MentorshipPairing(
      id: id.uuid,
      programId: programId.uuid,
      mentorId: mentorId.uuid,
      menteeId: menteeId.uuid,
      suggestionId: suggestionId,
      confirmedById: confirmedById.uuid,
      status: parsedStatus,
      startsAt: startsAt,
      endsAt: endsAt,
    );
  }
}
