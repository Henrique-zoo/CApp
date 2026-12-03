import 'package:capp/src/modules/identity/identity_widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/identity_scenario.dart';
import '../../support/step_registry.dart';

final navigationSteps = <StepDefinition>[
  // -----------------------------------------
  // THEN / ENTÃO
  // Verificações dos resultados esperados
  // -----------------------------------------
  identityStep(r'^o aplicativo retorna à tela de entrada$', (s) {
    expect(find.byType(AccountLoginPage), findsOneWidget);
  }),
];
