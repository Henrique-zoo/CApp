/// Exercita a restauração e a renovação institucional no controlador real.
///
/// As portas permitem simular expiração, interação exigida pelo provedor e
/// falhas transitórias. O relógio controlado determina quando cada nova
/// tentativa deve começar.
library;

import 'dart:async';

import 'package:capp/src/app/app.dart';
import 'package:capp/src/modules/identity/application/error/microsoft_interaction_required_exception.dart';
import 'package:capp/src/modules/identity/identity.dart';
import 'package:capp/src/modules/identity/identity_widgets.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../test/support/identity_fakes.dart'
    show testInternalUser, testVerification;
import '../../support/identity_scenario.dart';
import '../../support/step_registry.dart';

final sessionRenewalSteps = <StepDefinition>[
  identityStep(
    r'^a instituição passou a informar outro e-mail para essa identidade$',
    (s) {
      s.harness.identity.suggestedEmail = 'novo@institucional.example';
    },
  ),
  identityStep(r'^uma nova sincronização institucional é concluída$', (
    s,
  ) async {
    await s.harness.controller.renewVerification();
    await s.tester.pumpAndSettle();
    expect(s.harness.identity.calls, 1);
  }),
  identityStep(r'^o e-mail de entrada escolhido pelo usuário é preservado$', (
    s,
  ) {
    final state = s.harness.controller.state as SessionSignedIn;
    expect(state.user!.email, s.originalAccount.email);
  }),
  identityStep(r'^o novo endereço institucional não é persistido no perfil$', (
    s,
  ) {
    final state = s.harness.controller.state as SessionSignedIn;
    expect(state.suggestedEmail, isNull);
    expect(
      s.harness.users.values[firstAccount.firebaseUid]!.email,
      s.originalAccount.email,
    );
  }),
  identityStep(
    r'^que uma conta interna possui confirmação institucional ainda vigente$',
    (s) async {
      await s.launch(
        configure: (h) =>
            h.ms.onSignIn = () async =>
                h.auth.setUserId(firstAccount.firebaseUid),
      );
      s.priorExpiration = s.harness.proof.expiresAt;
    },
  ),
  identityStep(
    r'^o usuário entra com sua credencial interna ou sessão salva utilizável$',
    (s) => s.tapText(firstAccount.name!),
  ),
  identityStep(
    r'^o backend restaura o perfil sem consultar o Microsoft Graph$',
    (s) {
      final h = s.harness;
      expect(h.gateway.restoreCalls, 1);
      expect(h.identity.calls, 0);
      expect(find.byType(MainPage), findsOneWidget);
    },
  ),
  identityStep(r'^não é solicitado login Microsoft$', (s) {
    expect(s.harness.ms.signInCalls, 0);
    expect(s.harness.ms.currentUserTokenCalls, 0);
  }),
  identityStep(r'^que os 120 dias da confirmação institucional venceram$', (
    s,
  ) async {
    await s.launch(
      configure: (h) {
        h.gateway.proof = testVerification(expiresAt: h.currentTime);
      },
    );
    expect(s.harness.gateway.proof!.isValidAt(s.harness.currentTime), isFalse);
  }),
  identityStep(
    r'^o MSAL consegue autorizar silenciosamente a mesma identidade Microsoft$',
    (s) {
      final h = s.harness;
      h.ms.onGetAccessTokenForCurrentUser = () async => 'graph-token-bdd';
    },
  ),
  identityStep(r'^a conta é retomada$', (s) => s.tapText(firstAccount.name!)),
  identityStep(r'^o aplicativo sincroniza seu vínculo institucional$', (s) {
    final h = s.harness;
    expect(h.identity.calls, 1);
    expect(h.auth.currentUserId, firstAccount.firebaseUid);
    expect(h.identity.verifiedByUid[firstAccount.firebaseUid], same(h.proof));
    expect(h.identity.lastMicrosoftAccessToken, 'graph-token-bdd');
    expect(h.ms.interactionPermissions, [false]);
    expect(find.byType(MainPage), findsOneWidget);
  }),
  identityStep(r'^o backend atribui uma nova validade de 120 dias$', (s) {
    final state = s.harness.controller.state as SessionSignedIn;
    expect(
      state.verification!.expiresAt.difference(s.harness.currentTime),
      const Duration(days: 120),
    );
  }),
  identityStep(r'^nenhuma interface Microsoft é aberta$', (s) {
    expect(s.harness.ms.signInCalls, 0);
    expect(s.harness.ms.interactionPermissions, [false]);
  }),
  identityStep(
    r'^que a sincronização institucional precisa de uma nova autorização Microsoft$',
    (s) async {
      await s.launch(
        configure: (h) {
          h.gateway.proof = testVerification(expiresAt: h.currentTime);
          h.ms.interactionRequired = true;
        },
      );
    },
  ),
  identityStep(
    r'^a tentativa silenciosa informa que é necessária interação do usuário$',
    (s) async {
      await s.tapText(firstAccount.name!);
      final h = s.harness;
      expect(
        h.controller.state.failureDetails!.cause,
        isA<MicrosoftInteractionRequiredException>(),
      );
      expect(h.identity.calls, 0);
    },
  ),
  identityStep(r'^a entrada é apresentada$', (s) {
    expect(find.byType(AccountLoginPage), findsOneWidget);
    expect(find.byType(MainPage), findsNothing);
  }),
  identityStep(
    r'^o usuário pode continuar com Microsoft para concluir a sincronização$',
    (s) async {
      s.harness.ms.interactionRequired = false;
      await s.tapText('Continuar com Microsoft');
      expect(s.harness.ms.interactionPermissions, [false, true]);
      expect(s.harness.identity.calls, 1);
      expect(find.byType(MainPage), findsOneWidget);
    },
  ),
  identityStep(
    r'^a sessão Firebase não é confundida com uma confirmação institucional vigente$',
    (s) {
      // Antes da interação, o único sucesso de autenticação foi o do Firebase.
      expect(s.harness.auth.currentUserId, firstAccount.firebaseUid);
      expect(s.harness.ms.signInCalls, 0);
      expect(s.harness.ms.interactionPermissions, [false, true]);
    },
  ),
  identityStep(
    r'^que uma tentativa silenciosa falhou por indisponibilidade temporária$',
    (s) async {
      await s.launch(
        signedIn: true,
        configure: (h) {
          h.gateway.proof = testVerification(expiresAt: h.currentTime);
          h.identity.onVerify = () async => throw const IdentityException(
            kind: IdentityFailureKind.serviceUnavailable,
            cause: 'Graph indisponível',
            stackTrace: StackTrace.empty,
          );
        },
      );
      expect(s.harness.identity.calls, 1);
      expect(s.harness.ms.interactionPermissions, [false]);
    },
  ),
  identityStep(r'^o aplicativo permanece aberto ou é retomado$', (s) async {
    s.tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.paused);
    s.tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await s.tester.pump();
  }),
  identityStep(r'^novas tentativas respeitam a espera progressiva da sessão$', (
    s,
  ) async {
    final h = s.harness;
    final restorePending = h.identity.calls == 0;
    final retriesBefore = h.gateway.restoreCalls;
    h.currentTime = h.currentTime.add(const Duration(seconds: 29));
    await s.tester.pump(const Duration(seconds: 29));
    expect(h.identity.calls, restorePending ? 0 : 1);
    expect(h.gateway.restoreCalls, retriesBefore);

    if (restorePending) {
      h.gateway.restoreFailure = null;
    } else {
      final blocked = Completer<InstitutionalVerification>();
      s.inFlightRenewal = blocked;
      h.identity.onVerify = () => blocked.future;
    }

    h.currentTime = h.currentTime.add(const Duration(seconds: 1));
    await s.tester.pump(const Duration(seconds: 1));
    await s.tester.pump();
    if (restorePending) {
      expect(h.gateway.restoreCalls, retriesBefore + 1);
    } else {
      expect(h.identity.calls, 2);
    }
  }),
  identityStep(r'^não são executadas tentativas simultâneas$', (s) async {
    s.harness.controller.refresh();
    s.harness.controller.refresh();
    await s.tester.pump();
    expect(s.harness.identity.calls, 2);
    expect(s.harness.ms.interactionPermissions, [false, false]);
    s.inFlightRenewal!.complete(s.harness.proof);
    await s.tester.pumpAndSettle();
    expect(find.byType(MainPage), findsOneWidget);
  }),
  identityStep(r'^uma falha de rede não abre o login Microsoft$', (s) {
    expect(s.harness.ms.signInCalls, 0);
    expect(s.harness.ms.interactionPermissions, everyElement(isFalse));
  }),
  identityStep(
    r'^o usuário autentica novamente pela opção Microsoft$',
    (s) => s.tapText('Entrar com Microsoft'),
  ),
  identityStep(r'^o aplicativo não solicita uma credencial Graph ao MSAL$', (
    s,
  ) {
    expect(s.harness.ms.currentUserTokenCalls, 0);
  }),
  identityStep(
    r'^o prazo original da confirmação institucional é preservado$',
    (s) {
      final state = s.harness.controller.state as SessionSignedIn;
      expect(state.verification!.expiresAt, s.priorExpiration);
    },
  ),
  identityStep(
    r'^um perfil incompleto retoma o cadastro e um perfil ativo permite a entrada$',
    (s) async {
      expect(find.byType(MainPage), findsOneWidget);
      final h = s.harness;
      h.gateway.user = testInternalUser(complete: false);
      // O segundo UID simula outra conta já provisionada sem perfil concluído.
      h.ms.onSignIn = () async => h.auth.setUserId(secondAccount.firebaseUid);
      h.auth.setUserId(null);
      await s.tester.pumpAndSettle();
      await s.tapText('Entrar com Microsoft');
      expect(find.byType(ProfileCompletionPage), findsOneWidget);
      expect(h.ms.currentUserTokenCalls, 0);
    },
  ),
  identityStep(r'^que o login Microsoft estabeleceu a identidade Firebase$', (
    s,
  ) async {
    await s.launch(
      configure: (h) {
        h.gateway.restoreFailure = const IdentityException(
          kind: IdentityFailureKind.communicationFailed,
          cause: 'Restauração temporariamente indisponível',
          stackTrace: StackTrace.empty,
        );
      },
    );
    await s.tapText('Entrar com Microsoft');
    expect(s.harness.auth.currentUserId, isNotNull);
    expect(s.harness.ms.signInCalls, 1);
  }),
  identityStep(
    r'^a consulta da conta no backend falhou por indisponibilidade temporária$',
    (s) {
      final h = s.harness;
      expect(h.gateway.restoreCalls, 1);
      expect(h.controller.state.failure, SessionFailure.communicationFailed);
      expect(h.ms.currentUserTokenCalls, 0);
    },
  ),
  identityStep(
    r'^repetem a consulta da conta antes de decidir se é necessário sincronizar$',
    (s) {
      expect(s.harness.gateway.restoreCalls, 2);
      expect(s.harness.ms.currentUserTokenCalls, 0);
    },
  ),
  identityStep(
    r'^uma falha de rede não é interpretada como conta ainda não provisionada$',
    (s) {
      expect(s.harness.identity.calls, 0);
      expect(s.harness.ms.signInCalls, 1);
      expect(find.byType(MainPage), findsOneWidget);
    },
  ),
];
