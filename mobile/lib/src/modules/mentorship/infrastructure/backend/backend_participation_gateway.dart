/// Adaptador HTTP da porta de inscrição e participantes do apadrinhamento.
///
/// Converte os DTOs de rede em modelos de aplicação e traduz o envelope
/// `ApiError` e as falhas de transporte em [ParticipationFailure]. Não repete
/// requisições nem guarda estado.
library;

import 'package:dio/dio.dart';
import 'package:json_annotation/json_annotation.dart'
    show CheckedFromJsonException;
import 'package:uuid/uuid.dart';

import '../../../../infrastructure/backend/mentorship/mentorship.dart';
import '../../application/models/mentorship_participant.dart';
import '../../application/models/open_program.dart';
import '../../application/models/participant_role.dart';
import '../../application/models/participant_status.dart';
import '../../application/participation_failure.dart';
import '../../application/ports/participation_gateway.dart';

/// Implementação de [ParticipationGateway] sobre [MentorshipApi].
final class BackendParticipationGateway implements ParticipationGateway {
  /// Cria o adaptador sobre o cliente HTTP já configurado.
  BackendParticipationGateway(this._api);

  final MentorshipApi _api;

  @override
  Future<List<OpenProgram>> listOpenPrograms(String caId) => _request(() async {
    final response = await _api.listOpenPrograms(_uuid(caId));
    return [for (final program in response.programs) _toOpenProgram(program)];
  });

  @override
  Future<List<OpenProgram>> programHistory(String caId) => _request(() async {
    final response = await _api.programHistory(_uuid(caId));
    return response.programs.map(_toOpenProgram).toList();
  });

  @override
  Future<MentorshipParticipant> enroll(
    String programId,
    ParticipantRole role,
  ) => _request(() async {
    final response = await _api.enroll(
      _uuid(programId),
      EnrollmentRequest(role: role.wireName),
    );
    return _toParticipant(response);
  });

  @override
  Future<MentorshipParticipant> readOwn(String programId) => _request(() async {
    final response = await _api.readOwnParticipation(_uuid(programId));
    return _toParticipant(response);
  });

  @override
  Future<MentorshipParticipant> leave(String programId) => _request(() async {
    final response = await _api.leaveProgram(_uuid(programId));
    return _toParticipant(response);
  });

  @override
  Future<List<ParticipantSummary>> listParticipants(
    String programId, {
    ParticipantRole? role,
    ParticipantStatus? status,
  }) => _request(() async {
    final response = await _api.listParticipants(
      _uuid(programId),
      role: role?.wireName,
      status: status?.wireName,
    );
    return [for (final summary in response.participants) _toSummary(summary)];
  });

  @override
  Future<MentorshipParticipant> removeParticipant(
    String programId,
    String participantId,
  ) => _request(() async {
    final response = await _api.removeParticipant(
      _uuid(programId),
      _uuid(participantId),
    );
    return _toParticipant(response);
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
    } on ParticipationFailure {
      rethrow;
    } on DioException catch (error) {
      if (error.error is FormatException) {
        throw const ParticipationFailure(
          ParticipationFailureReason.unexpectedResponse,
        );
      }
      throw _classify(error);
    } on FormatException {
      throw const ParticipationFailure(
        ParticipationFailureReason.unexpectedResponse,
      );
    } on CheckedFromJsonException {
      throw const ParticipationFailure(
        ParticipationFailureReason.unexpectedResponse,
      );
    }
  }

  ParticipationFailure _classify(DioException error) {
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

    switch (code) {
      case 'mentorship_not_eligible':
        final reason = switch (details) {
          {'reason': 'course_not_allowed'} =>
            ParticipationFailureReason.courseNotAllowed,
          _ => ParticipationFailureReason.notEligible,
        };
        return ParticipationFailure(reason);
      case 'already_enrolled':
        return const ParticipationFailure(
          ParticipationFailureReason.alreadyEnrolled,
        );
      case 'enrollment_closed':
        return const ParticipationFailure(
          ParticipationFailureReason.enrollmentClosed,
        );
      case 'invalid_participant_state':
        return const ParticipationFailure(
          ParticipationFailureReason.invalidState,
        );
      case 'mentorship_forbidden':
        return const ParticipationFailure(ParticipationFailureReason.forbidden);
      case 'mentorship_not_found':
        return const ParticipationFailure(ParticipationFailureReason.notFound);
      case 'participant_not_found':
        return const ParticipationFailure(
          ParticipationFailureReason.notEnrolled,
        );
      case 'invalid_enrollment':
      case 'invalid_participant_filter':
      case 'payload_too_large':
      case 'unsupported_media_type':
        return const ParticipationFailure(
          ParticipationFailureReason.invalidRequest,
        );
    }

    return ParticipationFailure(switch (status) {
      401 => ParticipationFailureReason.unauthorized,
      null || 408 || 429 || >= 500 => ParticipationFailureReason.unavailable,
      _ => ParticipationFailureReason.unexpectedResponse,
    });
  }

  OpenProgram _toOpenProgram(OpenProgramResponse response) => OpenProgram(
    id: response.id.uuid,
    caId: response.caId.uuid,
    name: response.name,
    mentorsPerMentee: response.mentorsPerMentee,
    allowOtherCourses: response.allowOtherCourses,
    startsAt: response.startsAt,
    endsAt: response.endsAt,
  );

  MentorshipParticipant _toParticipant(ParticipantResponse response) =>
      _participant(
        id: response.id,
        programId: response.programId,
        userId: response.userId,
        role: response.role,
        status: response.status,
        includeOtherCoursesInQuiz: response.includeOtherCoursesInQuiz,
        joinedAt: response.joinedAt,
        leftAt: response.leftAt,
      );

  ParticipantSummary _toSummary(ParticipantSummaryResponse response) =>
      ParticipantSummary(
        participant: _participant(
          id: response.id,
          programId: response.programId,
          userId: response.userId,
          role: response.role,
          status: response.status,
          includeOtherCoursesInQuiz: response.includeOtherCoursesInQuiz,
          joinedAt: response.joinedAt,
          leftAt: response.leftAt,
        ),
        displayName: response.displayName,
        courseName: response.courseName,
      );

  /// Papel ou situação desconhecidos são resposta fora do contrato.
  MentorshipParticipant _participant({
    required UuidValue id,
    required UuidValue programId,
    required UuidValue userId,
    required String role,
    required String status,
    required bool includeOtherCoursesInQuiz,
    required DateTime joinedAt,
    required DateTime? leftAt,
  }) {
    final parsedRole = ParticipantRole.fromWireName(role);
    final parsedStatus = ParticipantStatus.fromWireName(status);
    if (parsedRole == null || parsedStatus == null) {
      throw const FormatException('Papel ou situação desconhecidos');
    }
    return MentorshipParticipant(
      id: id.uuid,
      programId: programId.uuid,
      userId: userId.uuid,
      role: parsedRole,
      status: parsedStatus,
      includeOtherCoursesInQuiz: includeOtherCoursesInQuiz,
      joinedAt: joinedAt,
      leftAt: leftAt,
    );
  }
}
