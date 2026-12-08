/// Testes da tela de gerenciamento de participantes do apadrinhamento (§ 9.1).
library;

import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:capp/src/modules/mentorship/mentorship_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

ParticipantSummary _summary(
  String id,
  String name, {
  ParticipantRole role = ParticipantRole.calouro,
  ParticipantStatus status = ParticipantStatus.active,
}) => ParticipantSummary(
  participant: MentorshipParticipant(
    id: id,
    programId: 'p1',
    userId: 'u-$id',
    role: role,
    status: status,
    includeOtherCoursesInQuiz: false,
    joinedAt: DateTime(2026, 3, 5),
    leftAt: status == ParticipantStatus.inactive ? DateTime(2026, 4, 1) : null,
  ),
  displayName: name,
  courseName: 'Engenharia',
);

final class _Gateway implements ParticipationGateway {
  @override
  Future<List<OpenProgram>> programHistory(String caId) async => [];

  final participants = <ParticipantSummary>[
    _summary('a', 'Ana'),
    _summary('b', 'Bruno', role: ParticipantRole.veterano),
    _summary('c', 'Carla', status: ParticipantStatus.inactive),
  ];
  ParticipationFailure? failure;
  final calls = <String>[];

  @override
  Future<List<ParticipantSummary>> listParticipants(
    String programId, {
    ParticipantRole? role,
    ParticipantStatus? status,
  }) async {
    calls.add('list ${role?.wireName} ${status?.wireName}');
    if (failure case final error?) throw error;
    return [
      for (final summary in participants)
        if ((role == null || summary.participant.role == role) &&
            (status == null || summary.participant.status == status))
          summary,
    ];
  }

  @override
  Future<MentorshipParticipant> removeParticipant(
    String programId,
    String participantId,
  ) async {
    calls.add('remove $participantId');
    if (failure case final error?) throw error;
    final index = participants.indexWhere(
      (summary) => summary.participant.id == participantId,
    );
    final old = participants[index];
    participants[index] = _summary(
      participantId,
      old.displayName,
      role: old.participant.role,
      status: ParticipantStatus.inactive,
    );
    return participants[index].participant;
  }

  @override
  Future<List<OpenProgram>> listOpenPrograms(String caId) =>
      throw UnimplementedError();

  @override
  Future<MentorshipParticipant> enroll(
    String programId,
    ParticipantRole role,
  ) => throw UnimplementedError();

  @override
  Future<MentorshipParticipant> readOwn(String programId) =>
      throw UnimplementedError();

  @override
  Future<MentorshipParticipant> leave(String programId) =>
      throw UnimplementedError();
}

Future<void> _pump(WidgetTester tester, _Gateway gateway) async {
  await tester.pumpWidget(
    MaterialApp(
      home: Scaffold(
        body: ParticipantsManagementPage(
          service: ParticipationService(gateway),
          programId: 'p1',
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('lista os participantes e só permite remover os ativos', (
    tester,
  ) async {
    await _pump(tester, _Gateway());

    expect(find.text('Ana'), findsOneWidget);
    expect(find.text('Bruno'), findsOneWidget);
    expect(find.text('Carla'), findsOneWidget);
    expect(find.byKey(const Key('remove-a')), findsOneWidget);
    expect(find.byKey(const Key('remove-c')), findsNothing);
  });

  testWidgets('filtros por papel e situação reconsultam o servidor', (
    tester,
  ) async {
    final gateway = _Gateway();
    await _pump(tester, gateway);

    await tester.tap(find.byKey(const Key('filter-role-veterano')));
    await tester.pumpAndSettle();
    expect(gateway.calls.last, 'list veterano null');
    expect(find.text('Bruno'), findsOneWidget);
    expect(find.text('Ana'), findsNothing);

    await tester.tap(find.byKey(const Key('filter-status-inactive')));
    await tester.pumpAndSettle();
    expect(gateway.calls.last, 'list veterano inactive');
    expect(find.text('Nenhum participante encontrado.'), findsOneWidget);
  });

  testWidgets('remove depois de confirmar e recarrega a lista', (tester) async {
    final gateway = _Gateway();
    await _pump(tester, gateway);

    await tester.tap(find.byKey(const Key('remove-a')));
    await tester.pumpAndSettle();
    expect(gateway.calls, isNot(contains('remove a')));

    await tester.tap(find.byKey(const Key('confirm-remove')));
    await tester.pumpAndSettle();

    expect(gateway.calls, contains('remove a'));
    expect(find.byKey(const Key('participants-success')), findsOneWidget);
    expect(find.byKey(const Key('remove-a')), findsNothing);
  });

  testWidgets('cancelar a confirmação não remove', (tester) async {
    final gateway = _Gateway();
    await _pump(tester, gateway);

    await tester.tap(find.byKey(const Key('remove-a')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Cancelar'));
    await tester.pumpAndSettle();

    expect(gateway.calls.where((call) => call.startsWith('remove')), isEmpty);
  });

  testWidgets('sem permissão a listagem mostra o motivo', (tester) async {
    final gateway = _Gateway()
      ..failure = const ParticipationFailure(
        ParticipationFailureReason.forbidden,
      );
    await _pump(tester, gateway);

    expect(find.textContaining('Gerenciar o apadrinhamento'), findsOneWidget);
    expect(find.text('Tentar novamente'), findsOneWidget);
  });
}
