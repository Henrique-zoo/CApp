/// Navegação global por CA através do cabeçalho da sessão autenticada.
library;

import 'package:capp/src/app/academic_center_workspace.dart';
import 'package:capp/src/app/app.dart';
import 'package:capp/src/modules/identity/identity_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:uuid/uuid.dart';

import '../../support/account_identity_fakes.dart';

void main() {
  testWidgets(
    'abre no favorito, pesquisa em tela inteira e restaura por conta',
    (tester) async {
      final h = AccountIdentityHarness(student: true);
      final readiness = BackendReadinessController(checkReadiness: () async {});
      const second = UuidValue.raw('00000000-0000-0000-0000-000000000031');
      final favorite = h.gateway.academicCenters.single;
      h.gateway.user = testInternalUser(favoriteAcademicCenterId: favorite.id);
      h.gateway.academicCenters.add((
        id: second,
        name: 'Centro de Computação',
        acronym: 'CACC',
        representsCourse: false,
        courses: const <String>[],
        permissions: const <String>{},
      ));

      Widget app() => CApp(
        sessionController: h.controller,
        backendReadinessController: readiness,
        workspaceBuilder: (state, onSignOut, accountPicker) =>
            AcademicCenterWorkspace(
              key: ValueKey(state.firebaseUid),
              state: state,
              controller: h.controller,
              builder: (center, action, restoring, selectCreatedCenter, _) =>
                  MainPage(
                    state: state,
                    onSignOut: onSignOut,
                    academicCenterAction: action,
                    accountAction: accountPicker,
                    hasActiveAcademicCenter: center != null,
                    home: Text('Atividades de ${center?.id.uuid}'),
                    newsHome: Text('Notícias de ${center?.id.uuid}'),
                    academicCenterHome: Text(
                      'Informações de ${center?.id.uuid}',
                    ),
                    eventsHomeBuilder: (_, _) =>
                        Text('Eventos de ${center?.id.uuid}'),
                  ),
            ),
      );

      try {
        h.controller.start();
        await tester.pumpWidget(app());
        await tester.pumpAndSettle();

        expect(find.text('CAT'), findsOneWidget);
        expect(find.text('Atividades de ${favorite.id.uuid}'), findsOneWidget);

        final header = find.byType(AppBar);
        final brand = find.descendant(of: header, matching: find.text('CApp'));
        expect(brand, findsOneWidget);
        expect(find.byType(SavedAccountPicker), findsNothing);

        final navigation = tester.widget<NavigationBar>(
          find.byType(NavigationBar),
        );
        expect(navigation.height, 52);
        expect(
          navigation.labelBehavior,
          NavigationDestinationLabelBehavior.alwaysHide,
        );

        final destinations = tester.widgetList<NavigationDestination>(
          find.byType(NavigationDestination),
        );
        expect(destinations.map((destination) => destination.label), [
          'Início',
          'Notícias',
          'CA',
          'Eventos',
          'Conta',
        ]);

        await tester.tap(find.byIcon(Icons.article_outlined));
        await tester.pumpAndSettle();
        expect(find.text('Notícias de ${favorite.id.uuid}'), findsOneWidget);
        expect(
          find.descendant(of: header, matching: find.text('CApp')),
          findsOneWidget,
        );
        expect(find.byType(SavedAccountPicker), findsNothing);

        await tester.tap(find.byIcon(Icons.apartment_outlined));
        await tester.pumpAndSettle();
        expect(find.text('Informações de ${favorite.id.uuid}'), findsOneWidget);

        await tester.tap(find.byIcon(Icons.event_outlined));
        await tester.pumpAndSettle();
        expect(find.text('Eventos de ${favorite.id.uuid}'), findsOneWidget);

        await tester.tap(find.text('CAT'));
        await tester.pumpAndSettle();
        await tester.tap(
          find.byKey(const ValueKey('open-academic-center-search')),
        );
        await tester.pumpAndSettle();
        expect(find.text('Buscar Centro Acadêmico'), findsOneWidget);

        await tester.enterText(find.byType(TextField), 'CACC');
        await tester.pump(const Duration(milliseconds: 300));
        await tester.pumpAndSettle();
        expect(find.text('CA de teste'), findsNothing);
        final selected = h.gateway.academicCenters.removeLast();
        await tester.tap(find.text('Centro de Computação'));
        await tester.pumpAndSettle();

        expect(find.text('Centro Acadêmico indisponível.'), findsOneWidget);
        expect(find.text('Eventos de ${favorite.id.uuid}'), findsOneWidget);
        expect(h.users.academicCenters['a']?.center.id, favorite.id);

        h.gateway.academicCenters.add(selected);
        await tester.tap(find.text('CAT'));
        await tester.pumpAndSettle();
        await tester.tap(
          find.byKey(const ValueKey('open-academic-center-search')),
        );
        await tester.pumpAndSettle();
        await tester.tap(find.text('Centro de Computação'));
        await tester.pumpAndSettle();

        expect(find.text('CACC'), findsOneWidget);
        expect(find.text('Eventos de ${second.uuid}'), findsOneWidget);
        await tester.tap(find.byIcon(Icons.article_outlined));
        await tester.pumpAndSettle();
        expect(find.text('Notícias de ${second.uuid}'), findsOneWidget);
        expect(find.text('Notícias de ${favorite.id.uuid}'), findsNothing);
        expect(h.gateway.user.favoriteAcademicCenterId, favorite.id);
        expect(h.users.academicCenters['a']?.center.id, second);

        await tester.pumpWidget(const SizedBox());
        await tester.pumpWidget(app());
        await tester.pumpAndSettle();
        expect(find.text('CACC'), findsOneWidget);

        h.auth.setUserId('b');
        await tester.pumpAndSettle();
        expect(find.text('CAT'), findsOneWidget);
        expect(h.users.academicCenters['a']?.center.id, second);
        expect(h.users.academicCenters['b']?.center.id, favorite.id);
      } finally {
        await tester.pumpWidget(const SizedBox());
        await tester.runAsync(h.dispose);
        readiness.dispose();
      }
    },
  );

  testWidgets('abre e guarda o CA recém-criado no contexto da sessão', (
    tester,
  ) async {
    final h = AccountIdentityHarness(student: true);
    final readiness = BackendReadinessController(checkReadiness: () async {});
    const created = UuidValue.raw('00000000-0000-0000-0000-000000000032');
    h.gateway.academicCenters.add((
      id: created,
      name: 'Centro recém-criado',
      acronym: 'CRC',
      representsCourse: true,
      courses: const <String>[],
      permissions: const <String>{},
    ));

    try {
      h.controller.start();
      await tester.pumpWidget(
        CApp(
          sessionController: h.controller,
          backendReadinessController: readiness,
          workspaceBuilder: (state, onSignOut, accountPicker) =>
              AcademicCenterWorkspace(
                state: state,
                controller: h.controller,
                openCreation: (_) async => created,
                builder: (center, action, restoring, _, createCenter) =>
                    MainPage(
                      state: state,
                      onSignOut: onSignOut,
                      academicCenterAction: action,
                      accountAction: accountPicker,
                      onCreateAcademicCenter: createCenter,
                      hasActiveAcademicCenter: center != null,
                      home: Text('Atual: ${center?.id.uuid}'),
                    ),
              ),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.byTooltip('Selecionar Centro Acadêmico'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Criar CA'));
      await tester.pumpAndSettle();

      expect(find.text('Atual: ${created.uuid}'), findsOneWidget);
      expect(h.users.academicCenters['a']?.center.id, created);
    } finally {
      await tester.pumpWidget(const SizedBox());
      await tester.runAsync(h.dispose);
      readiness.dispose();
    }
  });

  testWidgets('seletor acrescenta páginas e reinicia ao alterar a busca', (
    tester,
  ) async {
    final requests = <(String, int, int)>[];
    final centers = [
      for (var index = 1; index <= 21; index++)
        (
          id: UuidValue.raw(const Uuid().v4()),
          name: 'CA $index',
          acronym: null,
          representsCourse: false,
          courses: const <String>[],
          permissions: const <String>{},
        ),
    ];

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: Builder(
            builder: (context) => TextButton(
              onPressed: () => showAcademicCenterPicker(
                context,
                load: (search, {required page, required limit}) async {
                  requests.add((search, page, limit));
                  return centers
                      .where((center) => center.name.contains(search))
                      .skip((page - 1) * limit)
                      .take(limit)
                      .toList();
                },
              ),
              child: const Text('Selecionar CA'),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Selecionar CA'));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('open-academic-center-search')));
    await tester.pumpAndSettle();

    final list = find.descendant(
      of: find.byType(ListView),
      matching: find.byType(Scrollable),
    );
    expect(find.text('CA 21'), findsNothing);
    await tester.scrollUntilVisible(find.text('CA 21'), 250, scrollable: list);
    await tester.pumpAndSettle();

    expect(requests, [('', 1, 20), ('', 1, 20), ('', 2, 20)]);
    expect(find.text('CA 21'), findsOneWidget);

    await tester.enterText(find.byType(TextField), 'CA 1');
    await tester.pump(const Duration(milliseconds: 300));
    await tester.pumpAndSettle();
    expect(requests.last, ('CA 1', 1, 20));
    expect(find.widgetWithText(ListTile, 'CA 1'), findsOneWidget);
    expect(find.text('CA 21'), findsNothing);
  });
}
