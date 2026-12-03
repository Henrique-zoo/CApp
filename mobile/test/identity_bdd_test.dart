/// Executa no CI os cenários de identidade com interface e controlador reais.
library;

import '../integration_test/support/gherkin_runner.dart';
import '../integration_test/support/identity_scenario.dart';

void main() {
  registerMobileScenarios(
    include: (tags) => tags.contains('@identity'),
    runScenario: (tester, _, runSteps) => runIdentityScenario(tester, runSteps),
  );
}
