import 'package:capp/src/infrastructure/backend/ca/academic_center_mandates_api.dart';
import 'package:capp/src/modules/ca/application/mandate_management.dart';
import 'package:capp/src/modules/ca/ca_widgets.dart';
import 'package:capp/src/modules/ca/infrastructure/backend_mandate_management.dart';
import 'package:capp/src/modules/ca/presentation/successor_mandate_page.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:uuid/uuid.dart';

import '../../../support/http_fakes.dart';

void main() {
  testWidgets('gestão sucessora aceita digitação e seleção de datas', (
    tester,
  ) async {
    SuccessorMandate? successor;
    await tester.pumpWidget(
      MaterialApp(
        locale: const Locale('pt', 'BR'),
        supportedLocales: const [Locale('pt', 'BR')],
        localizationsDelegates: GlobalMaterialLocalizations.delegates,
        home: Builder(
          builder: (context) => Scaffold(
            body: TextButton(
              onPressed: () async {
                successor = await Navigator.of(context).push<SuccessorMandate>(
                  MaterialPageRoute(
                    builder: (_) => SuccessorMandatePage(
                      roles: const [],
                      findMembers: (_) async => [],
                    ),
                  ),
                );
              },
              child: const Text('Nova gestão'),
            ),
          ),
        ),
      ),
    );
    await tester.tap(find.text('Nova gestão'));
    await tester.pumpAndSettle();

    final year = DateTime.now().year;
    final start = find.widgetWithText(TextFormField, 'Início do mandato');
    final end = find.widgetWithText(TextFormField, 'Fim do mandato');
    await tester.enterText(start, '0501$year');
    await tester.enterText(end, '0401$year');
    expect(find.text('05/01/$year'), findsOneWidget);

    final submit = find.text('Revisar nova gestão');
    await tester.tap(submit);
    await tester.pumpAndSettle();
    expect(
      find.text('O fim do mandato deve ser posterior ao início.'),
      findsOneWidget,
    );

    await tester.tap(
      find.descendant(
        of: end,
        matching: find.byTooltip('Selecionar data no calendário'),
      ),
    );
    await tester.pumpAndSettle();
    final picker = find.byType(DatePickerDialog);
    expect(picker, findsOneWidget);
    await tester.tap(find.descendant(of: picker, matching: find.text('20')));
    final labels = MaterialLocalizations.of(tester.element(picker));
    await tester.tap(find.text(labels.okButtonLabel));
    await tester.pumpAndSettle();
    expect(find.text('20/01/$year'), findsOneWidget);

    await tester.tap(submit);
    await tester.pumpAndSettle();
    expect(successor?.startDate, '$year-01-05');
    expect(successor?.endDate, '$year-01-20');
  });

  testWidgets('vincula e desvincula integrante no mandato vigente', (
    tester,
  ) async {
    const center = UuidValue.raw('11111111-1111-4111-8111-111111111111');
    const member = UuidValue.raw('22222222-2222-4222-8222-222222222222');
    const mandate = '33333333-3333-4333-8333-333333333333';
    const role = '44444444-4444-4444-8444-444444444444';
    const assignment = '55555555-5555-4555-8555-555555555555';
    final root = '/academic-centers/${center.uuid}/mandates';
    var linked = false;
    var changes = 0;

    final dio = createTestDio(
      FakeHttpAdapter((options) {
        expect(options.extra['firebaseAuth'], isTrue);
        expect(options.extra['firebaseAppCheck'], isTrue);
        if (options.path == '$root/management-options') {
          return jsonTestResponse({
            'canManage': true,
            'canTransition': true,
            'roles': [
              {
                'id': role,
                'name': 'Secretaria',
                'required': false,
                'maxMembers': 1,
              },
            ],
          });
        }
        if (options.path == '$root/current') {
          return jsonTestResponse({
            'id': mandate,
            'title': 'Gestão Ada',
            'members': [
              if (linked)
                {
                  'id': assignment,
                  'userId': member.uuid,
                  'name': 'Beatriz',
                  'role': 'Secretaria',
                  'isActive': true,
                },
            ],
          });
        }
        if (options.method == 'POST' &&
            options.path == '$root/$mandate/members') {
          expect(options.data, {
            'name': 'Beatriz',
            'role': 'Secretaria',
            'userId': member.uuid,
          });
          linked = true;
          return jsonTestResponse({}, status: 201);
        }
        if (options.method == 'POST' &&
            options.path == '$root/$mandate/members/$assignment/disaffiliate') {
          linked = false;
          return jsonTestResponse({});
        }
        throw StateError('Rota inesperada ${options.path}');
      }),
    );
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: MandateManagementPage(
            center: center,
            gateway: BackendMandateManagement(AcademicCenterMandatesApi(dio)),
            findMembers: (_) async => [(id: member, nickname: 'Beatriz')],
            onChanged: () async {
              changes++;
            },
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('Vincular integrante'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Secretaria'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'Be');
    await tester.tap(find.byTooltip('Buscar integrantes'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Beatriz'));
    await tester.pumpAndSettle();
    expect(find.text('Beatriz'), findsOneWidget);
    await tester.tap(find.byTooltip('Desvincular Beatriz'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Desvincular'));
    await tester.pumpAndSettle();
    expect(find.text('Beatriz'), findsNothing);
    expect(changes, 2);
  });
}
