/// Navegação e preenchimento dos formulários de criação.
library;

import 'package:capp/src/app/app.dart';
import 'package:capp/src/modules/ca/application/academic_center_creation.dart';
import 'package:capp/src/modules/ca/presentation/create_academic_center_page.dart';
import 'package:capp/src/modules/identity/identity.dart';
import 'package:capp/src/modules/news/application/news_creation.dart';
import 'package:capp/src/modules/news/presentation/create_news_page.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:uuid/uuid.dart';

import '../../support/account_identity_fakes.dart';
import '../../support/identity_fakes.dart';

const _centerId = UuidValue.raw('00000000-0000-0000-0000-000000000030');
const _courseId = UuidValue.raw('00000000-0000-0000-0000-000000000031');
const _roleId = UuidValue.raw('00000000-0000-0000-0000-000000000032');
const _presidentId = UuidValue.raw('00000000-0000-0000-0000-000000000033');
const _vicePresidentRoleId = UuidValue.raw(
  '00000000-0000-0000-0000-000000000034',
);

void main() {
  testWidgets('abre a criação de outro CA quando já existe um CA ativo', (
    tester,
  ) async {
    var creationCalls = 0;
    await tester.pumpWidget(
      MaterialApp(
        home: MainPage(
          state: SessionSignedIn(
            firebaseUid: 'a',
            verification: testVerification(student: true),
          ),
          onSignOut: (_) async {},
          onCreateAcademicCenter: () async => creationCalls++,
        ),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(
      find.widgetWithIcon(NavigationDestination, Icons.apartment_outlined),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Criar CA'));
    expect(creationCalls, 1);
  });

  testWidgets(
    'sem CA, o criador pode indicar outra conta e ficar fora da gestão',
    (tester) async {
      await tester.binding.setSurfaceSize(const Size(440, 1000));
      addTearDown(() => tester.binding.setSurfaceSize(null));

      final h = AccountIdentityHarness(student: true);
      final readiness = BackendReadinessController(checkReadiness: () async {});
      final ca = _AcademicCenterGateway();
      final news = _NewsGateway();
      final author = h.gateway.user.id;
      final saved = <Object?>[];

      try {
        h.controller.start();
        await tester.pumpWidget(
          CApp(
            sessionController: h.controller,
            backendReadinessController: readiness,
            workspaceBuilder: (state, onSignOut) => Builder(
              builder: (context) => MainPage(
                state: state,
                onSignOut: onSignOut,
                hasActiveAcademicCenter: false,
                eventsHomeBuilder: (_, _) => const Text('Eventos'),
                onCreateAcademicCenter: () async {
                  saved.add(
                    await Navigator.of(context).push<UuidValue>(
                      MaterialPageRoute(
                        builder: (_) => CreateAcademicCenterPage(gateway: ca),
                      ),
                    ),
                  );
                },
                onCreateNews: () async {
                  saved.add(
                    await Navigator.of(context).push<bool>(
                      MaterialPageRoute(
                        builder: (_) => CreateNewsPage(
                          gateway: news,
                          selectCenter: (_) async =>
                              (id: _centerId, name: 'Centro de Computação'),
                        ),
                      ),
                    ),
                  );
                },
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();

        expect(find.byTooltip('Início'), findsOneWidget);
        expect(find.byTooltip('Conta'), findsOneWidget);
        expect(find.byIcon(Icons.event_outlined), findsNothing);

        await tester.tap(find.byTooltip('Criar'));
        await tester.pumpAndSettle();
        expect(find.text('Criar notícia'), findsOneWidget);
        await tester.tap(find.text('Criar CA'));
        await tester.pumpAndSettle();

        await tester.enterText(
          find.widgetWithText(TextFormField, 'Nome oficial'),
          'Centro de Computação',
        );
        await tester.tap(find.text('Cursos representados'));
        await tester.pumpAndSettle();
        await tester.tap(find.text('Ciência da Computação'));
        await tester.tap(find.text('Confirmar cursos'));
        await tester.pumpAndSettle();
        final managementName = find.widgetWithText(
          TextFormField,
          'Nome da gestão (opcional)',
        );
        await tester.ensureVisible(managementName);
        await tester.enterText(managementName, 'Gestão Ada');
        final startDate = find.widgetWithText(
          TextFormField,
          'Início do mandato',
        );
        final endDate = find.widgetWithText(TextFormField, 'Fim do mandato');
        await tester.ensureVisible(startDate);
        await tester.enterText(startDate, '2025-02-01');
        await tester.ensureVisible(endDate);
        await tester.enterText(endDate, '2026-01-31');
        final create = find.widgetWithText(FilledButton, 'Criar CA');
        await tester.ensureVisible(create);
        await tester.tap(create);
        await tester.pumpAndSettle();
        expect(ca.created, isNull);
        expect(
          find.text('Adicione um integrante para Presidente.'),
          findsOneWidget,
        );

        final president = find.widgetWithText(ListTile, 'Presidente');
        await tester.ensureVisible(president);
        await tester.tap(
          find.descendant(
            of: president,
            matching: find.byTooltip('Adicionar integrante'),
          ),
        );
        await tester.pumpAndSettle();
        await tester.enterText(find.byType(TextField), 'Marta');
        await tester.tap(find.byTooltip('Buscar integrantes'));
        await tester.pumpAndSettle();
        await tester.tap(find.widgetWithText(ListTile, 'Marta'));
        await tester.pumpAndSettle();

        final addPresident = find.descendant(
          of: president,
          matching: find.byWidgetPredicate(
            (widget) =>
                widget is IconButton &&
                widget.tooltip == 'Adicionar integrante',
          ),
        );
        expect(tester.widget<IconButton>(addPresident).onPressed, isNull);

        final createRole = find.text('Criar cargo');
        await tester.ensureVisible(createRole);
        await tester.tap(createRole);
        await tester.pumpAndSettle();
        await tester.enterText(
          find.widgetWithText(TextField, 'Nome do cargo'),
          'Comunicação',
        );
        await tester.enterText(
          find.widgetWithText(TextField, 'Limite de integrantes'),
          '2',
        );
        await tester.pump();
        await tester.tap(find.widgetWithText(FilledButton, 'Adicionar cargo'));
        await tester.pumpAndSettle();

        await tester.scrollUntilVisible(
          create,
          120,
          scrollable: find.byType(Scrollable).first,
        );
        await tester.tap(create);
        await tester.pumpAndSettle();

        expect(ca.created?.name, 'Centro de Computação');
        expect(ca.created?.acronym, isNull);
        expect(ca.created?.courseIds, [_courseId]);
        expect(ca.created?.mandateStartDate, '2025-02-01');
        expect(ca.created?.mandateEndDate, '2026-01-31');
        expect(ca.created?.managementName, 'Gestão Ada');
        final roles = ca.created!.initialManagement;
        expect(roles.first.members.single.id, _presidentId);
        expect(roles.last.members, isEmpty);
        expect(roles.last.maxMembers, 2);
        expect(
          roles.expand((role) => role.members).map((member) => member.id),
          isNot(contains(author)),
        );

        await tester.tap(find.byTooltip('Criar'));
        await tester.pumpAndSettle();
        await tester.tap(find.text('Criar notícia'));
        await tester.pumpAndSettle();

        await tester.tap(find.text('Selecione o CA da notícia'));
        await tester.pumpAndSettle();
        expect(find.text('Publicar agora'), findsNothing);
        await tester.enterText(
          find.widgetWithText(TextFormField, 'Título'),
          'Assembleia',
        );
        await tester.enterText(
          find.widgetWithText(TextFormField, 'Texto da notícia'),
          'Pauta e horário.',
        );
        final submit = find.text('Enviar para homologação');
        await tester.ensureVisible(submit);
        await tester.tap(submit);
        await tester.pumpAndSettle();

        expect(news.created, (
          academicCenterId: _centerId,
          title: 'Assembleia',
          body: 'Pauta e horário.',
          publishDirectly: false,
        ));
        expect(saved, [_centerId, false]);
      } finally {
        await tester.pumpWidget(const SizedBox());
        await tester.runAsync(h.dispose);
        readiness.dispose();
      }
    },
  );

  testWidgets('publicação direta acompanha o CA escolhido', (tester) async {
    var selectedId = _centerId;
    await tester.pumpWidget(
      MaterialApp(
        home: CreateNewsPage(
          gateway: _NewsGateway(),
          selectCenter: (_) async => (id: selectedId, name: 'Centro escolhido'),
          canPublishSelectedCenter: (center) async => center.id == _centerId,
        ),
      ),
    );

    expect(find.text('Publicar agora'), findsNothing);
    await tester.tap(find.text('Selecione o CA da notícia'));
    await tester.pumpAndSettle();
    expect(find.text('Publicar agora'), findsOneWidget);

    await tester.ensureVisible(find.text('Publicar agora'));
    await tester.tap(find.text('Publicar agora'));
    await tester.pumpAndSettle();
    selectedId = _courseId;
    await tester.ensureVisible(find.text('Centro escolhido'));
    await tester.tap(find.text('Centro escolhido'));
    await tester.pumpAndSettle();
    expect(find.text('Publicar agora'), findsNothing);
    expect(find.text('Enviar para homologação'), findsOneWidget);
  });
}

final class _AcademicCenterGateway implements AcademicCenterCreationGateway {
  AcademicCenterDraft? created;

  @override
  Future<AcademicCenterCreationOptions> options() async => (
    courses: [(id: _courseId, name: 'Ciência da Computação')],
    roleTemplates: [
      (id: _roleId, name: 'Presidente', required: true),
      (id: _vicePresidentRoleId, name: 'Vice-Presidente', required: false),
    ],
    permissions: <RolePermission>[],
  );

  @override
  Future<List<InitialMember>> findMembers(String search) async =>
      search == 'Marta' ? [(id: _presidentId, nickname: 'Marta')] : [];

  @override
  Future<UuidValue> create(AcademicCenterDraft draft) async {
    created = draft;
    return _centerId;
  }
}

final class _NewsGateway implements NewsCreationGateway {
  NewsDraft? created;

  @override
  Future<void> create(NewsDraft draft) async {
    created = draft;
  }
}
