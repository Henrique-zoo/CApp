import 'dart:convert';

import 'package:capp/src/infrastructure/backend/mentorship/mentorship.dart';
import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:uuid/uuid.dart';

import '../../../../support/http_fakes.dart';

const programId = '558260d1-5b98-4ab1-ad5e-cc6f8b9ebf8c';
const caId = '0a4f2f1e-8b6e-4f43-9d5c-2f4c3a7b9d10';
const accountId = '9c1b7d52-1f4e-4a53-8d64-5e3a2b1c0d9f';

Map<String, Object?> programBody({
  String status = 'draft',
  String strategy = 'manual',
  Object? endsAt,
  List<String> enabled = const ['manual'],
}) => {
  'id': programId,
  'caId': caId,
  'createdById': accountId,
  'name': 'Apadrinhamento 2026.1',
  'status': status,
  'matchingStrategy': strategy,
  'mentorsPerMentee': 2,
  'allowOtherCourses': true,
  'startsAt': '2026-03-01T12:00:00Z',
  'endsAt': endsAt,
  'enabledStrategies': enabled,
};

const participantId = '3f2b8c1d-6a47-4e90-b1d2-7c5e9a0f4b68';

Map<String, Object?> participantBody({
  String role = 'calouro',
  String status = 'active',
  Object? leftAt,
}) => {
  'id': participantId,
  'programId': programId,
  'userId': accountId,
  'role': role,
  'status': status,
  'includeOtherCoursesInQuiz': false,
  'joinedAt': '2026-03-05T10:00:00Z',
  'leftAt': leftAt,
};

Map<String, Object?> participantSummaryBody({
  String role = 'calouro',
  String status = 'active',
  Object? leftAt,
}) => {
  ...participantBody(role: role, status: status, leftAt: leftAt),
  'displayName': 'Ana',
  'courseName': 'Medicina',
};

const pairingId = '7d0e5a3b-2c61-4f8a-9b14-6e2d8f1a3c57';
const mentorParticipantId = 'a1b2c3d4-0000-4000-8000-000000000001';
const menteeParticipantId = 'a1b2c3d4-0000-4000-8000-000000000002';

Map<String, Object?> pairingBody({
  String status = 'active',
  Object? suggestionId,
  Object? endsAt,
}) => {
  'id': pairingId,
  'programId': programId,
  'mentorId': mentorParticipantId,
  'menteeId': menteeParticipantId,
  'suggestionId': suggestionId,
  'confirmedById': accountId,
  'status': status,
  'startsAt': '2026-04-02T12:00:00Z',
  'endsAt': endsAt,
};

Map<String, Object?> pairingSummaryBody({
  String status = 'active',
  Object? endsAt,
}) => {
  ...pairingBody(status: status, endsAt: endsAt),
  'mentorDisplayName': 'Bruno',
  'mentorCourseName': 'Engenharia',
  'menteeDisplayName': 'Ana',
  'menteeCourseName': 'Direito',
};

Map<String, Object?> openProgramBody() => {
  'id': programId,
  'caId': caId,
  'name': 'Apadrinhamento 2026.1',
  'mentorsPerMentee': 2,
  'allowOtherCourses': true,
  'startsAt': '2026-03-01T12:00:00Z',
  'endsAt': null,
};

ProgramConfigurationRequest request({DateTime? endsAt}) =>
    ProgramConfigurationRequest(
      name: 'Apadrinhamento 2026.1',
      matchingStrategy: 'manual',
      mentorsPerMentee: 2,
      allowOtherCourses: true,
      startsAt: DateTime.utc(2026, 3, 1, 12),
      endsAt: endsAt,
    );

void main() {
  final program = UuidValue.withFormatValidation(programId);

  (MentorshipApi, FakeHttpAdapter) client(Object? body, {int status = 200}) {
    final http = FakeHttpAdapter((_) => jsonTestResponse(body, status: status));
    return (MentorshipApi(createTestDio(http)), http);
  }

  test('cria o programa por POST e lê o 201', () async {
    final (api, http) = client(programBody(), status: 201);

    final created = await api.createProgram(
      UuidValue.withFormatValidation(caId),
      request(),
    );

    final sent = http.requests.single;
    expect(sent.method, 'POST');
    expect(sent.path, '/ca/$caId/mentorship/programs');
    expect(sent.extra['firebaseAuth'], isTrue);
    expect(sent.extra['firebaseAppCheck'], isTrue);
    expect(sent.data, {
      'name': 'Apadrinhamento 2026.1',
      'matchingStrategy': 'manual',
      'mentorsPerMentee': 2,
      'allowOtherCourses': true,
      'startsAt': '2026-03-01T12:00:00.000Z',
      'endsAt': null,
    });
    expect(created.id.uuid, programId);
    expect(created.status, 'draft');
    expect(created.enabledStrategies, ['manual']);
    expect(created.endsAt, isNull);
    expect(created.startsAt, DateTime.utc(2026, 3, 1, 12));
  });

  test('criação só aceita 201', () async {
    final (api, _) = client(programBody());

    await expectLater(
      api.createProgram(UuidValue.withFormatValidation(caId), request()),
      throwsA(isA<DioException>()),
    );
  });

  test('lê a configuração por GET sem corpo', () async {
    final (api, http) = client(
      programBody(endsAt: '2026-07-01T12:00:00Z', status: 'open'),
    );

    final read = await api.readConfiguration(program);

    final sent = http.requests.single;
    expect(sent.method, 'GET');
    expect(sent.path, '/mentorship/programs/$programId/configuration');
    expect(sent.data, isNull);
    expect(read.status, 'open');
    expect(read.endsAt, DateTime.utc(2026, 7, 1, 12));
  });

  test('reconfigura por PUT e lê programa com efeito', () async {
    final (api, http) = client({
      'program': programBody(),
      'effect': {
        'previousStrategy': 'manual',
        'strategyChanged': false,
        'previousMentorsPerMentee': 3,
        'mentorsPerMenteeReduced': true,
        'otherCoursesDisabled': false,
        'requiresExistingReview': true,
      },
    });

    final configured = await api.configureProgram(program, request());

    final sent = http.requests.single;
    expect(sent.method, 'PUT');
    expect(sent.path, '/mentorship/programs/$programId/configuration');
    expect(sent.data, containsPair('endsAt', null));
    expect(configured.program.id.uuid, programId);
    expect(configured.effect.previousMentorsPerMentee, 3);
    expect(configured.effect.mentorsPerMenteeReduced, isTrue);
    expect(configured.effect.requiresExistingReview, isTrue);
  });

  test('envia endsAt em UTC quando informado', () async {
    final (api, http) = client({
      'program': programBody(),
      'effect': {
        'previousStrategy': 'manual',
        'strategyChanged': false,
        'previousMentorsPerMentee': 2,
        'mentorsPerMenteeReduced': false,
        'otherCoursesDisabled': false,
        'requiresExistingReview': false,
      },
    });

    await api.configureProgram(
      program,
      request(endsAt: DateTime.utc(2026, 7, 1, 12)),
    );

    expect(
      (http.requests.single.data as Map)['endsAt'],
      '2026-07-01T12:00:00.000Z',
    );
  });

  test('abre e encerra por POST sem corpo', () async {
    final (api, http) = client(programBody(status: 'open'));

    await api.openProgram(program);
    await api.closeProgram(program);

    expect(http.requests.map((r) => '${r.method} ${r.path}'), [
      'POST /mentorship/programs/$programId/open',
      'POST /mentorship/programs/$programId/close',
    ]);
    expect(http.requests.every((r) => r.data == null), isTrue);
  });

  test('preserva status e envelope de erro do backend', () async {
    final (api, _) = client({
      'error': {
        'code': 'mentorship_forbidden',
        'message': 'Sem permissão',
        'details': null,
      },
    }, status: 403);

    await expectLater(
      api.readConfiguration(program),
      throwsA(
        isA<DioException>()
            .having((e) => e.response?.statusCode, 'HTTP', 403)
            .having(
              (e) => e.response?.data['error']['code'],
              'código',
              'mentorship_forbidden',
            ),
      ),
    );
  });

  test('recusa sucesso sem objeto JSON', () async {
    final (api, _) = client([1, 2]);

    await expectLater(
      api.readConfiguration(program),
      throwsA(isA<FormatException>()),
    );
  });

  test('leitura exige todas as propriedades do programa', () {
    final body = programBody()..remove('mentorsPerMentee');

    expect(
      () => ProgramResponse.fromJson(jsonDecode(jsonEncode(body))),
      throwsA(anything),
    );
  });

  group('inscrição e participantes', () {
    final ca = UuidValue.withFormatValidation(caId);
    final participant = UuidValue.withFormatValidation(participantId);

    test('lista os programas abertos por GET sem corpo', () async {
      final (api, http) = client({
        'programs': [openProgramBody()],
      });

      final list = await api.listOpenPrograms(ca);

      final sent = http.requests.single;
      expect(sent.method, 'GET');
      expect(sent.path, '/ca/$caId/mentorship/programs/open');
      expect(sent.data, isNull);
      expect(sent.extra['firebaseAuth'], isTrue);
      expect(sent.extra['firebaseAppCheck'], isTrue);
      expect(list.programs.single.id.uuid, programId);
      expect(list.programs.single.mentorsPerMentee, 2);
      expect(list.programs.single.allowOtherCourses, isTrue);
      expect(list.programs.single.endsAt, isNull);
    });

    test('inscreve por POST com o papel e lê o 201', () async {
      final (api, http) = client(
        participantBody(role: 'veterano'),
        status: 201,
      );

      final enrolled = await api.enroll(
        program,
        EnrollmentRequest(role: 'veterano'),
      );

      final sent = http.requests.single;
      expect(sent.method, 'POST');
      expect(sent.path, '/mentorship/programs/$programId/participants');
      expect(sent.data, {'role': 'veterano'});
      expect(sent.extra['firebaseAuth'], isTrue);
      expect(enrolled.id.uuid, participantId);
      expect(enrolled.role, 'veterano');
      expect(enrolled.status, 'active');
      expect(enrolled.includeOtherCoursesInQuiz, isFalse);
      expect(enrolled.joinedAt, DateTime.utc(2026, 3, 5, 10));
      expect(enrolled.leftAt, isNull);
    });

    test('inscrição só aceita 201', () async {
      final (api, _) = client(participantBody());

      await expectLater(
        api.enroll(program, EnrollmentRequest(role: 'calouro')),
        throwsA(isA<DioException>()),
      );
    });

    test('lê a própria inscrição por GET em participants/me', () async {
      final (api, http) = client(participantBody());

      final own = await api.readOwnParticipation(program);

      final sent = http.requests.single;
      expect(sent.method, 'GET');
      expect(sent.path, '/mentorship/programs/$programId/participants/me');
      expect(sent.data, isNull);
      expect(own.role, 'calouro');
    });

    test('sai do programa por DELETE e lê a inscrição inativa', () async {
      final (api, http) = client(
        participantBody(status: 'inactive', leftAt: '2026-04-01T09:00:00Z'),
      );

      final left = await api.leaveProgram(program);

      final sent = http.requests.single;
      expect(sent.method, 'DELETE');
      expect(sent.path, '/mentorship/programs/$programId/participants/me');
      expect(sent.data, isNull);
      expect(left.status, 'inactive');
      expect(left.leftAt, DateTime.utc(2026, 4, 1, 9));
    });

    test('lista participantes sem filtros quando omitidos', () async {
      final (api, http) = client({
        'participants': [participantSummaryBody()],
      });

      final list = await api.listParticipants(program);

      final sent = http.requests.single;
      expect(sent.method, 'GET');
      expect(sent.path, '/mentorship/programs/$programId/participants');
      expect(sent.queryParameters, isEmpty);
      expect(list.participants.single.displayName, 'Ana');
      expect(list.participants.single.courseName, 'Medicina');
      expect(list.participants.single.role, 'calouro');
    });

    test('envia os filtros de papel e situação na query', () async {
      final (api, http) = client({'participants': <Object?>[]});

      final list = await api.listParticipants(
        program,
        role: 'veterano',
        status: 'inactive',
      );

      expect(http.requests.single.queryParameters, {
        'role': 'veterano',
        'status': 'inactive',
      });
      expect(list.participants, isEmpty);
    });

    test('remove o participante por DELETE e lê a inscrição inativa', () async {
      final (api, http) = client(
        participantBody(status: 'inactive', leftAt: '2026-04-01T09:00:00Z'),
      );

      final removed = await api.removeParticipant(program, participant);

      final sent = http.requests.single;
      expect(sent.method, 'DELETE');
      expect(
        sent.path,
        '/mentorship/programs/$programId/participants/$participantId',
      );
      expect(sent.data, isNull);
      expect(removed.status, 'inactive');
    });

    test('preserva status e envelope de erro de elegibilidade', () async {
      final (api, _) = client({
        'error': {
          'code': 'mentorship_not_eligible',
          'message': 'Não elegível',
          'details': {'reason': 'course_not_allowed'},
        },
      }, status: 403);

      await expectLater(
        api.enroll(program, EnrollmentRequest(role: 'veterano')),
        throwsA(
          isA<DioException>()
              .having((e) => e.response?.statusCode, 'HTTP', 403)
              .having(
                (e) => e.response?.data['error']['details']['reason'],
                'motivo',
                'course_not_allowed',
              ),
        ),
      );
    });

    test('recusa sucesso sem objeto JSON', () async {
      final (api, _) = client([1]);

      await expectLater(
        api.readOwnParticipation(program),
        throwsA(isA<FormatException>()),
      );
    });

    test('a resposta exige todas as propriedades do participante', () {
      for (final key in ['role', 'status', 'joinedAt', 'leftAt']) {
        final body = participantBody()..remove(key);

        expect(
          () => ParticipantResponse.fromJson(jsonDecode(jsonEncode(body))),
          throwsA(anything),
          reason: 'sem $key',
        );
      }
    });

    test('a listagem exige nome de exibição e curso', () {
      for (final key in ['displayName', 'courseName']) {
        final body = participantSummaryBody()..remove(key);

        expect(
          () =>
              ParticipantSummaryResponse.fromJson(jsonDecode(jsonEncode(body))),
          throwsA(anything),
          reason: 'sem $key',
        );
      }
    });

    test('o pedido de inscrição serializa só o papel', () {
      expect(EnrollmentRequest(role: 'calouro').toJson(), {'role': 'calouro'});
    });
  });

  group('pareamento manual', () {
    final mentor = UuidValue.withFormatValidation(mentorParticipantId);
    final mentee = UuidValue.withFormatValidation(menteeParticipantId);

    test('confirma o par por POST com as duas inscrições e lê o 201', () async {
      final (api, http) = client(pairingBody(), status: 201);

      final created = await api.assignPairing(
        program,
        AssignPairingRequest(mentorId: mentor, menteeId: mentee),
      );

      final sent = http.requests.single;
      expect(sent.method, 'POST');
      expect(sent.path, '/mentorship/programs/$programId/pairings');
      expect(sent.extra['firebaseAuth'], isTrue);
      expect(sent.extra['firebaseAppCheck'], isTrue);
      expect(sent.data, {
        'mentorId': mentorParticipantId,
        'menteeId': menteeParticipantId,
      });
      expect(created.id.uuid, pairingId);
      expect(created.programId.uuid, programId);
      expect(created.mentorId.uuid, mentorParticipantId);
      expect(created.menteeId.uuid, menteeParticipantId);
      expect(created.confirmedById.uuid, accountId);
      expect(created.suggestionId, isNull);
      expect(created.status, 'active');
      expect(created.startsAt, DateTime.utc(2026, 4, 2, 12));
      expect(created.endsAt, isNull);
    });

    test('confirmação só aceita 201', () async {
      final (api, _) = client(pairingBody());

      await expectLater(
        api.assignPairing(
          program,
          AssignPairingRequest(mentorId: mentor, menteeId: mentee),
        ),
        throwsA(isA<DioException>()),
      );
    });

    test('lista os vínculos por GET, sem filtro quando omitido', () async {
      final (api, http) = client({
        'pairings': [
          pairingSummaryBody(),
          pairingSummaryBody(status: 'ended', endsAt: '2026-06-01T00:00:00Z'),
        ],
      });

      final list = await api.listPairings(program);

      final sent = http.requests.single;
      expect(sent.method, 'GET');
      expect(sent.path, '/mentorship/programs/$programId/pairings');
      expect(sent.data, isNull);
      expect(sent.queryParameters, isEmpty);
      expect(sent.extra['firebaseAuth'], isTrue);
      expect(list.pairings, hasLength(2));
      expect(list.pairings.first.mentorDisplayName, 'Bruno');
      expect(list.pairings.first.mentorCourseName, 'Engenharia');
      expect(list.pairings.first.menteeDisplayName, 'Ana');
      expect(list.pairings.first.menteeCourseName, 'Direito');
      expect(list.pairings.last.status, 'ended');
      expect(list.pairings.last.endsAt, DateTime.utc(2026, 6, 1));
    });

    test('envia o filtro de situação na query', () async {
      final (api, http) = client({'pairings': <Object?>[]});

      final list = await api.listPairings(program, status: 'ended');

      expect(http.requests.single.queryParameters, {'status': 'ended'});
      expect(list.pairings, isEmpty);
    });

    test('preserva status e envelope de erro de conflito', () async {
      final (api, _) = client({
        'error': {
          'code': 'pairing_conflict',
          'message': 'Já pareados',
          'details': {'reason': 'already_paired'},
        },
      }, status: 409);

      await expectLater(
        api.assignPairing(
          program,
          AssignPairingRequest(mentorId: mentor, menteeId: mentee),
        ),
        throwsA(
          isA<DioException>()
              .having((e) => e.response?.statusCode, 'HTTP', 409)
              .having(
                (e) => e.response?.data['error']['details']['reason'],
                'motivo',
                'already_paired',
              ),
        ),
      );
    });

    test('recusa sucesso sem objeto JSON', () async {
      final (api, _) = client([1]);

      await expectLater(
        api.listPairings(program),
        throwsA(isA<FormatException>()),
      );
    });

    test('a resposta exige todas as propriedades do vínculo', () {
      for (final key in [
        'id',
        'mentorId',
        'menteeId',
        'suggestionId',
        'confirmedById',
        'status',
        'startsAt',
        'endsAt',
      ]) {
        final body = pairingBody()..remove(key);

        expect(
          () => PairingResponse.fromJson(jsonDecode(jsonEncode(body))),
          throwsA(anything),
          reason: 'sem $key',
        );
      }
    });

    test('a listagem exige nome e curso dos dois lados', () {
      for (final key in [
        'mentorDisplayName',
        'mentorCourseName',
        'menteeDisplayName',
        'menteeCourseName',
      ]) {
        final body = pairingSummaryBody()..remove(key);

        expect(
          () => PairingSummaryResponse.fromJson(jsonDecode(jsonEncode(body))),
          throwsA(anything),
          reason: 'sem $key',
        );
      }
    });

    test('o pedido serializa só as duas inscrições', () {
      expect(
        AssignPairingRequest(mentorId: mentor, menteeId: mentee).toJson(),
        {'mentorId': mentorParticipantId, 'menteeId': menteeParticipantId},
      );
    });
  });
}
