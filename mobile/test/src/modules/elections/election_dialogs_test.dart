import 'package:capp/src/modules/elections/application/election_authority.dart';
import 'package:capp/src/modules/elections/elections_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:uuid/uuid.dart';

void main() {
  testWidgets('confirmar o hash preserva o campo durante a saída', (
    tester,
  ) async {
    final hash = List.filled(64, 'a').join();
    String? confirmed;

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: Builder(
            builder: (context) => FilledButton(
              onPressed: () async {
                confirmed = await showManifestReferenceDialog(context);
              },
              child: const Text('Informar hash'),
            ),
          ),
        ),
      ),
    );
    await tester.tap(find.text('Informar hash'));
    await tester.pumpAndSettle();

    await tester.enterText(find.byType(TextField), '  $hash  ');
    await tester.pumpAndSettle();
    await tester.tap(find.text('Confirmar'));
    await _finishDialogExit(tester);

    expect(confirmed, hash);
    expect(find.byType(AlertDialog), findsNothing);
  });

  testWidgets('a comissão cancela com o motivo após fechar o diálogo', (
    tester,
  ) async {
    final session = _CommissionSession();
    await _openAuthorityPage(tester, session);
    await tester.tap(find.text('Cancelar eleição'));
    await tester.pumpAndSettle();

    await tester.enterText(
      find.byType(TextField),
      '  Adiamento da assembleia  ',
    );
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Cancelar eleição'));
    await _finishDialogExit(tester);

    expect(session.cancellationReason, 'Adiamento da assembleia');
    expect(find.text('Eleição cancelada.'), findsWidgets);
  });

  testWidgets('voltar do diálogo de período descarta o formulário', (
    tester,
  ) async {
    final session = _CommissionSession();
    await _openAuthorityPage(tester, session);
    await tester.tap(find.text('Alterar período'));
    await tester.pumpAndSettle();

    await tester.enterText(find.byType(TextField), 'Mudança de horário');
    await tester.pumpAndSettle();
    await tester.tap(find.text('Voltar'));
    await _finishDialogExit(tester);

    expect(session.rescheduleCalls, 0);
    expect(find.byType(AlertDialog), findsNothing);
    expect(find.text('Representante da comissão'), findsOneWidget);
  });
}

Future<void> _openAuthorityPage(
  WidgetTester tester,
  AuthoritySession session,
) async {
  await tester.pumpWidget(
    MaterialApp(home: ElectionAuthorityPage(session: session)),
  );
  await tester.pumpAndSettle();
}

Future<void> _finishDialogExit(WidgetTester tester) async {
  await tester.pump();
  // O teclado pode alterar os insets enquanto o diálogo termina de sair.
  tester.view.viewInsets = const FakeViewPadding(bottom: 56);
  addTearDown(tester.view.resetViewInsets);
  await tester.pump(const Duration(milliseconds: 30));
  await tester.pumpAndSettle();
  expect(tester.takeException(), isNull);
}

class _CommissionSession implements AuthoritySession {
  final _startsAt = DateTime.now().add(const Duration(hours: 1));
  String? cancellationReason;
  int rescheduleCalls = 0;

  @override
  Future<AuthorityAssignment> inspect() async => AuthorityAssignment(
    id: UuidValue.withFormatValidation('86e799a1-c971-4bdf-8c5f-813c5ce21d6f'),
    isCommission: true,
    slate: null,
    registered: true,
    startsAt: _startsAt,
    endsAt: _startsAt.add(const Duration(hours: 1)),
    cancelled: cancellationReason != null,
    manifestHash: null,
  );

  @override
  Future<AuthorityAssignment> cancel(String reason) {
    cancellationReason = reason;
    return inspect();
  }

  @override
  Future<AuthorityAssignment> reschedule({
    required DateTime startsAt,
    required DateTime endsAt,
    required String reason,
  }) {
    rescheduleCalls++;
    return inspect();
  }

  @override
  Future<AuthorityAssignment> register() => throw UnimplementedError();

  @override
  Future<AuthorityAssignment> publish() => throw UnimplementedError();

  @override
  Future<void> observeCheckpoint(String trustedManifestHash) =>
      throw UnimplementedError();

  @override
  Future<void> contribute(String trustedManifestHash) =>
      throw UnimplementedError();
}
