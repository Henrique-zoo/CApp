import 'dart:async';

import 'package:capp/src/modules/identity/identity.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/identity_scenario.dart';
import '../../support/step_registry.dart';

final loginSteps = <StepDefinition>[
  // -----------------------------------------
  // GIVEN / DADO
  // Preparação das condições iniciais
  // -----------------------------------------
  identityStep(r'^que o estudante iniciou o login institucional$', (s) async {
    final response = Completer<void>();
    s.completeMicrosoftSignIn = response;
    s.harness.ms.onSignIn = () => response.future;

    await s.tester.tap(find.text('Entrar com Microsoft'));
    await s.tester.pump();
    expect(s.harness.ms.signInCalls, 1);
  }),

  // -----------------------------------------
  // WHEN / QUANDO
  // Ações executadas pelo usuário
  // -----------------------------------------
  identityStep(
    r'^ele realiza a autenticação com suas credenciais institucionais$',
    (s) => s.tapText('Entrar com Microsoft'),
  ),

  identityStep(
    r'^ele conclui a validação de sua identidade institucional$',
    (s) => s.tapText('Entrar com Microsoft'),
  ),

  identityStep(r'^ele tenta realizar o login institucional$', (s) async {
    await s.tapText('Entrar com Microsoft');
  }),

  identityStep(r'^ele tenta autenticar no CApp$', (s) async {
    await s.tapText('Entrar com Microsoft');
  }),

  identityStep(
    r'^ele tenta realizar o login institucional com essa conta$',
    (s) => s.tapText('Entrar com Microsoft'),
  ),

  identityStep(r'^ele cancela a autenticação antes de concluí-la$', (s) async {
    s.completeMicrosoftSignIn!.completeError(
      const IdentityException(
        kind: IdentityFailureKind.authenticationCancelled,
        cause: 'Interação cancelada',
        stackTrace: StackTrace.empty,
      ),
    );
    await s.tester.pumpAndSettle();
  }),

  // -----------------------------------------
  // THEN / ENTÃO
  // Verificações dos resultados esperados
  // -----------------------------------------
  identityStep(r'^o acesso à plataforma é concedido com sucesso$', (s) {
    expect(s.harness.controller.state.access, SessionAccess.ready);
  }),

  pendingStep(r'^não é solicitado cadastro manual para entrar no CApp$'),

  identityStep(r'^a autenticação é recusada por credenciais inválidas$', (s) {
    expect(
      find.text('Não foi possível concluir a entrada. Tente novamente.'),
      findsOneWidget,
    );
  }),

  identityStep(
    r'^o aplicativo informa que não foi possível autenticar a conta institucional$',
    (s) {
      expect(
        find.text('Não foi possível concluir a entrada. Tente novamente.'),
        findsOneWidget,
      );
    },
  ),

  pendingStep(
    r'^o aplicativo informa que é necessário utilizar uma conta institucional$',
  ),

  identityStep(
    r'^o aplicativo informa que a instituição do usuário ainda não está cadastrada no CApp$',
    (s) {
      final cause =
          s.harness.controller.state.failureDetails!.cause as IdentityException;
      expect(cause.kind, IdentityFailureKind.institutionNotSupported);
      expect(
        find.text('Sua instituição ainda não está cadastrada no CApp.'),
        findsOneWidget,
      );
    },
  ),

  identityStepWithArguments(
    r'^o aplicativo informa que o usuário não foi reconhecido como aluno da instituição "([^"]+)"$',
    (s, match) async {
      await s.openAccount();
      final state = s.harness.controller.state as SessionSignedIn;
      expect(state.verification!.institution.name, match[1]);
      expect(find.textContaining(match[1]!), findsWidgets);
      expect(find.textContaining('Acesso limitado'), findsOneWidget);
    },
  ),

  identityStep(r'^o estudante pode iniciar uma nova tentativa de login$', (s) {
    expect(
      s.tester
          .widget<FilledButton>(
            find.widgetWithText(FilledButton, 'Entrar com Microsoft'),
          )
          .enabled,
      isTrue,
    );
  }),

  identityStep(
    r'^a entrada falha por indisponibilidade temporária da autenticação$',
    (s) {
      final cause =
          s.harness.controller.state.failureDetails!.cause as IdentityException;
      expect(cause.kind, IdentityFailureKind.serviceUnavailable);
      expect(
        find.text('Não foi possível concluir a entrada. Tente novamente.'),
        findsOneWidget,
      );
    },
  ),
];
