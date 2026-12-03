/// Percorre o seletor de contas, a navegação e a saída no CApp.
///
/// Cada cenário interage com os widgets reais e observa as operações enviadas
/// às portas de autenticação e cache para a conta escolhida.
library;

import 'package:capp/src/app/app.dart';
import 'package:capp/src/modules/identity/identity.dart';
import 'package:capp/src/modules/identity/identity_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_svg/flutter_svg.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/identity_scenario.dart';
import '../../support/step_registry.dart';

final accountSessionSteps = <StepDefinition>[
  identityStep(r'^que nenhuma conta está selecionada no aplicativo$', (
    s,
  ) async {
    await s.launch();
    expect(s.harness.auth.currentUserId, isNull);
  }),
  identityStep(r'^o usuário abre a tela de entrada$', (s) {
    expect(find.byType(AccountLoginPage), findsOneWidget);
  }),
  identityStep(r'^as contas salvas no dispositivo aparecem primeiro$', (s) {
    final account = find.widgetWithText(ListTile, firstAccount.name!);
    expect(account, findsOneWidget);
    expect(
      s.tester.getBottomLeft(account).dy,
      lessThan(s.tester.getTopLeft(find.text('Entrar com e-mail e senha')).dy),
    );
  }),
  identityStep(
    r'^abaixo da lista aparecem as opções de entrar com e-mail e senha e entrar com Microsoft$',
    (s) {
      final email = find.text('Entrar com e-mail e senha');
      final microsoft = find.text('Entrar com Microsoft');
      expect(email, findsOneWidget);
      expect(microsoft, findsOneWidget);
      expect(
        s.tester.getTopLeft(email).dy,
        lessThan(s.tester.getTopLeft(microsoft).dy),
      );
    },
  ),
  identityStep(
    r'^a opção Microsoft apresenta seu logo e indica que cria a conta no primeiro acesso$',
    (s) {
      final logo = s.tester.widget<SvgPicture>(
        find.descendant(
          of: find.widgetWithText(FilledButton, 'Entrar com Microsoft'),
          matching: find.byType(SvgPicture),
        ),
      );
      expect(
        (logo.bytesLoader as SvgAssetLoader).assetName,
        'assets/branding/microsoft.svg',
      );
      expect(
        find.text('Primeiro acesso? Entre com Microsoft para criar sua conta.'),
        findsOneWidget,
      );
    },
  ),
  identityStep(
    r'^os campos de e-mail e senha não são apresentados automaticamente$',
    (s) {
      expect(find.byType(TextField), findsNothing);
    },
  ),
  identityStep(
    r'^as duas opções continuam disponíveis quando não há contas salvas$',
    (s) async {
      s.harness.accounts.accounts.clear();
      await s.remount();
      expect(find.byType(ListTile), findsNothing);
      expect(find.text('Entrar com e-mail e senha'), findsOneWidget);
      expect(find.text('Entrar com Microsoft'), findsOneWidget);
    },
  ),
  identityStep(r'^que o usuário está no seletor de contas salvas$', (s) async {
    await s.launch();
    expect(find.byType(AccountLoginPage), findsOneWidget);
  }),
  identityStep(
    r'^ele escolhe entrar com e-mail e senha$',
    (s) => s.tapText('Entrar com e-mail e senha'),
  ),
  identityStep(r'^o formulário de acesso interno é apresentado$', (s) {
    expect(find.text('E-mail da conta CApp'), findsOneWidget);
    expect(find.text('Senha'), findsOneWidget);
    expect(find.byType(TextField), findsNWidgets(2));
  }),
  identityStep(r'^ele preenche as credenciais e volta ao seletor$', (s) async {
    final fields = find.byType(TextField);
    await s.tester.enterText(fields.first, chosenEmail);
    await s.tester.enterText(fields.last, 'senha-transitoria');
    await s.tester.binding.handlePopRoute();
    await s.tester.pumpAndSettle();
  }),
  identityStep(r'^as contas salvas voltam a aparecer$', (s) {
    expect(find.text(firstAccount.name!), findsOneWidget);
  }),
  identityStep(r'^as credenciais digitadas são descartadas$', (s) async {
    await s.tapText('Entrar com e-mail e senha');
    for (final field in s.tester.widgetList<TextField>(
      find.byType(TextField),
    )) {
      expect(field.controller!.text, isEmpty);
    }
    expect(s.harness.accounts.passwordCalls, 0);
    await s.tester.binding.handlePopRoute();
    await s.tester.pumpAndSettle();
  }),
  identityStep(r'^nenhuma conta salva é esquecida$', (s) {
    expect(s.harness.accounts.accounts, [firstAccount]);
    expect(find.text(firstAccount.name!), findsOneWidget);
  }),
  identityStep(r'^que o usuário adiou a conclusão do cadastro$', (s) async {
    await s.launch(signedIn: true, incomplete: true);
    await s.tapText('Continuar depois');
    expect(find.byType(AccountLoginPage), findsOneWidget);
  }),
  identityStep(
    r'^sua conta incompleta e sua confirmação institucional vigente foram preservadas$',
    (s) {
      final h = s.harness;
      expect(
        h.users.values[firstAccount.firebaseUid]?.status,
        InternalUserStatus.incomplete,
      );
      expect(
        h.store.results[firstAccount.firebaseUid],
        isA<SessionCacheFound>(),
      );
    },
  ),
  identityStep(
    r'^ele seleciona sua conta salva com sessão utilizável$',
    (s) => s.tapText(firstAccount.name!),
  ),
  identityStep(r'^a conclusão do cadastro é apresentada novamente$', (s) {
    expect(find.byType(ProfileCompletionPage), findsOneWidget);
    expect(s.field(nicknameLabel), findsOneWidget);
  }),
  identityStep(r'^não é necessária uma nova autenticação Microsoft$', (s) {
    expect(s.harness.ms.signInCalls, 0);
    expect(s.harness.ms.currentUserTokenCalls, 0);
  }),
  pendingStep(r'^que a conta está Incomplete$'),
  pendingStep(
    r'^faltam apelido, período atual ou semestre de ingresso no perfil enviado$',
  ),
  pendingStep(r'^a conclusão é recusada$'),
  pendingStep(r'^a conta permanece Incomplete$'),
  identityStep(
    r'^que o usuário concluiu a entrada com perfil ativo e confirmação institucional vigente$',
    (s) async {
      await s.launch(signedIn: true);
      expect(s.harness.controller.state.access, SessionAccess.ready);
    },
  ),
  identityStep(r'^a aba Início é apresentada sem os dados pessoais da conta$', (
    s,
  ) {
    expect(find.byType(MainPage), findsOneWidget);
    expect(find.byType(AccountPage), findsNothing);
    expect(find.text('Dados da conta'), findsNothing);
  }),
  identityStep(r'^o rodapé oferece ícones de Início e Conta$', (s) {
    for (final icon in [Icons.home, Icons.person_outline]) {
      expect(
        find.descendant(
          of: find.byType(NavigationBar),
          matching: find.byIcon(icon),
        ),
        findsOneWidget,
      );
    }
  }),
  identityStep(r'^ele seleciona Conta$', (s) => s.openAccount()),
  identityStep(r'^os dados de sua conta são apresentados$', (s) {
    expect(find.byType(AccountPage), findsOneWidget);
    expect(find.text(s.originalAccount.nickname!), findsWidgets);
    expect(find.text(s.harness.proof.profile.name!), findsOneWidget);
  }),
  identityStep(r'^ao fim da página aparece o botão vermelho Sair da conta$', (
    s,
  ) {
    final button = find.widgetWithText(FilledButton, 'Sair da conta');
    final widget = s.tester.widget<FilledButton>(button);
    expect(widget.style!.backgroundColor!.resolve({}), const Color(0xFFDC2626));
    expect(
      s.tester.getTopLeft(button).dy,
      greaterThan(s.tester.getBottomLeft(find.text(entrySemesterLabel)).dy),
    );
  }),
  identityStep(
    r'^ele seleciona Início novamente$',
    (s) => s.tap(find.byIcon(Icons.home_outlined)),
  ),
  identityStep(r'^os dados da conta deixam de ser apresentados$', (s) {
    expect(find.byType(AccountPage), findsNothing);
  }),
  identityStep(r'^que o usuário abriu a página Conta$', (s) async {
    await s.launch(signedIn: true);
    await s.openAccount();
  }),
  identityStep(r'^ele seleciona Sair da conta$', (s) => s.openSignOut()),
  identityStep(r'^a janela pergunta Tem certeza que deseja sair\?$', (s) {
    expect(
      find.widgetWithText(AlertDialog, 'Tem certeza que deseja sair?'),
      findsOneWidget,
    );
  }),
  identityStep(r'^Esquecer conta está desmarcado$', (s) {
    expect(s.checkbox('Esquecer conta').value, isFalse);
  }),
  identityStep(r'^Exigir login está marcado e pode ser editado$', (s) {
    final checkbox = s.checkbox('Exigir login');
    expect(checkbox.value, isTrue);
    expect(checkbox.onChanged, isNotNull);
  }),
  identityStep(r'^a sessão permanece ativa até a confirmação$', (s) {
    expect(s.harness.controller.state.access, SessionAccess.ready);
    expect(s.harness.auth.currentUserId, firstAccount.firebaseUid);
    expect(s.harness.auth.signOutCalls, 0);
  }),
  identityStep(r'^que o usuário abriu a janela de confirmação da saída$', (
    s,
  ) async {
    await s.launch(signedIn: true, saved: [firstAccount, secondAccount]);
    await s.openAccount();
    await s.openSignOut();
  }),
  identityStep(r'^desmarcou Exigir login$', (s) async {
    await s.tapText('Exigir login');
    expect(s.checkbox('Exigir login').value, isFalse);
  }),
  identityStep(
    r'^ele marca Esquecer conta$',
    (s) => s.tapText('Esquecer conta'),
  ),
  identityStep(r'^Exigir login fica marcado e não pode ser editado$', (s) {
    final checkbox = s.checkbox('Exigir login');
    expect(checkbox.value, isTrue);
    expect(checkbox.onChanged, isNull);
  }),
  identityStep(
    r'^ele desmarca Esquecer conta$',
    (s) => s.tapText('Esquecer conta'),
  ),
  identityStep(r'^Exigir login continua marcado e pode ser editado$', (s) {
    final checkbox = s.checkbox('Exigir login');
    expect(checkbox.value, isTrue);
    expect(checkbox.onChanged, isNotNull);
  }),
  identityStep(r'^ele cancela a janela$', (s) => s.tapText('Cancelar')),
  identityStep(r'^a sessão permanece ativa$', (s) {
    expect(s.harness.auth.currentUserId, firstAccount.firebaseUid);
    expect(s.harness.auth.signOutCalls, 0);
    expect(find.byType(AccountPage), findsOneWidget);
  }),
  identityStep(
    r'^as contas salvas e suas políticas de entrada são preservadas$',
    (s) {
      expect(s.harness.accounts.accounts, [firstAccount, secondAccount]);
      expect(s.harness.accounts.mode, isNull);
    },
  ),
  identityStep(
    r'^que o usuário está em uma conta com perfil ativo e confirmação institucional vigente$',
    (s) async {
      await s.launch(signedIn: true);
      expect(s.harness.controller.state.access, SessionAccess.ready);
    },
  ),
  identityStep(
    r'^ele desmarca Esquecer conta e Exigir login e confirma a saída$',
    (s) async {
      await s.openAccount();
      await s.openSignOut();
      expect(s.checkbox('Esquecer conta').value, isFalse);
      await s.tapText('Exigir login');
      await s.tapText('Sair');
      expect(s.harness.accounts.mode, AccountSignOutMode.keepSession);
    },
  ),
  identityStep(r'^nenhuma conta fica selecionada no aplicativo$', (s) {
    expect(s.harness.auth.currentUserId, isNull);
    expect(find.byType(AccountLoginPage), findsOneWidget);
  }),
  identityStep(r'^sua conta continua na lista de contas salvas$', (s) {
    expect(find.text(firstAccount.name!), findsOneWidget);
  }),
  identityStep(
    r'^ele seleciona essa conta com sessão utilizável$',
    (s) => s.tapText(firstAccount.name!),
  ),
  identityStep(
    r'^pode entrar sem informar senha ou autenticar novamente pela Microsoft$',
    (s) {
      expect(find.byType(MainPage), findsOneWidget);
      expect(s.harness.accounts.passwordCalls, 0);
      expect(s.harness.ms.signInCalls, 0);
      expect(s.harness.ms.currentUserTokenCalls, 0);
    },
  ),
  identityStep(
    r'^que o usuário possui uma credencial interna vinculada à conta selecionada$',
    (s) async {
      await s.launch(signedIn: true);
      expect(s.harness.controller.hasInternalPassword, isTrue);
    },
  ),
  identityStep(
    r'^ele confirma a saída com Exigir login marcado e Esquecer conta desmarcado$',
    (s) async {
      await s.openAccount();
      await s.openSignOut();
      expect(s.checkbox('Exigir login').value, isTrue);
      expect(s.checkbox('Esquecer conta').value, isFalse);
      await s.tapText('Sair');
    },
  ),
  identityStep(r'^a conta continua na lista de contas salvas$', (s) {
    expect(find.text(firstAccount.name!), findsOneWidget);
  }),
  identityStep(r'^as credenciais locais dessa conta são encerradas$', (s) {
    final h = s.harness;
    expect(h.accounts.mode, AccountSignOutMode.requirePassword);
    expect(h.auth.currentUserId, isNull);
    expect(h.auth.signOutCalls, 1);
  }),
  identityStep(
    r'^ele seleciona essa conta novamente, inclusive após reiniciar o aplicativo$',
    (s) async {
      await s.tester.pumpWidget(const SizedBox.shrink());
      await s.tester.runAsync(s.harness.restart);
      s.harness.controller.start();
      await s.remount();
      await s.tapText(firstAccount.name!);
    },
  ),
  identityStep(r'^deve informar sua senha interna antes de entrar$', (s) {
    expect(find.text('Informe a senha interna desta conta.'), findsOneWidget);
    expect(find.text('Senha'), findsOneWidget);
    expect(s.harness.accounts.selectedUid, firstAccount.firebaseUid);
    expect(s.harness.auth.currentUserId, isNull);
    expect(find.byType(MainPage), findsNothing);
  }),
  identityStep(r'^que há mais de uma conta salva no dispositivo$', (s) async {
    await s.launch(signedIn: true, saved: [firstAccount, secondAccount]);
    final h = s.harness;
    h.store.results[secondAccount.firebaseUid] = SessionCacheFound(h.proof);
    h.users.values[secondAccount.firebaseUid] = h.gateway.user;
    expect(h.accounts.accounts, [firstAccount, secondAccount]);
  }),
  identityStep(
    r'^o usuário marca Esquecer conta e confirma a saída da conta selecionada$',
    (s) async {
      await s.openAccount();
      await s.openSignOut();
      await s.tapText('Esquecer conta');
      await s.tapText('Sair');
    },
  ),
  identityStep(
    r'^as credenciais e as fotografias locais dessa conta são removidas$',
    (s) {
      final h = s.harness;
      expect(h.accounts.mode, AccountSignOutMode.forgetAccount);
      expect(h.auth.currentUserId, isNull);
      expect(
        h.accounts.accounts.map((account) => account.firebaseUid),
        isNot(contains(firstAccount.firebaseUid)),
      );
      expect(h.store.results, isNot(contains(firstAccount.firebaseUid)));
      expect(h.users.values, isNot(contains(firstAccount.firebaseUid)));
    },
  ),
  identityStep(r'^ela deixa de aparecer no seletor$', (s) {
    expect(find.byType(AccountLoginPage), findsOneWidget);
    expect(find.text(firstAccount.name!), findsNothing);
  }),
  identityStep(r'^as outras contas salvas são preservadas$', (s) {
    expect(find.text(secondAccount.name!), findsOneWidget);
    expect(
      s.harness.store.results[secondAccount.firebaseUid],
      isA<SessionCacheFound>(),
    );
    expect(s.harness.users.values[secondAccount.firebaseUid], isNotNull);
  }),
  identityStep(r'^nenhuma conta remota é excluída$', (s) {
    final original = s.harness.gateway.user;
    expect(original, same(s.originalAccount));
    expect(s.harness.gateway.completedProfile, isNull);
  }),
];
