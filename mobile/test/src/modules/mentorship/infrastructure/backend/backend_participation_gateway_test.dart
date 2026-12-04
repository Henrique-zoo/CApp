import 'package:capp/src/infrastructure/backend/mentorship/mentorship.dart';
import 'package:capp/src/modules/mentorship/infrastructure/backend/backend_participation_gateway.dart';
import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../../support/http_fakes.dart';
import '../../../../infrastructure/backend/mentorship/mentorship_api_test.dart'
    show
        caId,
        openProgramBody,
        participantBody,
        participantId,
        participantSummaryBody,
        programId;

Map<String, Object?> errorBody(String code, [Object? details]) => {
  'error': {'code': code, 'message': 'público', 'details': details},
};

void main() {
  ({BackendParticipationGateway gateway, FakeHttpAdapter http}) setUp(
    Object? body, {
    int status = 200,
  }) {
    final http = FakeHttpAdapter((_) => jsonTestResponse(body, status: status));
    return (
      gateway: BackendParticipationGateway(MentorshipApi(createTestDio(http))),
      http: http,
    );
  }

  Matcher failsWith(ParticipationFailureReason reason) => throwsA(
    isA<ParticipationFailure>().having((f) => f.reason, 'motivo', reason),
  );

  group('converte as respostas em modelos de aplicação', () {
    test('programas abertos', () async {
      final (:gateway, :http) = setUp({
        'programs': [openProgramBody()],
      });

      final programs = await gateway.listOpenPrograms(caId);

      expect(programs, hasLength(1));
      final program = programs.single;
      expect(program.id, programId);
      expect(program.caId, caId);
      expect(program.name, 'Apadrinhamento 2026.1');
      expect(program.mentorsPerMentee, 2);
      expect(program.allowOtherCourses, isTrue);
      expect(program.startsAt, DateTime.utc(2026, 3, 1, 12));
      expect(program.endsAt, isNull);
    });

    test('sem programas abertos devolve lista vazia', () async {
      final (:gateway, :http) = setUp({'programs': <Object?>[]});

      expect(await gateway.listOpenPrograms(caId), isEmpty);
    });

    test('inscrição ativa', () async {
      final (:gateway, :http) = setUp(
        participantBody(role: 'veterano'),
        status: 201,
      );

      final participant = await gateway.enroll(
        programId,
        ParticipantRole.veterano,
      );

      expect(participant.id, participantId);
      expect(participant.programId, programId);
      expect(participant.role, ParticipantRole.veterano);
      expect(participant.status, ParticipantStatus.active);
      expect(participant.isActive, isTrue);
      expect(participant.joinedAt, DateTime.utc(2026, 3, 5, 10));
      expect(participant.leftAt, isNull);
    });

    test('inscrição inativa mantém a data de saída', () async {
      final (:gateway, :http) = setUp(
        participantBody(status: 'inactive', leftAt: '2026-04-01T09:00:00Z'),
      );

      final participant = await gateway.leave(programId);

      expect(participant.status, ParticipantStatus.inactive);
      expect(participant.leftAt, DateTime.utc(2026, 4, 1, 9));
    });

    test('listagem do gestor com nome e curso', () async {
      final (:gateway, :http) = setUp({
        'participants': [
          participantSummaryBody(),
          participantSummaryBody(role: 'veterano'),
        ],
      });

      final list = await gateway.listParticipants(programId);

      expect(list.map((s) => s.participant.role), [
        ParticipantRole.calouro,
        ParticipantRole.veterano,
      ]);
      expect(list.first.displayName, 'Ana');
      expect(list.first.courseName, 'Medicina');
    });
  });

  group('envia o pedido esperado', () {
    test('papel por rótulo do contrato ao inscrever', () async {
      final (:gateway, :http) = setUp(participantBody(), status: 201);

      await gateway.enroll(programId, ParticipantRole.calouro);

      final sent = http.requests.single;
      expect(sent.method, 'POST');
      expect(sent.path, '/mentorship/programs/$programId/participants');
      expect(sent.data, {'role': 'calouro'});
    });

    test('filtros de papel e situação por rótulo', () async {
      final (:gateway, :http) = setUp({'participants': <Object?>[]});

      await gateway.listParticipants(
        programId,
        role: ParticipantRole.veterano,
        status: ParticipantStatus.inactive,
      );

      expect(http.requests.single.queryParameters, {
        'role': 'veterano',
        'status': 'inactive',
      });
    });

    test('sem filtros não envia query', () async {
      final (:gateway, :http) = setUp({'participants': <Object?>[]});

      await gateway.listParticipants(programId);

      expect(http.requests.single.queryParameters, isEmpty);
    });

    test('remoção chama a rota do participante', () async {
      final (:gateway, :http) = setUp(participantBody(status: 'inactive'));

      await gateway.removeParticipant(programId, participantId);

      final sent = http.requests.single;
      expect(sent.method, 'DELETE');
      expect(
        sent.path,
        '/mentorship/programs/$programId/participants/$participantId',
      );
    });
  });

  group('traduz o envelope de erro', () {
    final cases = {
      (403, 'mentorship_forbidden', null): ParticipationFailureReason.forbidden,
      (404, 'mentorship_not_found', null): ParticipationFailureReason.notFound,
      (404, 'participant_not_found', null):
          ParticipationFailureReason.notEnrolled,
      (409, 'already_enrolled', null):
          ParticipationFailureReason.alreadyEnrolled,
      (409, 'enrollment_closed', null):
          ParticipationFailureReason.enrollmentClosed,
      (409, 'invalid_participant_state', null):
          ParticipationFailureReason.invalidState,
      (400, 'invalid_enrollment', null):
          ParticipationFailureReason.invalidRequest,
      (400, 'invalid_participant_filter', null):
          ParticipationFailureReason.invalidRequest,
      (413, 'payload_too_large', null):
          ParticipationFailureReason.invalidRequest,
      (415, 'unsupported_media_type', null):
          ParticipationFailureReason.invalidRequest,
    };
    for (final MapEntry(key: (status, code, _), value: reason)
        in cases.entries) {
      test('$status $code', () async {
        final (:gateway, :http) = setUp(errorBody(code), status: status);

        await expectLater(
          gateway.enroll(programId, ParticipantRole.calouro),
          failsWith(reason),
        );
      });
    }

    test('não elegível por falta de verificação vira notEligible', () async {
      final (:gateway, :http) = setUp(
        errorBody('mentorship_not_eligible', {
          'reason': 'not_verified_student',
        }),
        status: 403,
      );

      await expectLater(
        gateway.enroll(programId, ParticipantRole.calouro),
        failsWith(ParticipationFailureReason.notEligible),
      );
    });

    test('não elegível por curso vira courseNotAllowed', () async {
      final (:gateway, :http) = setUp(
        errorBody('mentorship_not_eligible', {'reason': 'course_not_allowed'}),
        status: 403,
      );

      await expectLater(
        gateway.enroll(programId, ParticipantRole.veterano),
        failsWith(ParticipationFailureReason.courseNotAllowed),
      );
    });

    test('não elegível sem detalhes continua notEligible', () async {
      final (:gateway, :http) = setUp(
        errorBody('mentorship_not_eligible'),
        status: 403,
      );

      await expectLater(
        gateway.listOpenPrograms(caId),
        failsWith(ParticipationFailureReason.notEligible),
      );
    });

    test('a mesma recusa vale em qualquer operação', () async {
      final (:gateway, :http) = setUp(
        errorBody('mentorship_forbidden'),
        status: 403,
      );

      await expectLater(
        gateway.listParticipants(programId),
        failsWith(ParticipationFailureReason.forbidden),
      );
      await expectLater(
        gateway.removeParticipant(programId, participantId),
        failsWith(ParticipationFailureReason.forbidden),
      );
    });
  });

  test('sem código conhecido decide pelo status HTTP', () async {
    for (final (status, reason) in [
      (401, ParticipationFailureReason.unauthorized),
      (503, ParticipationFailureReason.unavailable),
      (429, ParticipationFailureReason.unavailable),
      (408, ParticipationFailureReason.unavailable),
      (418, ParticipationFailureReason.unexpectedResponse),
    ]) {
      final (:gateway, :http) = setUp(errorBody('outro'), status: status);

      await expectLater(gateway.readOwn(programId), failsWith(reason));
    }
  });

  test('corpo de erro sem envelope decide pelo status HTTP', () async {
    final (:gateway, :http) = setUp('texto solto', status: 502);

    await expectLater(
      gateway.readOwn(programId),
      failsWith(ParticipationFailureReason.unavailable),
    );
  });

  test('falha de rede vira indisponível', () async {
    final http = FakeHttpAdapter(
      (options) => throw DioException.connectionError(
        requestOptions: options,
        reason: 'sem rede',
      ),
    );
    final gateway = BackendParticipationGateway(
      MentorshipApi(createTestDio(http)),
    );

    await expectLater(
      gateway.leave(programId),
      failsWith(ParticipationFailureReason.unavailable),
    );
  });

  test('resposta fora do contrato vira unexpectedResponse', () async {
    for (final body in [
      participantBody(role: 'reitor'),
      participantBody(status: 'suspenso'),
      (participantBody()..remove('joinedAt')),
      [1],
    ]) {
      final (:gateway, :http) = setUp(body);

      await expectLater(
        gateway.readOwn(programId),
        failsWith(ParticipationFailureReason.unexpectedResponse),
      );
    }
  });

  test('papel desconhecido na listagem invalida a resposta inteira', () async {
    final (:gateway, :http) = setUp({
      'participants': [
        participantSummaryBody(),
        participantSummaryBody(role: 'reitor'),
      ],
    });

    await expectLater(
      gateway.listParticipants(programId),
      failsWith(ParticipationFailureReason.unexpectedResponse),
    );
  });

  test('identificador local malformado não chega à rede', () async {
    final (:gateway, :http) = setUp(participantBody());

    await expectLater(
      gateway.readOwn('não-é-uuid'),
      failsWith(ParticipationFailureReason.unexpectedResponse),
    );
    await expectLater(
      gateway.removeParticipant(programId, 'também-não'),
      failsWith(ParticipationFailureReason.unexpectedResponse),
    );
    await expectLater(
      gateway.listOpenPrograms('nada'),
      failsWith(ParticipationFailureReason.unexpectedResponse),
    );
    expect(http.requests, isEmpty);
  });
}
