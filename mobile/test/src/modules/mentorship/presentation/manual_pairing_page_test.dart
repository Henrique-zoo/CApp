/// Testes da tela de pareamento manual do apadrinhamento (§ 9.2).
library;

import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:capp/src/modules/mentorship/mentorship_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

ParticipantSummary _participant(
  String id,
  String name,
  ParticipantRole role, {
  String course = 'Engenharia',
}) => ParticipantSummary(
  participant: MentorshipParticipant(
    id: id,
    programId: 'p1',
    userId: 'u-$id',
    role: role,
    status: ParticipantStatus.active,
    includeOtherCoursesInQuiz: false,
    joinedAt: DateTime(2026, 3, 5),
    leftAt: null,
  ),
  displayName: name,
  courseName: course,
);

PairingSummary _pairing(String id, String mentorName, String menteeName) =>
    PairingSummary(
      pairing: MentorshipPairing(
        id: id,
        programId: 'p1',
        mentorId: 'm',
        menteeId: 'c',
        suggestionId: null,
        confirmedById: 'u-gestor',
        status: PairingStatus.active,
        startsAt: DateTime(2026, 4, 2),
        endsAt: null,
      ),
      mentorDisplayName: mentorName,
      mentorCourseName: 'Engenharia',
      menteeDisplayName: menteeName,
      menteeCourseName: 'Direito',
    );

final class _ParticipationGateway implements ParticipationGateway {
  @override
  Future<List<OpenProgram>> programHistory(String caId) async => [];

  final participants = <ParticipantSummary>[
    _participant('v1', 'Bruno', ParticipantRole.veterano),
    _participant('v2', 'Vera', ParticipantRole.veterano),
    _participant('c1', 'Ana', ParticipantRole.calouro, course: 'Direito'),
  ];
  ParticipationFailure? failure;
  final calls = <String>[];

  @override
  Future<List<ParticipantSummary>> listParticipants(
    String programId, {
    ParticipantRole? role,
    ParticipantStatus? status,
  }) async {
    calls.add('${role?.wireName} ${status?.wireName}');
    if (failure case final error?) throw error;
    return [
      for (final summary in participants)
        if (summary.participant.role == role) summary,
    ];
  }

  @override
  dynamic noSuchMethod(Invocation invocation) =>
      throw UnimplementedError('${invocation.memberName}');
}

final class _PairingGateway implements PairingGateway {
  final pairings = <PairingSummary>[];
  PairingFailure? assignFailure;
  PairingFailure? listFailure;
  final assigned = <(String, String)>[];
  final listStatuses = <PairingStatus?>[];

  @override
  Future<MentorshipPairing> assign(
    String programId, {
    required String mentorId,
    required String menteeId,
  }) async {
    if (assignFailure case final error?) throw error;
    assigned.add((mentorId, menteeId));
    final summary = _pairing('x${assigned.length}', 'Bruno', 'Ana');
    pairings.add(summary);
    return summary.pairing;
  }

  @override
  Future<List<PairingSummary>> list(
    String programId, {
    PairingStatus? status,
  }) async {
    listStatuses.add(status);
    if (listFailure case final error?) throw error;
    return List.of(pairings);
  }
}

void main() {
  late _ParticipationGateway participation;
  late _PairingGateway pairing;

  setUp(() {
    participation = _ParticipationGateway();
    pairing = _PairingGateway();
  });

  Future<void> pump(WidgetTester tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: ManualPairingPage(
            pairing: PairingService(pairing),
            participation: ParticipationService(participation),
            programId: 'p1',
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  Future<void> select(
    WidgetTester tester, {
    String? mentor,
    String? mentee,
  }) async {
    if (mentor != null) {
      await tester.tap(find.byKey(Key('mentor-option-$mentor')));
      await tester.pump();
    }
    if (mentee != null) {
      await tester.tap(find.byKey(Key('mentee-option-$mentee')));
      await tester.pump();
    }
  }

  Future<void> confirm(WidgetTester tester) async {
    await tester.ensureVisible(find.byKey(const Key('confirm-pairing')));
    await tester.tap(find.byKey(const Key('confirm-pairing')));
    await tester.pumpAndSettle();
  }

  testWidgets('lista veteranos e calouros ativos e os pares vigentes', (
    tester,
  ) async {
    pairing.pairings.add(_pairing('p', 'Vera', 'Caio'));
    await pump(tester);

    expect(participation.calls, ['veterano active', 'calouro active']);
    expect(pairing.listStatuses, [PairingStatus.active]);
    expect(find.text('Bruno'), findsOneWidget);
    expect(find.text('Vera'), findsAtLeastNWidgets(1));
    expect(find.text('Ana'), findsOneWidget);
    expect(find.text('Vera → Caio'), findsOneWidget);
  });

  testWidgets('sem pares vigentes mostra o estado vazio', (tester) async {
    await pump(tester);

    expect(find.byKey(const Key('pairings-empty')), findsOneWidget);
  });

  testWidgets('sugere um veterano do mesmo curso e aguarda confirmação', (
    tester,
  ) async {
    participation.participants.add(
      _participant('v3', 'Joana', ParticipantRole.veterano, course: 'Direito'),
    );
    await pump(tester);
    await select(tester, mentee: 'c1');
    final suggest = find.text('Sugerir padrinho do mesmo curso');
    await tester.scrollUntilVisible(suggest, 200);
    await tester.tap(suggest);
    await tester.pumpAndSettle();
    expect(
      find.text('Sugestão: Joana. Confira e confirme o par.'),
      findsOneWidget,
    );
    expect(pairing.assigned, isEmpty);
    await confirm(tester);
    expect(pairing.assigned, [('v3', 'c1')]);
  });

  testWidgets('confirmar o par chama o servidor e recarrega a listagem', (
    tester,
  ) async {
    await pump(tester);
    await select(tester, mentor: 'v1', mentee: 'c1');
    await confirm(tester);

    expect(pairing.assigned, [('v1', 'c1')]);
    expect(pairing.listStatuses.length, 2);
    expect(find.byKey(const Key('pairing-success')), findsOneWidget);
    expect(find.byKey(const Key('pairing-error')), findsNothing);
    expect(find.text('Bruno → Ana'), findsOneWidget);
    expect(find.byKey(const Key('pairings-empty')), findsNothing);
  });

  testWidgets('seleção incompleta é recusada sem chamar o servidor', (
    tester,
  ) async {
    await pump(tester);
    await select(tester, mentor: 'v1');
    await confirm(tester);

    expect(pairing.assigned, isEmpty);
    expect(
      find.text('Escolha um padrinho e um afilhado antes de confirmar o par.'),
      findsOneWidget,
    );
    expect(find.byKey(const Key('pairing-success')), findsNothing);
  });

  testWidgets('sem escolher ninguém também recusa a seleção incompleta', (
    tester,
  ) async {
    await pump(tester);
    await confirm(tester);

    expect(pairing.assigned, isEmpty);
    expect(find.byKey(const Key('pairing-error')), findsOneWidget);
  });

  final refusals = <String, (PairingFailure, String)>{
    'par repetido': (
      const PairingFailure(
        PairingFailureReason.pairingConflict,
        refusal: PairingRefusal.alreadyPaired,
      ),
      'Este padrinho e este afilhado já têm um vínculo vigente.',
    ),
    'capacidade esgotada': (
      const PairingFailure(
        PairingFailureReason.pairingConflict,
        refusal: PairingRefusal.mentorCapacityReached,
      ),
      'O afilhado já tem o número máximo de padrinhos do programa.',
    ),
    'programa fora de operação': (
      const PairingFailure(
        PairingFailureReason.pairingConflict,
        refusal: PairingRefusal.programNotAcceptingPairings,
      ),
      'O programa não está aberto para formar pares no momento.',
    ),
    'participante inativo': (
      const PairingFailure(
        PairingFailureReason.pairingConflict,
        refusal: PairingRefusal.inactiveParticipant,
      ),
      'Um dos participantes saiu do programa e não pode ser pareado.',
    ),
    'papéis trocados': (
      const PairingFailure(
        PairingFailureReason.invalidPairing,
        refusal: PairingRefusal.roleMismatch,
      ),
      'O padrinho deve ser um veterano e o afilhado, um calouro.',
    ),
    'mesmo participante': (
      const PairingFailure(
        PairingFailureReason.invalidPairing,
        refusal: PairingRefusal.sameParticipant,
      ),
      'O padrinho e o afilhado precisam ser pessoas diferentes.',
    ),
    'conflito sem regra': (
      const PairingFailure(PairingFailureReason.pairingConflict),
      'O estado atual do programa ou dos participantes impede este '
          'pareamento.',
    ),
    'participante fora do programa': (
      const PairingFailure(PairingFailureReason.participantNotFound),
      'Um dos participantes escolhidos não está inscrito neste programa.',
    ),
    'sem permissão': (
      const PairingFailure(PairingFailureReason.forbidden),
      'Você não tem a permissão "Gerenciar o apadrinhamento" neste CA.',
    ),
    'sem rede': (
      const PairingFailure(PairingFailureReason.unavailable),
      'Não foi possível falar com o servidor. Tente novamente.',
    ),
  };

  for (final MapEntry(key: name, value: (failure, message))
      in refusals.entries) {
    testWidgets('recusa por $name mostra a mensagem em português', (
      tester,
    ) async {
      pairing.assignFailure = failure;
      await pump(tester);
      await select(tester, mentor: 'v1', mentee: 'c1');
      await confirm(tester);

      expect(find.text(message), findsOneWidget);
      expect(find.byKey(const Key('pairing-success')), findsNothing);
      expect(pairing.pairings, isEmpty);
    });
  }

  testWidgets('falha ao listar mostra o motivo e permite tentar de novo', (
    tester,
  ) async {
    pairing.listFailure = const PairingFailure(PairingFailureReason.forbidden);
    await pump(tester);

    expect(find.byKey(const Key('pairing-load-error')), findsOneWidget);
    expect(find.byKey(const Key('confirm-pairing')), findsNothing);

    pairing.listFailure = null;
    await tester.tap(find.text('Tentar novamente'));
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('pairing-load-error')), findsNothing);
    expect(find.byKey(const Key('confirm-pairing')), findsOneWidget);
  });

  testWidgets('falha ao listar participantes mostra o motivo', (tester) async {
    participation.failure = const ParticipationFailure(
      ParticipationFailureReason.forbidden,
    );
    await pump(tester);

    expect(find.byKey(const Key('pairing-load-error')), findsOneWidget);
    expect(find.textContaining('Gerenciar o apadrinhamento'), findsOneWidget);
  });

  testWidgets('sem veteranos nem calouros orienta a gestão', (tester) async {
    participation.participants.clear();
    await pump(tester);

    expect(find.text('Nenhum veterano ativo no programa.'), findsOneWidget);
    expect(find.text('Nenhum calouro ativo no programa.'), findsOneWidget);
  });
}
