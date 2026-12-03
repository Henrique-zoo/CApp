import 'package:capp/main.dart' as app;
import 'package:integration_test/integration_test.dart';

import 'support/gherkin_runner.dart';
import 'support/identity_scenario.dart';
import 'support/materials_scenario.dart';
import 'support/scenario_hooks.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  registerMobileScenarios(
    runScenario: (tester, tags, runSteps) async {
      if (tags.contains('@identity')) {
        await runIdentityScenario(tester, runSteps);
      } else if (isMaterialsScenario(tags)) {
        await runMaterialsScenario(tester, runSteps);
      } else {
        await app.main();
        await tester.pumpAndSettle();
        await beforeScenario(tester, tags);
        await runSteps();
      }
    },
  );
}
