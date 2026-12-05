import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:flutter_test/flutter_test.dart';

final start = DateTime.utc(2026, 3, 1);

ProgramConfiguration config({
  String name = 'Apadrinhamento',
  int mentors = 1,
  DateTime? endsAt,
}) => ProgramConfiguration(
  name: name,
  matchingStrategy: MatchingStrategy.manual,
  mentorsPerMentee: mentors,
  allowOtherCourses: false,
  startsAt: start,
  endsAt: endsAt,
);

MentorshipProgram programOf(ProgramConfiguration configuration) =>
    MentorshipProgram(
      id: 'p',
      caId: 'c',
      createdById: 'u',
      status: ProgramStatus.draft,
      configuration: configuration,
      enabledStrategies: {MatchingStrategy.manual},
    );

final class FakeGateway implements ProgramConfigurationGateway {
  @override
  Future<List<MentorshipProgram>> listPrograms(String caId) async => [];

  final calls = <String>[];

  @override
  Future<MentorshipProgram> create(String caId, ProgramConfiguration config) {
    calls.add('create $caId');
    return Future.value(programOf(config));
  }

  @override
  Future<MentorshipProgram> read(String programId) async {
    calls.add('read $programId');
    return programOf(config());
  }

  @override
  Future<ConfiguredProgram> configure(
    String programId,
    ProgramConfiguration config,
  ) async {
    calls.add('configure $programId');
    return ConfiguredProgram(
      program: programOf(config),
      effect: const ReconfigurationEffect(
        previousStrategy: MatchingStrategy.manual,
        strategyChanged: false,
        previousMentorsPerMentee: 1,
        mentorsPerMenteeReduced: false,
        otherCoursesDisabled: false,
        requiresExistingReview: false,
      ),
    );
  }

  @override
  Future<MentorshipProgram> open(String programId) async {
    calls.add('open $programId');
    return programOf(config());
  }

  @override
  Future<MentorshipProgram> close(String programId) async {
    calls.add('close $programId');
    return programOf(config());
  }
}

void main() {
  late FakeGateway gateway;
  late ProgramConfigurationService service;

  setUp(() {
    gateway = FakeGateway();
    service = ProgramConfigurationService(gateway);
  });

  Matcher invalid() => throwsA(
    isA<ProgramConfigurationFailure>().having(
      (f) => f.reason,
      'motivo',
      ProgramConfigurationFailureReason.invalidConfiguration,
    ),
  );

  group('validação local', () {
    test('aceita limites mínimo e máximo de padrinhos', () {
      expect(config(mentors: 1).isValid, isTrue);
      expect(
        config(mentors: ProgramConfiguration.maxMentorsPerMentee).isValid,
        isTrue,
      );
    });

    test('recusa nome vazio, padrinhos fora do limite e janela inválida', () {
      expect(config(name: '   ').isValid, isFalse);
      expect(config(mentors: 0).isValid, isFalse);
      expect(config(mentors: -1).isValid, isFalse);
      expect(
        config(mentors: ProgramConfiguration.maxMentorsPerMentee + 1).isValid,
        isFalse,
      );
      expect(config(endsAt: start).isValid, isFalse);
      expect(
        config(endsAt: start.subtract(const Duration(days: 1))).isValid,
        isFalse,
      );
      expect(
        config(endsAt: start.add(const Duration(seconds: 1))).isValid,
        isTrue,
      );
    });

    test('withoutEnd remove o término e copyWith o preserva', () {
      final withEnd = config(endsAt: start.add(const Duration(days: 1)));

      expect(withEnd.copyWith(mentorsPerMentee: 3).endsAt, withEnd.endsAt);
      expect(withEnd.withoutEnd().endsAt, isNull);
    });
  });

  test('criação e reconfiguração inválidas não chegam ao gateway', () async {
    await expectLater(service.create('c', config(mentors: 0)), invalid());
    await expectLater(service.configure('p', config(name: '')), invalid());

    expect(gateway.calls, isEmpty);
  });

  test('delega operações válidas ao gateway', () async {
    await service.create('c', config());
    await service.read('p');
    final configured = await service.configure('p', config(mentors: 2));
    await service.open('p');
    await service.close('p');

    expect(gateway.calls, [
      'create c',
      'read p',
      'configure p',
      'open p',
      'close p',
    ]);
    expect(configured.program.configuration.mentorsPerMentee, 2);
  });

  test('estados do programa habilitam apenas as ações cabíveis', () {
    MentorshipProgram withStatus(ProgramStatus status) => MentorshipProgram(
      id: 'p',
      caId: 'c',
      createdById: 'u',
      status: status,
      configuration: config(),
      enabledStrategies: {MatchingStrategy.manual},
    );

    final draft = withStatus(ProgramStatus.draft);
    final open = withStatus(ProgramStatus.open);
    final closed = withStatus(ProgramStatus.closed);

    expect([draft.canOpen, open.canOpen, closed.canOpen], [true, false, false]);
    expect(
      [draft.canClose, open.canClose, closed.canClose],
      [false, true, false],
    );
    expect(
      [draft.canReconfigure, open.canReconfigure, closed.canReconfigure],
      [true, true, false],
    );
    expect(draft.isStrategyEnabled(MatchingStrategy.manual), isTrue);
    expect(draft.isStrategyEnabled(MatchingStrategy.neural), isFalse);
  });

  test('rótulos do contrato fazem ida e volta', () {
    for (final s in MatchingStrategy.values) {
      expect(MatchingStrategy.fromWireName(s.wireName), s);
    }
    for (final s in ProgramStatus.values) {
      expect(ProgramStatus.fromWireName(s.wireName), s);
    }
    expect(MatchingStrategy.fromWireName('quantum'), isNull);
    expect(ProgramStatus.fromWireName('archived'), isNull);
  });
}
