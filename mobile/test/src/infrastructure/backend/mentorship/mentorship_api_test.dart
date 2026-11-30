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
}
