import 'package:capp/src/app/app.dart';
import 'package:capp/src/modules/identity/identity_widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/identity_scenario.dart';
import '../../support/step_registry.dart';

final accessControlSteps = <StepDefinition>[
  // -----------------------------------------
  // WHEN / QUANDO
  // Ações executadas pelo usuário
  // -----------------------------------------
  pendingStep(
    r'^ele tenta acessar um serviço restrito da comunidade acadêmica$',
  ),

  pendingStep(r'^ele tenta realizar uma ação que exige autenticação$'),

  // -----------------------------------------
  // THEN / ENTÃO
  // Verificações dos resultados esperados
  // -----------------------------------------
  identityStep(r'^o acesso à plataforma permanece bloqueado$', (s) {
    expect(find.byType(AccountLoginPage), findsOneWidget);
    expect(find.byType(MainPage), findsNothing);
  }),

  pendingStep(
    r'^o acesso ao recurso é bloqueado por ausência de autenticação$',
  ),

  pendingStep(
    r'^o aplicativo solicita que o usuário realize a autenticação institucional$',
  ),

  pendingStep(r'^a operação é impedida por ausência de autenticação$'),

  pendingStep(r'^a ação solicitada não é realizada$'),

  pendingStep(
    r'^o acesso ao recurso é bloqueado por falta de uma sessão válida$',
  ),

  identityStep(
    r'^o acesso a recursos restritos passa a exigir nova autenticação$',
    (s) {
      expect(find.byType(MainPage), findsNothing);
      expect(find.byType(AccountPage), findsNothing);
      expect(find.text('Entrar com Microsoft'), findsOneWidget);
    },
  ),
];
