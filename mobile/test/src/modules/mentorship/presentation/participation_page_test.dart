/// Testes da tela de inscrição do estudante no apadrinhamento (§ 9.1).
///
/// Usam um gateway controlado, sem rede, para verificar o que a tela envia, a
/// confirmação do papel e como apresenta as recusas tipadas.
library;

import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:capp/src/modules/mentorship/mentorship_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

final _joined = DateTime(2026, 3, 5);

final _program = OpenProgram(
  id: 'p1',
  caId: 'c1',
  name: 'Apadrinhamento 2026',
  mentorsPerMentee: 2,
  allowOtherCourses: false,
  startsAt: DateTime(2026, 3, 1),
  endsAt: null,
);

MentorshipParticipant _participant({
  ParticipantRole role = ParticipantRole.calouro,
  ParticipantStatus status = ParticipantStatus.active,
  DateTime? leftAt,
}) => MentorshipParticipant(
  id: 'part1',
  programId: 'p1',
  userId: 'u1',
  role: role,
  status: status,
  includeOtherCoursesInQuiz: false,
  joinedAt: _joined,
  leftAt: leftAt,
);

final class _Gateway implements ParticipationGateway {
  @override
  Future<List<OpenProgram>> programHistory(String caId) async => [];

  List<OpenProgram> programs = [_program];
  MentorshipParticipant? own;
  ParticipationFailure? listFailure;
  ParticipationFailure? enrollFailure;
  final calls = <String>[];

  @override
  Future<List<OpenProgram>> listOpenPrograms(String caId) async {
    calls.add('open $caId');
    if (listFailure case final failure?) throw failure;
    return programs;
  }

  @override
  Future<MentorshipParticipant> readOwn(String programId) async {
    calls.add('own $programId');
    return own ??
        (throw const ParticipationFailure(
          ParticipationFailureReason.notEnrolled,
        ));
  }

  @override
  Future<MentorshipParticipant> enroll(
    String programId,
    ParticipantRole role,
  ) async {
    calls.add('enroll $programId ${role.wireName}');
    if (enrollFailure case final failure?) throw failure;
    return own = _participant(role: role);
  }

  @override
  Future<MentorshipParticipant> leave(String programId) async {
    calls.add('leave $programId');
    return own = _participant(
      role: own!.role,
      status: ParticipantStatus.inactive,
      leftAt: DateTime(2026, 4, 1),
    );
  }

  @override
  Future<List<ParticipantSummary>> listParticipants(
    String programId, {
    ParticipantRole? role,
    ParticipantStatus? status,
  }) => throw UnimplementedError();

  @override
  Future<MentorshipParticipant> removeParticipant(
    String programId,
    String participantId,
  ) => throw UnimplementedError();
}

Future<void> _pump(WidgetTester tester, _Gateway gateway) async {
  await tester.pumpWidget(
    MaterialApp(
      home: Scaffold(
        body: ParticipationPage(
          service: ParticipationService(gateway),
          caId: 'c1',
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('sem papel escolhido a inscrição fica desativada', (
    tester,
  ) async {
    final gateway = _Gateway();
    await _pump(tester, gateway);

    expect(find.text('Apadrinhamento 2026'), findsOneWidget);
    final button = tester.widget<FilledButton>(
      find.byKey(const Key('enroll-p1')),
    );
    expect(button.onPressed, isNull);
  });

  testWidgets('inscreve com o papel escolhido depois de confirmar', (
    tester,
  ) async {
    final gateway = _Gateway();
    await _pump(tester, gateway);

    await tester.tap(find.text('Veterano'));
    await tester.pump();
    await tester.tap(find.byKey(const Key('enroll-p1')));
    await tester.pumpAndSettle();

    expect(find.textContaining('não pode ser alterado'), findsWidgets);
    expect(gateway.calls, isNot(contains('enroll p1 veterano')));

    await tester.tap(find.byKey(const Key('confirm-action')));
    await tester.pumpAndSettle();

    expect(gateway.calls, contains('enroll p1 veterano'));
    expect(find.text('Papel: Veterano'), findsOneWidget);
    expect(find.text('Entrada: 05/03/2026'), findsOneWidget);
    expect(find.byKey(const Key('leave-p1')), findsOneWidget);
  });

  testWidgets('cancelar a confirmação não inscreve', (tester) async {
    final gateway = _Gateway();
    await _pump(tester, gateway);

    await tester.tap(find.text('Calouro'));
    await tester.pump();
    await tester.tap(find.byKey(const Key('enroll-p1')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Cancelar'));
    await tester.pumpAndSettle();

    expect(gateway.calls.where((call) => call.startsWith('enroll')), isEmpty);
    expect(find.byKey(const Key('enroll-p1')), findsOneWidget);
  });

  testWidgets('curso fora do alcance mostra o motivo e mantém o formulário', (
    tester,
  ) async {
    final gateway = _Gateway()
      ..enrollFailure = const ParticipationFailure(
        ParticipationFailureReason.courseNotAllowed,
      );
    await _pump(tester, gateway);

    await tester.tap(find.text('Veterano'));
    await tester.pump();
    await tester.tap(find.byKey(const Key('enroll-p1')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('confirm-action')));
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('participation-error')), findsOneWidget);
    expect(find.textContaining('cursos representados'), findsWidgets);
    expect(find.byKey(const Key('enroll-p1')), findsOneWidget);
  });

  testWidgets('sair do programa pede confirmação e mostra o histórico', (
    tester,
  ) async {
    final gateway = _Gateway()..own = _participant();
    await _pump(tester, gateway);

    await tester.tap(find.byKey(const Key('leave-p1')));
    await tester.pumpAndSettle();
    expect(gateway.calls, isNot(contains('leave p1')));

    await tester.tap(find.byKey(const Key('confirm-action')));
    await tester.pumpAndSettle();

    expect(gateway.calls, contains('leave p1'));
    expect(find.text('Saída: 01/04/2026'), findsOneWidget);
    expect(find.byKey(const Key('leave-p1')), findsNothing);
    expect(find.byKey(const Key('enroll-p1')), findsNothing);
  });

  testWidgets('sem verificação estudantil a lista falha com orientação', (
    tester,
  ) async {
    final gateway = _Gateway()
      ..listFailure = const ParticipationFailure(
        ParticipationFailureReason.notEligible,
      );
    await _pump(tester, gateway);

    expect(find.textContaining('verificação estudantil'), findsOneWidget);

    gateway.listFailure = null;
    await tester.tap(find.text('Tentar novamente'));
    await tester.pumpAndSettle();

    expect(find.text('Apadrinhamento 2026'), findsOneWidget);
  });

  testWidgets('sem programas abertos informa a ausência', (tester) async {
    final gateway = _Gateway()..programs = const [];
    await _pump(tester, gateway);

    expect(find.textContaining('Nenhum programa aberto'), findsOneWidget);
  });
}
