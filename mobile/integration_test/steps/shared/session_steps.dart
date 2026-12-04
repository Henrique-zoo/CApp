import 'package:capp/src/modules/identity/identity.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/identity_scenario.dart';
import '../../support/step_registry.dart';

final sessionSteps = <StepDefinition>[
  // -----------------------------------------
  // GIVEN / DADO
  // Preparação das condições iniciais
  // -----------------------------------------
  identityStep(r'^que o usuário não está autenticado no aplicativo$', (
    s,
  ) async {
    await s.launch();
    expect(s.harness.controller.state, isA<SessionSignedOut>());
  }),

  pendingStep(r'^que o estudante possui uma sessão "([^"]+)"$'),

  identityStep(r'^que o estudante possui uma sessão autenticada válida$', (
    s,
  ) async {
    await s.tapText('Entrar com Microsoft');
    expect(s.harness.controller.state.access, SessionAccess.ready);
  }),

  // -----------------------------------------
  // WHEN / QUANDO
  // Ações executadas pelo usuário
  // -----------------------------------------
  identityStep(r'^ele solicita sair do CApp$', (s) async {
    await s.openAccount();
    await s.openSignOut();
    await s.tapText('Sair');
  }),

  // -----------------------------------------
  // THEN / ENTÃO
  // Verificações dos resultados esperados
  // -----------------------------------------
  identityStep(r'^uma sessão autenticada é estabelecida para o estudante$', (
    s,
  ) {
    final state = s.harness.controller.state as SessionSignedIn;
    expect(state.verification!.profile.affiliation, isA<StudentAffiliation>());
    expect(state.firebaseUid, firstAccount.firebaseUid);
  }),

  identityStepWithArguments(
    r'^a sessão contém a confirmação institucional de "([^"]+)"$',
    (s, match) {
      final state = s.harness.controller.state as SessionSignedIn;
      expect(state.verification!.institution.name, match[1]);
      expect(s.harness.ms.currentUserTokenCalls, 0);
    },
  ),

  pendingStep(r'^o sistema estabelece a sessão autenticada do usuário$'),

  identityStep(r'^nenhuma sessão autenticada é estabelecida$', (s) {
    expect(s.harness.auth.currentUserId, isNull);
    expect(s.harness.controller.state, isA<SessionSignedOut>());
  }),

  identityStep(r'^a sessão do estudante é encerrada no aplicativo$', (s) {
    expect(s.harness.auth.currentUserId, isNull);
    expect(s.harness.auth.signOutCalls, 1);
  }),
];
