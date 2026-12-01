import 'package:capp/src/infrastructure/backend/mentorship/mentorship.dart';
import 'package:capp/src/modules/mentorship/infrastructure/backend/backend_pairing_gateway.dart';
import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../../support/http_fakes.dart';
import '../../../../infrastructure/backend/mentorship/mentorship_api_test.dart'
    show
        accountId,
        menteeParticipantId,
        mentorParticipantId,
        pairingBody,
        pairingId,
        pairingSummaryBody,
        programId;

Map<String, Object?> errorBody(String code, [Object? details]) => {
  'error': {'code': code, 'message': 'público', 'details': details},
};

void main() {
  ({BackendPairingGateway gateway, FakeHttpAdapter http}) setUp(
    Object? body, {
    int status = 200,
  }) {
    final http = FakeHttpAdapter((_) => jsonTestResponse(body, status: status));
    return (
      gateway: BackendPairingGateway(MentorshipApi(createTestDio(http))),
      http: http,
    );
  }

  Future<MentorshipPairing> assign(BackendPairingGateway gateway) =>
      gateway.assign(
        programId,
        mentorId: mentorParticipantId,
        menteeId: menteeParticipantId,
      );

  Matcher failsWith(PairingFailureReason reason, {PairingRefusal? refusal}) =>
      throwsA(
        isA<PairingFailure>()
            .having((f) => f.reason, 'motivo', reason)
            .having((f) => f.refusal, 'recusa', refusal),
      );

  group('converte as respostas em modelos de aplicação', () {
    test('vínculo confirmado', () async {
      final (:gateway, :http) = setUp(pairingBody(), status: 201);

      final pairing = await assign(gateway);

      expect(pairing.id, pairingId);
      expect(pairing.programId, programId);
      expect(pairing.mentorId, mentorParticipantId);
      expect(pairing.menteeId, menteeParticipantId);
      expect(pairing.confirmedById, accountId);
      expect(pairing.suggestionId, isNull);
      expect(pairing.status, PairingStatus.active);
      expect(pairing.isActive, isTrue);
      expect(pairing.startsAt, DateTime.utc(2026, 4, 2, 12));
      expect(pairing.endsAt, isNull);
    });

    test('listagem com nome e curso, vigentes e encerrados', () async {
      final (:gateway, :http) = setUp({
        'pairings': [
          pairingSummaryBody(),
          pairingSummaryBody(status: 'ended', endsAt: '2026-06-01T00:00:00Z'),
        ],
      });

      final list = await gateway.list(programId);

      expect(list.map((s) => s.pairing.status), [
        PairingStatus.active,
        PairingStatus.ended,
      ]);
      expect(list.first.mentorDisplayName, 'Bruno');
      expect(list.first.mentorCourseName, 'Engenharia');
      expect(list.first.menteeDisplayName, 'Ana');
      expect(list.first.menteeCourseName, 'Direito');
      expect(list.last.pairing.endsAt, DateTime.utc(2026, 6, 1));
      expect(list.last.pairing.isActive, isFalse);
    });

    test('sem vínculos devolve lista vazia', () async {
      final (:gateway, :http) = setUp({'pairings': <Object?>[]});

      expect(await gateway.list(programId), isEmpty);
    });
  });

  group('envia o pedido esperado', () {
    test('as duas inscrições no corpo ao confirmar', () async {
      final (:gateway, :http) = setUp(pairingBody(), status: 201);

      await assign(gateway);

      final sent = http.requests.single;
      expect(sent.method, 'POST');
      expect(sent.path, '/mentorship/programs/$programId/pairings');
      expect(sent.data, {
        'mentorId': mentorParticipantId,
        'menteeId': menteeParticipantId,
      });
    });

    test('situação por rótulo do contrato', () async {
      final (:gateway, :http) = setUp({'pairings': <Object?>[]});

      await gateway.list(programId, status: PairingStatus.ended);

      final sent = http.requests.single;
      expect(sent.method, 'GET');
      expect(sent.path, '/mentorship/programs/$programId/pairings');
      expect(sent.queryParameters, {'status': 'ended'});
    });

    test('sem filtro não envia query', () async {
      final (:gateway, :http) = setUp({'pairings': <Object?>[]});

      await gateway.list(programId);

      expect(http.requests.single.queryParameters, isEmpty);
    });
  });

  group('traduz o envelope de erro', () {
    final cases = {
      (400, 'pairing_selection_incomplete'):
          PairingFailureReason.incompleteSelection,
      (403, 'mentorship_forbidden'): PairingFailureReason.forbidden,
      (404, 'mentorship_not_found'): PairingFailureReason.notFound,
      (404, 'participant_not_found'): PairingFailureReason.participantNotFound,
      (400, 'invalid_pairing_request'): PairingFailureReason.invalidRequest,
      (400, 'invalid_pairing_filter'): PairingFailureReason.invalidRequest,
      (413, 'payload_too_large'): PairingFailureReason.invalidRequest,
      (415, 'unsupported_media_type'): PairingFailureReason.invalidRequest,
    };
    for (final MapEntry(key: (status, code), value: reason) in cases.entries) {
      test('$status $code', () async {
        final (:gateway, :http) = setUp(errorBody(code), status: status);

        await expectLater(assign(gateway), failsWith(reason));
      });
    }

    test('conflito carrega a regra recusada de cada motivo', () async {
      for (final refusal in [
        PairingRefusal.alreadyPaired,
        PairingRefusal.mentorCapacityReached,
        PairingRefusal.inactiveParticipant,
        PairingRefusal.programNotAcceptingPairings,
      ]) {
        final (:gateway, :http) = setUp(
          errorBody('pairing_conflict', {'reason': refusal.wireName}),
          status: 409,
        );

        await expectLater(
          assign(gateway),
          failsWith(PairingFailureReason.pairingConflict, refusal: refusal),
        );
      }
    });

    test('seleção inválida carrega a regra recusada de cada motivo', () async {
      for (final refusal in [
        PairingRefusal.sameParticipant,
        PairingRefusal.roleMismatch,
      ]) {
        final (:gateway, :http) = setUp(
          errorBody('invalid_pairing', {'reason': refusal.wireName}),
          status: 422,
        );

        await expectLater(
          assign(gateway),
          failsWith(PairingFailureReason.invalidPairing, refusal: refusal),
        );
      }
    });

    test('conflito sem detalhes ou com motivo novo não tem recusa', () async {
      for (final details in [
        null,
        <String, Object?>{},
        {'reason': 'motivo_novo'},
      ]) {
        final (:gateway, :http) = setUp(
          errorBody('pairing_conflict', details),
          status: 409,
        );

        await expectLater(
          assign(gateway),
          failsWith(PairingFailureReason.pairingConflict),
        );
      }
    });

    test('a mesma recusa vale na listagem', () async {
      final (:gateway, :http) = setUp(
        errorBody('mentorship_forbidden'),
        status: 403,
      );

      await expectLater(
        gateway.list(programId),
        failsWith(PairingFailureReason.forbidden),
      );
    });
  });

  test('sem código conhecido decide pelo status HTTP', () async {
    for (final (status, reason) in [
      (401, PairingFailureReason.unauthorized),
      (503, PairingFailureReason.unavailable),
      (429, PairingFailureReason.unavailable),
      (408, PairingFailureReason.unavailable),
      (418, PairingFailureReason.unexpectedResponse),
    ]) {
      final (:gateway, :http) = setUp(errorBody('outro'), status: status);

      await expectLater(gateway.list(programId), failsWith(reason));
    }
  });

  test('corpo de erro sem envelope decide pelo status HTTP', () async {
    final (:gateway, :http) = setUp('texto solto', status: 502);

    await expectLater(
      gateway.list(programId),
      failsWith(PairingFailureReason.unavailable),
    );
  });

  test('falha de rede vira indisponível', () async {
    final http = FakeHttpAdapter(
      (options) => throw DioException.connectionError(
        requestOptions: options,
        reason: 'sem rede',
      ),
    );
    final gateway = BackendPairingGateway(MentorshipApi(createTestDio(http)));

    await expectLater(
      assign(gateway),
      failsWith(PairingFailureReason.unavailable),
    );
  });

  test('resposta fora do contrato vira unexpectedResponse', () async {
    for (final body in [
      pairingBody(status: 'suspenso'),
      (pairingBody()..remove('startsAt')),
      [1],
    ]) {
      final (:gateway, :http) = setUp(body, status: 201);

      await expectLater(
        assign(gateway),
        failsWith(PairingFailureReason.unexpectedResponse),
      );
    }
  });

  test(
    'situação desconhecida na listagem invalida a resposta inteira',
    () async {
      final (:gateway, :http) = setUp({
        'pairings': [
          pairingSummaryBody(),
          pairingSummaryBody(status: 'pausado'),
        ],
      });

      await expectLater(
        gateway.list(programId),
        failsWith(PairingFailureReason.unexpectedResponse),
      );
    },
  );

  test('identificador local malformado não chega à rede', () async {
    final (:gateway, :http) = setUp(pairingBody(), status: 201);

    await expectLater(
      gateway.assign('não-é-uuid', mentorId: 'a', menteeId: 'b'),
      failsWith(PairingFailureReason.unexpectedResponse),
    );
    await expectLater(
      gateway.assign(
        programId,
        mentorId: 'não-é-uuid',
        menteeId: menteeParticipantId,
      ),
      failsWith(PairingFailureReason.unexpectedResponse),
    );
    await expectLater(
      gateway.list('nada'),
      failsWith(PairingFailureReason.unexpectedResponse),
    );
    expect(http.requests, isEmpty);
  });
}
