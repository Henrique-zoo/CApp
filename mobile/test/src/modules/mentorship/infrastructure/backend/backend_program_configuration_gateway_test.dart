import 'package:capp/src/infrastructure/backend/mentorship/mentorship.dart';
import 'package:capp/src/modules/mentorship/infrastructure/backend/backend_program_configuration_gateway.dart';
import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../../support/http_fakes.dart';
import '../../../../infrastructure/backend/mentorship/mentorship_api_test.dart'
    show accountId, caId, programBody, programId;

final config = ProgramConfiguration(
  name: '  Apadrinhamento 2026.1 ',
  matchingStrategy: MatchingStrategy.manual,
  mentorsPerMentee: 2,
  allowOtherCourses: true,
  startsAt: DateTime.utc(2026, 3, 1, 12),
);

Map<String, Object?> errorBody(String code, [Object? details]) => {
  'error': {'code': code, 'message': 'público', 'details': details},
};

void main() {
  ({BackendProgramConfigurationGateway gateway, FakeHttpAdapter http}) setUp(
    Object? body, {
    int status = 200,
  }) {
    final http = FakeHttpAdapter((_) => jsonTestResponse(body, status: status));
    return (
      gateway: BackendProgramConfigurationGateway(
        MentorshipApi(createTestDio(http)),
      ),
      http: http,
    );
  }

  Matcher failsWith(
    ProgramConfigurationFailureReason reason, {
    MatchingStrategy? strategy,
  }) => throwsA(
    isA<ProgramConfigurationFailure>()
        .having((f) => f.reason, 'motivo', reason)
        .having((f) => f.strategy, 'estratégia', strategy),
  );

  test('converte o programa e mantém só estratégias conhecidas', () async {
    final (:gateway, :http) = setUp(
      programBody(
        status: 'open',
        endsAt: '2026-07-01T12:00:00Z',
        enabled: ['manual', 'quantum'],
      ),
    );

    final program = await gateway.read(programId);

    expect(program.id, programId);
    expect(program.caId, caId);
    expect(program.createdById, accountId);
    expect(program.status, ProgramStatus.open);
    expect(program.configuration.mentorsPerMentee, 2);
    expect(program.configuration.allowOtherCourses, isTrue);
    expect(program.configuration.endsAt, DateTime.utc(2026, 7, 1, 12));
    expect(program.enabledStrategies, {MatchingStrategy.manual});
    expect(program.canClose, isTrue);
    expect(program.canOpen, isFalse);
  });

  test('envia nome aparado e datas em UTC ao criar', () async {
    final (:gateway, :http) = setUp(programBody(), status: 201);

    await gateway.create(caId, config);

    final body = http.requests.single.data as Map;
    expect(body['name'], 'Apadrinhamento 2026.1');
    expect(body['matchingStrategy'], 'manual');
    expect(body['startsAt'], '2026-03-01T12:00:00.000Z');
  });

  test('reconfiguração devolve programa e efeito', () async {
    final (:gateway, :http) = setUp({
      'program': programBody(),
      'effect': {
        'previousStrategy': 'manual',
        'strategyChanged': false,
        'previousMentorsPerMentee': 4,
        'mentorsPerMenteeReduced': true,
        'otherCoursesDisabled': true,
        'requiresExistingReview': true,
      },
    });

    final result = await gateway.configure(programId, config);

    expect(result.program.id, programId);
    expect(result.effect.previousStrategy, MatchingStrategy.manual);
    expect(result.effect.previousMentorsPerMentee, 4);
    expect(result.effect.otherCoursesDisabled, isTrue);
    expect(result.effect.requiresExistingReview, isTrue);
  });

  group('traduz o envelope de erro', () {
    final cases = {
      (400, 'invalid_program_configuration'):
          ProgramConfigurationFailureReason.invalidConfiguration,
      (403, 'mentorship_forbidden'):
          ProgramConfigurationFailureReason.forbidden,
      (404, 'mentorship_not_found'): ProgramConfigurationFailureReason.notFound,
      (409, 'invalid_program_state'):
          ProgramConfigurationFailureReason.invalidState,
    };
    for (final MapEntry(key: (status, code), value: reason) in cases.entries) {
      test('$status $code', () async {
        final (:gateway, :http) = setUp(errorBody(code), status: status);

        await expectLater(gateway.open(programId), failsWith(reason));
      });
    }
  });

  test('estratégia indisponível informa a estratégia recusada', () async {
    final (:gateway, :http) = setUp(
      errorBody('matching_strategy_unavailable', {'strategy': 'neural'}),
      status: 422,
    );

    await expectLater(
      gateway.configure(programId, config),
      failsWith(
        ProgramConfigurationFailureReason.strategyUnavailable,
        strategy: MatchingStrategy.neural,
      ),
    );
  });

  test('sem código conhecido decide pelo status HTTP', () async {
    for (final (status, reason) in [
      (401, ProgramConfigurationFailureReason.unauthorized),
      (503, ProgramConfigurationFailureReason.unavailable),
      (429, ProgramConfigurationFailureReason.unavailable),
      (418, ProgramConfigurationFailureReason.unexpectedResponse),
    ]) {
      final (:gateway, :http) = setUp(errorBody('outro'), status: status);

      await expectLater(gateway.read(programId), failsWith(reason));
    }
  });

  test('falha de rede vira indisponível', () async {
    final http = FakeHttpAdapter(
      (options) => throw DioException.connectionError(
        requestOptions: options,
        reason: 'sem rede',
      ),
    );
    final gateway = BackendProgramConfigurationGateway(
      MentorshipApi(createTestDio(http)),
    );

    await expectLater(
      gateway.read(programId),
      failsWith(ProgramConfigurationFailureReason.unavailable),
    );
  });

  test('resposta fora do contrato vira unexpectedResponse', () async {
    for (final body in [
      programBody(strategy: 'quantum'),
      programBody(status: 'archived'),
      (programBody()..remove('name')),
      [1],
    ]) {
      final (:gateway, :http) = setUp(body);

      await expectLater(
        gateway.read(programId),
        failsWith(ProgramConfigurationFailureReason.unexpectedResponse),
      );
    }
  });

  test('identificador local malformado não chega à rede', () async {
    final (:gateway, :http) = setUp(programBody());

    await expectLater(
      gateway.read('não-é-uuid'),
      failsWith(ProgramConfigurationFailureReason.unexpectedResponse),
    );
    expect(http.requests, isEmpty);
  });
}
