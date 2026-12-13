import 'package:capp/src/modules/elections/elections.dart';
import 'package:capp/src/modules/elections/elections_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:uuid/uuid.dart';

void main() {
  testWidgets('estudante preenche o cargo e inscreve sua chapa', (
    tester,
  ) async {
    const applicant = (
      id: UuidValue.raw('00000000-0000-4000-8000-000000000001'),
      nickname: 'Estudante',
    );
    const role = UuidValue.raw('00000000-0000-4000-8000-000000000002');
    const slate = UuidValue.raw('00000000-0000-4000-8000-000000000003');
    SlateDraft? draft;

    await tester.pumpWidget(
      MaterialApp(
        home: ElectionSlatesPage(
          load: () async => (
            registrationEndsAt: DateTime(2099),
            canRegister: draft == null,
            roles: [
              (id: role, name: 'Presidente', required: true, maxMembers: 1),
            ],
            slates: [
              if (draft case final submitted?)
                (id: slate, name: submitted.name, representative: true),
            ],
          ),
          register: (submission) async {
            draft = submission;
          },
          applicant: applicant,
          pickCandidate: (_, _) async => null,
          openAuthority: (_) {},
        ),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.text('Inscrever chapa'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'Aurora');
    await tester.tap(find.text('Confirmar inscrição'));
    await tester.pumpAndSettle();
    expect(find.text('Preencha os cargos obrigatórios.'), findsOneWidget);
    expect(draft, isNull);

    await tester.tap(find.text('Incluir minha conta'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Confirmar inscrição'));
    await tester.pumpAndSettle();

    expect(draft?.name, 'Aurora');
    expect(draft?.members, [(role: role, account: applicant.id)]);
    expect(find.text('Aurora'), findsOneWidget);
    expect(find.text('Chave da chapa'), findsOneWidget);
    expect(find.text('Inscrever chapa'), findsNothing);
  });
}
