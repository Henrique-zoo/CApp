import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:flutter_test/flutter_test.dart';

final _startsAt = DateTime.utc(2026, 4, 2, 12);

MentorshipPairing _pairing({
  PairingStatus status = PairingStatus.active,
  String mentorId = 'm',
  String menteeId = 'c',
}) => MentorshipPairing(
  id: 'v',
  programId: 'p',
  mentorId: mentorId,
  menteeId: menteeId,
  suggestionId: null,
  confirmedById: 'gestor',
  status: status,
  startsAt: _startsAt,
  endsAt: status == PairingStatus.ended ? DateTime.utc(2026, 6, 1) : null,
);

final class _FakeGateway implements PairingGateway {
  final calls = <String>[];
  PairingFailure? failure;

  @override
  Future<MentorshipPairing> assign(
    String programId, {
    required String mentorId,
    required String menteeId,
  }) async {
    calls.add('assign $programId $mentorId $menteeId');
    if (failure case final error?) throw error;
    return _pairing(mentorId: mentorId, menteeId: menteeId);
  }

  @override
  Future<List<PairingSummary>> list(
    String programId, {
    PairingStatus? status,
  }) async {
    calls.add('list $programId ${status?.wireName}');
    if (failure case final error?) throw error;
    return [
      PairingSummary(
        pairing: _pairing(),
        mentorDisplayName: 'Bruno',
        mentorCourseName: 'Engenharia',
        menteeDisplayName: 'Ana',
        menteeCourseName: 'Direito',
      ),
    ];
  }
}

void main() {
  late _FakeGateway gateway;
  late PairingService service;

  setUp(() {
    gateway = _FakeGateway();
    service = PairingService(gateway);
  });

  Matcher failsWith(PairingFailureReason reason, {PairingRefusal? refusal}) =>
      throwsA(
        isA<PairingFailure>()
            .having((f) => f.reason, 'motivo', reason)
            .having((f) => f.refusal, 'recusa', refusal),
      );

  group('confirmação do par', () {
    test('repassa o programa e as duas inscrições à porta', () async {
      final pairing = await service.assign('p', mentorId: 'm', menteeId: 'c');

      expect(pairing, _pairing());
      expect(pairing.isActive, isTrue);
      expect(pairing.suggestionId, isNull);
      expect(gateway.calls, ['assign p m c']);
    });

    test('seleção incompleta é recusada sem chamar o servidor', () async {
      for (final (mentor, mentee) in <(String?, String?)>[
        (null, 'c'),
        ('m', null),
        (null, null),
        ('', 'c'),
        ('m', ''),
      ]) {
        expect(
          () => service.assign('p', mentorId: mentor, menteeId: mentee),
          failsWith(PairingFailureReason.incompleteSelection),
          reason: '$mentor / $mentee',
        );
      }
      expect(gateway.calls, isEmpty);
    });

    test('as recusas do servidor propagam sem tradução', () async {
      for (final failure in const [
        PairingFailure(PairingFailureReason.forbidden),
        PairingFailure(PairingFailureReason.participantNotFound),
        PairingFailure(
          PairingFailureReason.pairingConflict,
          refusal: PairingRefusal.alreadyPaired,
        ),
        PairingFailure(
          PairingFailureReason.pairingConflict,
          refusal: PairingRefusal.mentorCapacityReached,
        ),
        PairingFailure(
          PairingFailureReason.invalidPairing,
          refusal: PairingRefusal.roleMismatch,
        ),
      ]) {
        gateway.failure = failure;

        await expectLater(
          service.assign('p', mentorId: 'm', menteeId: 'c'),
          failsWith(failure.reason, refusal: failure.refusal),
        );
      }
    });
  });

  group('listagem', () {
    test('traz o vínculo com nome e curso dos dois lados', () async {
      final list = await service.listPairings('p');

      expect(list.single.pairing, _pairing());
      expect(list.single.mentorDisplayName, 'Bruno');
      expect(list.single.mentorCourseName, 'Engenharia');
      expect(list.single.menteeDisplayName, 'Ana');
      expect(list.single.menteeCourseName, 'Direito');
    });

    test('repassa o filtro de situação, quando informado', () async {
      await service.listPairings('p');
      await service.listPairings('p', status: PairingStatus.active);
      await service.listPairings('p', status: PairingStatus.ended);

      expect(gateway.calls, ['list p null', 'list p active', 'list p ended']);
    });

    test('quem não gere o programa recebe forbidden', () async {
      gateway.failure = const PairingFailure(PairingFailureReason.forbidden);

      await expectLater(
        service.listPairings('p'),
        failsWith(PairingFailureReason.forbidden),
      );
    });
  });

  group('modelos e rótulos do contrato', () {
    test('situação converte de e para o rótulo', () {
      for (final status in PairingStatus.values) {
        expect(PairingStatus.fromWireName(status.wireName), status);
      }
      expect(PairingStatus.fromWireName('suspenso'), isNull);
    });

    test('recusa converte de e para o rótulo', () {
      for (final refusal in PairingRefusal.values) {
        expect(PairingRefusal.fromWireName(refusal.wireName), refusal);
      }
      expect(PairingRefusal.fromWireName('outra'), isNull);
    });

    test('vínculo encerrado não está vigente', () {
      expect(_pairing(status: PairingStatus.ended).isActive, isFalse);
    });

    test('igualdade compara todos os campos', () {
      expect(_pairing(), _pairing());
      expect(_pairing().hashCode, _pairing().hashCode);
      expect(_pairing(), isNot(_pairing(mentorId: 'outro')));
      expect(_pairing(), isNot(_pairing(status: PairingStatus.ended)));
    });
  });
}
