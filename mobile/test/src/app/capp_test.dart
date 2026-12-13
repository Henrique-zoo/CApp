/// Testes da composição visual completa do CApp.
///
/// As responsabilidades de gate e tela de entrada são verificadas em suas
/// suítes específicas. Esta composição verifica entrada, avisos de persistência
/// e saída pela página Conta, incluindo falhas do provedor e da limpeza local.
/// Os contratos controlados não inicializam SDKs ou conexões externas.
library;

import 'dart:async';

import 'package:capp/src/app/app.dart';
import 'package:capp/src/modules/identity/identity.dart';
import 'package:capp/src/modules/identity/identity_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/identity_fakes.dart';
import '../../support/account_identity_fakes.dart';

/// Registra os cenários que atravessam a composição de widgets da aplicação.
void main() {
  late BackendReadinessController readiness;

  setUp(() {
    readiness = BackendReadinessController(checkReadiness: () async {});
  });

  tearDown(() => readiness.dispose());

  Future<void> openAccount(WidgetTester tester) async {
    await tester.tap(find.byIcon(Icons.person_outline));
    await tester.pumpAndSettle();
  }

  Future<void> openSignOut(WidgetTester tester) async {
    final button = find.widgetWithText(FilledButton, 'Sair da conta');

    await tester.ensureVisible(button);
    await tester.tap(button);
    await tester.pumpAndSettle();
  }

  testWidgets('seletor da Conta confirma a saída antes de pedir a senha', (
    tester,
  ) async {
    final h = AccountIdentityHarness(student: true);
    final leaving = Completer<void>();
    h.accounts.beforeSignOutCompletes = leaving.future;
    h.accounts.accounts = [
      const SavedAccount(
        firebaseUid: 'b',
        requiresPassword: true,
        name: 'Conta protegida',
        email: 'protegida@example.test',
      ),
      for (var index = 0; index < 20; index++)
        SavedAccount(
          firebaseUid: 'extra-$index',
          requiresPassword: false,
          name: 'Conta extra $index',
        ),
    ];

    try {
      h.controller.start();
      await tester.pumpWidget(
        CApp(
          sessionController: h.controller,
          backendReadinessController: readiness,
        ),
      );
      await tester.pumpAndSettle();
      expect(find.byType(SavedAccountPicker), findsNothing);
      expect(find.text('CApp'), findsOneWidget);

      await openAccount(tester);
      expect(find.text('CApp'), findsNothing);
      await tester.tap(find.text('Apelido'));
      await tester.pumpAndSettle();
      final sheet = find.byType(BottomSheet);
      expect(sheet, findsOneWidget);
      expect(
        tester.getSize(sheet).height,
        closeTo(MediaQuery.sizeOf(tester.element(sheet)).height * .65, .1),
      );
      final add = find.text('Adicionar conta');
      expect(add.hitTestable(), findsOneWidget);
      final list = find.byKey(const ValueKey('saved-account-menu-list'));
      await tester.drag(list, const Offset(0, -380));
      await tester.pumpAndSettle();
      expect(add.hitTestable(), findsOneWidget);
      await tester.drag(list, const Offset(0, 700));
      await tester.pumpAndSettle();

      await tester.tap(find.text('Conta protegida'));
      await tester.pumpAndSettle();
      expect(find.text('Tem certeza que deseja sair?'), findsOneWidget);
      expect(h.accounts.selectedUid, isNull);
      await tester.tap(find.widgetWithText(FilledButton, 'Sair'));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 400));
      expect(find.text('Entrar com Microsoft'), findsNothing);

      leaving.complete();
      await tester.pump();
      expect(find.text('Entrar com Microsoft'), findsNothing);
      await tester.pumpAndSettle();

      expect(h.accounts.selectedUid, 'b');
      expect(find.text('Informe a senha interna desta conta.'), findsOneWidget);
      await tester.enterText(
        find.widgetWithText(TextField, 'Senha'),
        'teste123',
      );
      await tester.tap(find.widgetWithText(FilledButton, 'Entrar'));
      await tester.pumpAndSettle();
      expect(h.auth.currentUserId, 'b');
      expect(find.byType(MainPage), findsOneWidget);

      await openAccount(tester);
      await tester.tap(find.text('Apelido'));
      await tester.pumpAndSettle();
      await tester.tap(add);
      await tester.pumpAndSettle();
      expect(find.text('Tem certeza que deseja sair?'), findsOneWidget);
      await tester.tap(find.widgetWithText(FilledButton, 'Sair'));
      await tester.pumpAndSettle();
      expect(find.text('Entrar com Microsoft'), findsOneWidget);
      expect(find.text('Entrar com e-mail e senha'), findsOneWidget);
    } finally {
      if (!leaving.isCompleted) leaving.complete();
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.runAsync(h.dispose);
    }
  });

  testWidgets('abre a configuração de apadrinhamento pela página do CA', (
    tester,
  ) async {
    final h = IdentityHarness();

    try {
      h.controller.start();
      await tester.pumpWidget(
        CApp(
          sessionController: h.controller,
          backendReadinessController: readiness,
          electionHome: const Text('Eleição do Centro Acadêmico'),
          mentorshipHome: const Text('Configuração do apadrinhamento'),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.text('Entrar com Microsoft'));
      await tester.pumpAndSettle();

      expect(find.byType(NavigationDestination), findsNWidgets(5));
      final context = tester.element(find.byType(MainPage));
      final dates = MaterialLocalizations.of(context);
      expect(Localizations.localeOf(context), const Locale('pt', 'BR'));
      expect(dates.formatCompactDate(DateTime(2026, 12, 8)), '08/12/2026');
      expect(dates.cancelButtonLabel.toLowerCase(), 'cancelar');
      expect(find.byIcon(Icons.group_outlined), findsNothing);
      expect(find.text('Configuração do apadrinhamento'), findsNothing);

      await tester.tap(find.byIcon(Icons.apartment_outlined));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Apadrinhamento'));
      await tester.pumpAndSettle();
      expect(find.text('Configuração do apadrinhamento'), findsOneWidget);
      expect(find.text('Eleição do Centro Acadêmico'), findsNothing);

      await openAccount(tester);
      expect(find.byType(AccountPage), findsOneWidget);
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.runAsync(h.dispose);
    }
  });

  testWidgets('não estudante entra sem uma etapa manual de verificação', (
    tester,
  ) async {
    final h = IdentityHarness();

    try {
      h.controller.start();
      await tester.pumpWidget(
        CApp(
          sessionController: h.controller,
          backendReadinessController: readiness,
          electionHome: const Text('Eleição do Centro Acadêmico'),
          materialsBuilder: (_) =>
              throw StateError('A sessão não é estudantil'),
        ),
      );

      await tester.pumpAndSettle();
      expect(find.text('Eleição do Centro Acadêmico'), findsNothing);
      await tester.tap(find.text('Entrar com Microsoft'));
      await tester.pumpAndSettle();

      expect(find.byType(MainPage), findsOneWidget);
      expect(find.text('Eleição do Centro Acadêmico'), findsOneWidget);
      expect(find.byType(AccountPage), findsNothing);
      expect(find.byType(NavigationBar), findsOneWidget);
      expect(find.byType(LimitedStudentAccessNotice), findsOneWidget);

      await tester.tap(find.byIcon(Icons.apartment_outlined));
      await tester.pumpAndSettle();
      expect(find.text('Materiais'), findsNothing);

      await openAccount(tester);

      expect(find.text('Eleição do Centro Acadêmico'), findsNothing);
      expect(find.byType(LimitedStudentAccessNotice), findsOneWidget);

      expect(find.text('Pessoa Exemplo'), findsOneWidget);
      expect(find.text('Instituição'), findsOneWidget);
      expect(find.text('Instituição Exemplo (IEX)'), findsOneWidget);
      expect(
        find.textContaining('não tem permissões de estudante em nenhum CA'),
        findsOneWidget,
      );
      expect(find.text('Verificar instituição'), findsNothing);
      expect(find.text('Atualizar verificação'), findsNothing);
      expect(h.store.saveCalls, 1);

      await tester.tap(find.byIcon(Icons.home_outlined));
      await tester.pumpAndSettle();

      expect(find.byType(AccountPage), findsNothing);
      expect(find.text('Dados da conta'), findsNothing);
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.runAsync(h.dispose);
    }
  });

  testWidgets('sessão estudantil abre Materiais vinculados à conta interna', (
    tester,
  ) async {
    final h = IdentityHarness(uid: 'user-a');
    h.store.results['user-a'] = SessionCacheFound(
      testVerification(student: true),
    );
    try {
      h.controller.start();
      await tester.pumpWidget(
        CApp(
          sessionController: h.controller,
          backendReadinessController: readiness,
          materialsBuilder: (accountId) {
            expect(accountId, testInternalUser().id);
            return const Text('Acervo estudantil');
          },
        ),
      );
      await tester.pumpAndSettle();
      expect(find.text('Acervo estudantil'), findsNothing);
      await tester.tap(find.byIcon(Icons.apartment_outlined));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Materiais'));
      await tester.pumpAndSettle();
      expect(find.text('Acervo estudantil'), findsOneWidget);
      await openAccount(tester);
      expect(find.byType(AccountPage), findsOneWidget);
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.runAsync(h.dispose);
    }
  });

  testWidgets('instituição sem sigla apresenta apenas o nome', (tester) async {
    final h = IdentityHarness(uid: 'user-a');

    h.store.results['user-a'] = SessionCacheFound(
      testVerification(institutionAcronym: null),
    );

    try {
      h.controller.start();
      await tester.pumpWidget(
        CApp(
          sessionController: h.controller,
          backendReadinessController: readiness,
        ),
      );

      await tester.pumpAndSettle();
      await openAccount(tester);

      expect(find.text('Instituição Exemplo'), findsOneWidget);
      expect(find.textContaining('Instituição Exemplo ('), findsNothing);
      expect(tester.takeException(), isNull);
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.runAsync(h.dispose);
    }
  });

  testWidgets('falha exclusiva de cache não desfaz a entrada', (tester) async {
    final h = IdentityHarness();

    try {
      h.store.onSave = (_, _) async => throw Exception('gravação indisponível');

      h.controller.start();
      await tester.pumpWidget(
        CApp(
          sessionController: h.controller,
          backendReadinessController: readiness,
        ),
      );

      await tester.pumpAndSettle();
      await tester.tap(find.text('Entrar com Microsoft'));
      await tester.pumpAndSettle();

      expect(find.byType(MainPage), findsOneWidget);
      expect(
        find.textContaining('não foi possível salvar os dados'),
        findsOneWidget,
      );
      expect(find.byType(SnackBar), findsOneWidget);
      expect(tester.takeException(), isNull);
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.runAsync(h.dispose);
    }
  });

  testWidgets('botão Sair encerra a sessão e retorna à tela de entrada', (
    tester,
  ) async {
    final h = IdentityHarness(uid: 'user-a');

    h.store.results['user-a'] = SessionCacheFound(testVerification());

    try {
      h.controller.start();
      await tester.pumpWidget(
        CApp(
          sessionController: h.controller,
          backendReadinessController: readiness,
        ),
      );

      await tester.pumpAndSettle();
      await openAccount(tester);

      expect(find.text('Pessoa Exemplo'), findsOneWidget);

      await openSignOut(tester);
      await tester.pumpAndSettle();
      await tester.tap(find.text('Exigir login'));
      await tester.tap(find.widgetWithText(FilledButton, 'Sair'));
      await tester.pumpAndSettle();

      expect(find.text('Entrar com Microsoft'), findsOneWidget);
      expect(find.text('Dados institucionais'), findsNothing);
      expect(h.auth.currentUserId, isNull);
      expect(h.auth.signOutCalls, 1);
      expect(h.store.results.containsKey('user-a'), isTrue);
      expect(tester.takeException(), isNull);
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.runAsync(h.dispose);
    }
  });

  testWidgets(
    'saída impede cliques repetidos e apresenta falha sem perder a conta',
    (tester) async {
      final h = IdentityHarness(uid: 'user-a');

      h.store.results['user-a'] = SessionCacheFound(testVerification());

      final provider = Completer<void>();
      final cause = IdentityException(
        kind: IdentityFailureKind.credentialsRejected,
        cause: Exception('falha do provedor ao sair'),
        stackTrace: StackTrace.current,
      );

      h.auth.onSignOut = () async {
        await provider.future;
        throw cause;
      };

      try {
        h.controller.start();
        await tester.pumpWidget(
          CApp(
            sessionController: h.controller,
            backendReadinessController: readiness,
          ),
        );

        await tester.pumpAndSettle();
        await openAccount(tester);
        await tester.ensureVisible(
          find.widgetWithText(FilledButton, 'Sair da conta'),
        );

        final button = tester.widget<FilledButton>(
          find.widgetWithText(FilledButton, 'Sair da conta'),
        );

        button.onPressed!();
        button.onPressed!();
        await tester.pumpAndSettle();

        expect(find.byType(AlertDialog), findsOneWidget);

        await tester.tap(find.text('Exigir login'));
        await tester.tap(find.widgetWithText(FilledButton, 'Sair'));
        await tester.pumpAndSettle();

        expect(h.auth.signOutCalls, 1);

        final busy = tester.widget<FilledButton>(
          find.widgetWithText(FilledButton, 'Saindo...'),
        );

        expect(busy.onPressed, isNull);

        provider.complete();
        await tester.pumpAndSettle();

        expect(find.text('Pessoa Exemplo'), findsOneWidget);
        expect(
          find.text('Não foi possível sair da conta. Tente novamente.'),
          findsOneWidget,
        );
        expect(find.byType(SnackBar), findsOneWidget);
        expect(h.controller.state.failureDetails?.cause, same(cause));
        expect(
          tester
              .widget<FilledButton>(
                find.widgetWithText(FilledButton, 'Sair da conta'),
              )
              .onPressed,
          isNotNull,
        );
        expect(tester.takeException(), isNull);
      } finally {
        if (!provider.isCompleted) provider.complete();

        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(h.dispose);
      }
    },
  );

  testWidgets('falha de limpeza é informada na entrada depois do logout', (
    tester,
  ) async {
    final h = IdentityHarness(uid: 'user-a');

    h.store.results['user-a'] = SessionCacheFound(testVerification());
    h.store.onRemove = (_) async => throw Exception('remoção indisponível');

    try {
      h.controller.start();
      await tester.pumpWidget(
        CApp(
          sessionController: h.controller,
          backendReadinessController: readiness,
        ),
      );

      await tester.pumpAndSettle();
      await openAccount(tester);
      await openSignOut(tester);
      await tester.tap(find.text('Esquecer conta'));
      await tester.tap(find.widgetWithText(FilledButton, 'Sair'));
      await tester.pumpAndSettle();

      expect(h.auth.currentUserId, isNull);
      expect(find.text('Entrar com Microsoft'), findsOneWidget);
      expect(
        find.textContaining('Você saiu da conta, mas não foi possível remover'),
        findsOneWidget,
      );
      expect(
        h.controller.state.failureDetails?.cause,
        isA<SessionCacheRemovalException>(),
      );
      expect(tester.takeException(), isNull);
    } finally {
      await tester.pumpWidget(const SizedBox.shrink());
      await tester.runAsync(h.dispose);
    }
  });

  testWidgets(
    'conta ativa salva apelido e favorito sem passar pelas credenciais',
    (tester) async {
      final h = AccountIdentityHarness(student: true);

      try {
        h.controller.start();
        await tester.pumpWidget(
          CApp(
            sessionController: h.controller,
            backendReadinessController: readiness,
          ),
        );
        await tester.pumpAndSettle();
        await openAccount(tester);

        final edit = find.widgetWithText(OutlinedButton, 'Editar perfil');
        await tester.ensureVisible(edit);
        await tester.tap(edit);
        await tester.pumpAndSettle();
        expect(find.text('Etapa 1 de 2'), findsNothing);

        await tester.enterText(
          find.widgetWithText(TextFormField, 'Apelido'),
          'Novo apelido',
        );
        final choose = find.text('Selecionar CA favorito (opcional)');
        await tester.ensureVisible(choose);
        await tester.tap(choose);
        await tester.pumpAndSettle();
        await tester.tap(find.text('CA de teste'));
        await tester.pumpAndSettle();

        final save = find.text('Salvar perfil');
        await tester.ensureVisible(save);
        await tester.tap(save);
        await tester.pumpAndSettle();

        expect(find.byType(ProfileCompletionPage), findsNothing);
        expect(find.text('Novo apelido'), findsOneWidget);
        expect(h.accounts.linkEmail, isNull);
        expect(h.gateway.completedProfile?.name, isNull);
        expect(
          h.users.values['a']?.favoriteAcademicCenterId,
          testFavoriteAcademicCenterId,
        );
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(h.dispose);
      }
    },
  );

  testWidgets(
    'cancelar a saída preserva a conta e confirmar exige login por padrão',
    (tester) async {
      final h = AccountIdentityHarness();

      try {
        h.controller.start();
        await tester.pumpWidget(
          CApp(
            sessionController: h.controller,
            backendReadinessController: readiness,
          ),
        );

        await tester.pumpAndSettle();

        expect(find.byType(AccountPage), findsNothing);
        expect(
          tester
              .widget<NavigationBar>(find.byType(NavigationBar))
              .selectedIndex,
          0,
        );

        await openAccount(tester);
        await openSignOut(tester);

        expect(h.accounts.mode, isNull);

        await tester.tap(find.text('Cancelar'));
        await tester.pumpAndSettle();

        expect(h.auth.currentUserId, 'a');
        expect(h.accounts.mode, isNull);
        expect(find.byType(AccountPage), findsOneWidget);

        await openSignOut(tester);
        await tester.tap(find.widgetWithText(FilledButton, 'Sair'));
        await tester.pumpAndSettle();

        expect(h.accounts.mode, AccountSignOutMode.requirePassword);
        expect(h.auth.currentUserId, isNull);
        expect(find.text('Entrar com Microsoft'), findsOneWidget);
        expect(find.byType(AlertDialog), findsNothing);
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(h.dispose);
      }
    },
  );

  testWidgets(
    'primeira conta conclui o perfil com catálogo de CAs vazio e sem senha interna',
    (tester) async {
      final h = AccountIdentityHarness();

      h.gateway.user = testInternalUser(complete: false);
      h.gateway.academicCenters.clear();
      h.accounts.hasPassword = false;

      try {
        h.controller.start();
        await tester.pumpWidget(
          CApp(
            sessionController: h.controller,
            backendReadinessController: readiness,
          ),
        );

        await tester.pumpAndSettle();

        expect(find.byType(ProfileCompletionPage), findsOneWidget);
        expect(find.byType(MainPage), findsNothing);

        await tester.enterText(
          find.widgetWithText(TextFormField, 'Apelido'),
          'Apelido',
        );

        await tester.enterText(
          find.widgetWithText(TextFormField, 'Período atual do curso'),
          '4',
        );

        await tester.enterText(
          find.widgetWithText(
            TextFormField,
            'Semestre de ingresso na instituição',
          ),
          '2023.2',
        );

        final choose = find.text('Selecionar CA favorito (opcional)');
        await tester.ensureVisible(choose);
        await tester.tap(choose);
        await tester.pumpAndSettle();
        expect(find.text('Nenhum CA encontrado.'), findsOneWidget);
        await tester.binding.handlePopRoute();
        await tester.pumpAndSettle();

        final next = find.widgetWithText(FilledButton, 'Continuar');

        await tester.ensureVisible(next);
        await tester.tap(next);
        await tester.pumpAndSettle();

        expect(find.text('Dados de acesso'), findsOneWidget);
        expect(find.byType(MainPage), findsNothing);

        final submit = find.widgetWithText(TextButton, 'Pular e concluir');

        await tester.ensureVisible(submit);
        await tester.tap(submit);
        await tester.pumpAndSettle();

        expect(find.byType(MainPage), findsOneWidget);
        expect(find.byType(ProfileCompletionPage), findsNothing);
        expect(find.text('Dados de acesso'), findsNothing);
        expect(
          Navigator.of(tester.element(find.byType(MainPage))).canPop(),
          isFalse,
        );
        expect(h.ms.signInCalls, 0);
        expect(h.accounts.hasPassword, isFalse);
        expect(h.users.values['a']?.email, isNull);
        expect(h.users.values['a']?.favoriteAcademicCenterId, isNull);
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(h.dispose);
      }
    },
  );
  for (final course in [null, '', ' \t']) {
    testWidgets(
      'restaura acesso limitado com aviso permanente sem curso: $course',
      (tester) async {
        final h = AccountIdentityHarness(student: true, courseName: course);

        try {
          h.controller.start();
          await tester.pumpWidget(
            CApp(
              sessionController: h.controller,
              backendReadinessController: readiness,
            ),
          );
          await tester.pumpAndSettle();

          expect(find.byType(MainPage), findsOneWidget);
          expect(find.byType(LimitedStudentAccessNotice), findsOneWidget);
          expect(
            find.textContaining('não tem permissões de estudante em nenhum CA'),
            findsOneWidget,
          );

          await openAccount(tester);

          expect(find.byType(LimitedStudentAccessNotice), findsOneWidget);
          expect(find.text('Curso'), findsNothing);
        } finally {
          await tester.pumpWidget(const SizedBox.shrink());
          await tester.runAsync(h.dispose);
        }
      },
    );
  }

  testWidgets(
    'curso institucional confirmado dispensa aviso de acesso limitado',
    (tester) async {
      final h = AccountIdentityHarness(student: true);

      try {
        h.controller.start();
        await tester.pumpWidget(
          CApp(
            sessionController: h.controller,
            backendReadinessController: readiness,
          ),
        );
        await tester.pumpAndSettle();

        expect(find.byType(MainPage), findsOneWidget);
        expect(find.byType(LimitedStudentAccessNotice), findsNothing);

        await openAccount(tester);

        expect(find.text('Engenharia de Software'), findsOneWidget);
        expect(find.byType(LimitedStudentAccessNotice), findsNothing);
      } finally {
        await tester.pumpWidget(const SizedBox.shrink());
        await tester.runAsync(h.dispose);
      }
    },
  );
}
