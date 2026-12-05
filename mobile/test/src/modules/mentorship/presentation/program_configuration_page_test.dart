/// Testes da tela de configuração do programa de apadrinhamento (§ 9.4).
///
/// Usam um gateway controlado, sem rede, para verificar o que a tela envia, o
/// que desativa e como apresenta as recusas tipadas.
library;

import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:capp/src/modules/mentorship/mentorship_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

final _start = DateTime(2026, 3, 1);

ProgramConfiguration _config({
  String name = 'Apadrinhamento 2026',
  MatchingStrategy strategy = MatchingStrategy.manual,
  int mentors = 2,
  bool otherCourses = false,
  DateTime? endsAt,
}) => ProgramConfiguration(
  name: name,
  matchingStrategy: strategy,
  mentorsPerMentee: mentors,
  allowOtherCourses: otherCourses,
  startsAt: _start,
  endsAt: endsAt,
);

MentorshipProgram _program(
  ProgramConfiguration config, {
  ProgramStatus status = ProgramStatus.draft,
}) => MentorshipProgram(
  id: 'p1',
  caId: 'c1',
  createdById: 'u1',
  status: status,
  configuration: config,
  enabledStrategies: {MatchingStrategy.manual},
);

const _noEffect = ReconfigurationEffect(
  previousStrategy: MatchingStrategy.manual,
  strategyChanged: false,
  previousMentorsPerMentee: 2,
  mentorsPerMenteeReduced: false,
  otherCoursesDisabled: false,
  requiresExistingReview: false,
);

final class _Gateway implements ProgramConfigurationGateway {
  @override
  Future<List<MentorshipProgram>> listPrograms(String caId) async => [];

  _Gateway(this.program);

  MentorshipProgram program;
  Object? failure;
  ReconfigurationEffect effect = _noEffect;
  final calls = <String>[];
  ProgramConfiguration? sent;

  Future<T> _answer<T>(T value) async {
    if (failure case final error?) throw error;
    return value;
  }

  @override
  Future<MentorshipProgram> create(String caId, ProgramConfiguration config) {
    calls.add('create $caId');
    sent = config;
    program = _program(config);
    return _answer(program);
  }

  @override
  Future<MentorshipProgram> read(String programId) {
    calls.add('read $programId');
    return _answer(program);
  }

  @override
  Future<ConfiguredProgram> configure(
    String programId,
    ProgramConfiguration config,
  ) {
    calls.add('configure $programId');
    sent = config;
    program = _program(config, status: program.status);
    return _answer(ConfiguredProgram(program: program, effect: effect));
  }

  @override
  Future<MentorshipProgram> open(String programId) {
    calls.add('open $programId');
    program = _program(program.configuration, status: ProgramStatus.open);
    return _answer(program);
  }

  @override
  Future<MentorshipProgram> close(String programId) {
    calls.add('close $programId');
    program = _program(program.configuration, status: ProgramStatus.closed);
    return _answer(program);
  }
}

Future<void> _pump(
  WidgetTester tester,
  _Gateway gateway, {
  String? programId = 'p1',
  String? caId,
}) async {
  // Altura suficiente para o ListView construir o formulário inteiro.
  tester.view.physicalSize = const Size(800, 2600);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    MaterialApp(
      home: Scaffold(
        body: ProgramConfigurationPage(
          service: ProgramConfigurationService(gateway),
          programId: programId,
          caId: caId,
          now: () => DateTime(2026, 3, 1),
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

Finder _field(String label) => find.widgetWithText(TextFormField, label);

void main() {
  testWidgets('carrega e apresenta a configuração vigente', (tester) async {
    final gateway = _Gateway(_program(_config(otherCourses: true)));
    await _pump(tester, gateway);

    expect(gateway.calls, ['read p1']);
    expect(find.text('Rascunho'), findsOneWidget);
    expect(find.text('Apadrinhamento 2026'), findsOneWidget);
    expect(find.text('2'), findsOneWidget);
    expect(find.text('01/03/2026'), findsOneWidget);
    expect(find.text('Sem término'), findsOneWidget);
    expect(
      tester.widget<SwitchListTile>(find.byType(SwitchListTile)).value,
      isTrue,
    );
  });

  testWidgets('desativa estratégias que o servidor não habilita', (
    tester,
  ) async {
    await _pump(tester, _Gateway(_program(_config())));

    expect(find.text('Indisponível no momento'), findsNWidgets(3));
    final tiles = tester
        .widgetList<RadioListTile<MatchingStrategy>>(
          find.byType(RadioListTile<MatchingStrategy>),
        )
        .toList();
    expect(tiles.map((tile) => tile.enabled), [true, false, false, false]);
  });

  testWidgets('reconfigura com os valores editados e mostra o efeito', (
    tester,
  ) async {
    final gateway = _Gateway(_program(_config(mentors: 3)))
      ..effect = const ReconfigurationEffect(
        previousStrategy: MatchingStrategy.manual,
        strategyChanged: false,
        previousMentorsPerMentee: 3,
        mentorsPerMenteeReduced: true,
        otherCoursesDisabled: false,
        requiresExistingReview: true,
      );
    await _pump(tester, gateway);

    await tester.enterText(_field('Padrinhos por calouro'), '2');
    await tester.tap(find.byType(SwitchListTile));
    await tester.tap(find.text('Salvar configuração'));
    await tester.pumpAndSettle();

    expect(gateway.calls, ['read p1', 'configure p1']);
    expect(gateway.sent!.mentorsPerMentee, 2);
    expect(gateway.sent!.allowOtherCourses, isTrue);
    expect(find.text('Configuração salva.'), findsOneWidget);
    expect(
      find.textContaining('O limite de padrinhos por calouro era 3'),
      findsOneWidget,
    );
  });

  testWidgets('recusa valor inválido sem chamar o servidor', (tester) async {
    final gateway = _Gateway(_program(_config()));
    await _pump(tester, gateway);

    await tester.enterText(_field('Padrinhos por calouro'), '0');
    await tester.enterText(_field('Nome do programa'), '  ');
    await tester.tap(find.text('Salvar configuração'));
    await tester.pumpAndSettle();

    expect(gateway.calls, ['read p1']);
    expect(
      find.text('Informe um número inteiro maior ou igual a 1.'),
      findsOneWidget,
    );
    expect(find.text('Informe o nome do programa.'), findsOneWidget);
  });

  testWidgets('apresenta a recusa por falta de permissão e mantém os valores', (
    tester,
  ) async {
    final gateway = _Gateway(_program(_config()));
    await _pump(tester, gateway);
    gateway.failure = const ProgramConfigurationFailure(
      ProgramConfigurationFailureReason.forbidden,
    );

    await tester.enterText(_field('Padrinhos por calouro'), '5');
    await tester.tap(find.text('Salvar configuração'));
    await tester.pumpAndSettle();

    expect(find.textContaining('"Gerenciar o apadrinhamento"'), findsOneWidget);
    expect(find.text('5'), findsOneWidget);
  });

  testWidgets('falha de carregamento permite tentar novamente', (tester) async {
    final gateway = _Gateway(_program(_config()))
      ..failure = const ProgramConfigurationFailure(
        ProgramConfigurationFailureReason.unavailable,
      );
    await _pump(tester, gateway);

    expect(find.textContaining('Não foi possível falar'), findsOneWidget);

    gateway.failure = null;
    await tester.tap(find.text('Tentar novamente'));
    await tester.pumpAndSettle();

    expect(find.text('Apadrinhamento 2026'), findsOneWidget);
    expect(gateway.calls, ['read p1', 'read p1']);
  });

  testWidgets('abre e encerra o programa com confirmação', (tester) async {
    final gateway = _Gateway(_program(_config()));
    await _pump(tester, gateway);

    expect(find.text('Encerrar programa'), findsNothing);
    await tester.tap(find.text('Abrir programa'));
    await tester.pumpAndSettle();
    expect(find.text('Aberto'), findsOneWidget);
    expect(find.text('Abrir programa'), findsNothing);

    await tester.tap(find.text('Encerrar programa'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Cancelar'));
    await tester.pumpAndSettle();
    expect(gateway.calls, isNot(contains('close p1')));

    await tester.tap(find.text('Encerrar programa'));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Encerrar'));
    await tester.pumpAndSettle();

    expect(gateway.calls.last, 'close p1');
    expect(find.text('Encerrado'), findsOneWidget);
    expect(
      tester
          .widget<FilledButton>(
            find.widgetWithText(FilledButton, 'Salvar configuração'),
          )
          .onPressed,
      isNull,
    );
  });

  testWidgets('sem programa, cria um rascunho para o CA', (tester) async {
    final gateway = _Gateway(_program(_config()));
    await _pump(tester, gateway, programId: null, caId: 'c1');

    expect(gateway.calls, isEmpty);
    await tester.enterText(_field('Nome do programa'), 'Novo programa');
    await tester.tap(find.text('Criar programa'));
    await tester.pumpAndSettle();

    expect(gateway.calls, ['create c1']);
    expect(gateway.sent!.name, 'Novo programa');
    expect(gateway.sent!.mentorsPerMentee, 1);
    expect(find.text('Programa criado em rascunho.'), findsOneWidget);
    expect(find.text('Salvar configuração'), findsOneWidget);
  });

  testWidgets('sem programa nem CA informa a ausência', (tester) async {
    await _pump(tester, _Gateway(_program(_config())), programId: null);

    expect(find.text('Nenhum programa de apadrinhamento.'), findsOneWidget);
  });
}
