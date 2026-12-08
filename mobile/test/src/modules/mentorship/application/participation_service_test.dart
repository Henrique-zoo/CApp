import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:flutter_test/flutter_test.dart';

final _joined = DateTime.utc(2026, 3, 5);

final _program = OpenProgram(
  id: 'p',
  caId: 'c',
  name: 'Apadrinhamento',
  mentorsPerMentee: 1,
  allowOtherCourses: false,
  startsAt: DateTime.utc(2026, 3, 1),
  endsAt: null,
);

MentorshipParticipant _participant({
  ParticipantRole role = ParticipantRole.calouro,
  ParticipantStatus status = ParticipantStatus.active,
}) => MentorshipParticipant(
  id: 'part',
  programId: 'p',
  userId: 'u',
  role: role,
  status: status,
  includeOtherCoursesInQuiz: false,
  joinedAt: _joined,
  leftAt: status == ParticipantStatus.inactive
      ? DateTime.utc(2026, 4, 1)
      : null,
);

final class _FakeGateway implements ParticipationGateway {
  @override
  Future<List<OpenProgram>> programHistory(String caId) async => [];

  final calls = <String>[];
  ParticipationFailure? failure;

  Never _fail() => throw failure!;

  @override
  Future<List<OpenProgram>> listOpenPrograms(String caId) async {
    calls.add('open $caId');
    if (failure != null) _fail();
    return [_program];
  }

  @override
  Future<MentorshipParticipant> enroll(
    String programId,
    ParticipantRole role,
  ) async {
    calls.add('enroll $programId ${role.wireName}');
    if (failure != null) _fail();
    return _participant(role: role);
  }

  @override
  Future<MentorshipParticipant> readOwn(String programId) async {
    calls.add('own $programId');
    if (failure != null) _fail();
    return _participant();
  }

  @override
  Future<MentorshipParticipant> leave(String programId) async {
    calls.add('leave $programId');
    if (failure != null) _fail();
    return _participant(status: ParticipantStatus.inactive);
  }

  @override
  Future<List<ParticipantSummary>> listParticipants(
    String programId, {
    ParticipantRole? role,
    ParticipantStatus? status,
  }) async {
    calls.add('list $programId ${role?.wireName} ${status?.wireName}');
    if (failure != null) _fail();
    return [
      ParticipantSummary(
        participant: _participant(),
        displayName: 'Ana',
        courseName: 'Medicina',
      ),
    ];
  }

  @override
  Future<MentorshipParticipant> removeParticipant(
    String programId,
    String participantId,
  ) async {
    calls.add('remove $programId $participantId');
    if (failure != null) _fail();
    return _participant(status: ParticipantStatus.inactive);
  }
}

void main() {
  late _FakeGateway gateway;
  late ParticipationService service;

  setUp(() {
    gateway = _FakeGateway();
    service = ParticipationService(gateway);
  });

  Matcher failsWith(ParticipationFailureReason reason) => throwsA(
    isA<ParticipationFailure>().having((f) => f.reason, 'motivo', reason),
  );

  test('lista os programas abertos do CA pela porta', () async {
    expect(await service.listOpenPrograms('c'), [_program]);
    expect(gateway.calls, ['open c']);
  });

  test('inscreve com o papel declarado, sem reinterpretá-lo', () async {
    final enrolled = await service.enroll('p', ParticipantRole.veterano);

    expect(enrolled.role, ParticipantRole.veterano);
    expect(enrolled.isActive, isTrue);
    expect(gateway.calls, ['enroll p veterano']);
  });

  test('a recusa de elegibilidade propaga sem tradução', () async {
    for (final reason in [
      ParticipationFailureReason.notEligible,
      ParticipationFailureReason.courseNotAllowed,
      ParticipationFailureReason.alreadyEnrolled,
      ParticipationFailureReason.enrollmentClosed,
    ]) {
      gateway.failure = ParticipationFailure(reason);

      await expectLater(
        service.enroll('p', ParticipantRole.calouro),
        failsWith(reason),
      );
    }
  });

  test('a própria inscrição devolve o participante existente', () async {
    final own = await service.readOwn('p');

    expect(own, _participant());
  });

  test('quem não está inscrito recebe null em vez de falha', () async {
    gateway.failure = const ParticipationFailure(
      ParticipationFailureReason.notEnrolled,
    );

    expect(await service.readOwn('p'), isNull);
  });

  test('outras falhas da consulta própria continuam sendo falhas', () async {
    for (final reason in [
      ParticipationFailureReason.notFound,
      ParticipationFailureReason.unauthorized,
      ParticipationFailureReason.unavailable,
    ]) {
      gateway.failure = ParticipationFailure(reason);

      await expectLater(service.readOwn('p'), failsWith(reason));
    }
  });

  test('sair devolve a inscrição inativa', () async {
    final left = await service.leave('p');

    expect(left.status, ParticipantStatus.inactive);
    expect(left.isActive, isFalse);
    expect(left.leftAt, isNotNull);
  });

  test('sair de novo propaga o estado inválido', () async {
    gateway.failure = const ParticipationFailure(
      ParticipationFailureReason.invalidState,
    );

    await expectLater(
      service.leave('p'),
      failsWith(ParticipationFailureReason.invalidState),
    );
  });

  test('a listagem repassa os filtros de papel e situação', () async {
    await service.listParticipants('p');
    await service.listParticipants(
      'p',
      role: ParticipantRole.calouro,
      status: ParticipantStatus.inactive,
    );

    expect(gateway.calls, ['list p null null', 'list p calouro inactive']);
  });

  test('a listagem traz nome e curso de cada participante', () async {
    final list = await service.listParticipants('p');

    expect(list.single.displayName, 'Ana');
    expect(list.single.courseName, 'Medicina');
    expect(list.single.participant, _participant());
  });

  test('gestor sem permissão recebe forbidden na lista e na remoção', () async {
    gateway.failure = const ParticipationFailure(
      ParticipationFailureReason.forbidden,
    );

    await expectLater(
      service.listParticipants('p'),
      failsWith(ParticipationFailureReason.forbidden),
    );
    await expectLater(
      service.removeParticipant('p', 'part'),
      failsWith(ParticipationFailureReason.forbidden),
    );
  });

  test('remover devolve a inscrição inativa do participante', () async {
    final removed = await service.removeParticipant('p', 'part');

    expect(removed.status, ParticipantStatus.inactive);
    expect(gateway.calls, ['remove p part']);
  });

  group('rótulos do contrato', () {
    test('papel e situação convertem de e para o rótulo', () {
      for (final role in ParticipantRole.values) {
        expect(ParticipantRole.fromWireName(role.wireName), role);
      }
      for (final status in ParticipantStatus.values) {
        expect(ParticipantStatus.fromWireName(status.wireName), status);
      }
    });

    test('rótulo desconhecido não vira papel nem situação', () {
      expect(ParticipantRole.fromWireName('reitor'), isNull);
      expect(ParticipantStatus.fromWireName('suspenso'), isNull);
    });
  });
}
