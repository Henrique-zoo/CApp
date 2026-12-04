import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';

import '../generated/gherkin_cases.dart';
import '../steps/steps.dart';
import 'scenario_filter.dart';
import 'step_registry.dart';

typedef ScenarioRunner = Future<void> Function(
  WidgetTester tester,
  Set<String> tags,
  Future<void> Function() runSteps,
);

/// Registra os mesmos cenários de produto no dispositivo e no CI headless.
void registerMobileScenarios({
  required ScenarioRunner runScenario,
  bool Function(Set<String>)? include,
}) {
  final scenarios = (jsonDecode(gherkinCasesJson) as List)
      .cast<Map<String, dynamic>>();

  for (final (index, scenario) in scenarios.indexed) {
    final tags = (scenario['tags'] as List<dynamic>)
        .map((tag) => (tag as Map<String, dynamic>)['name'] as String)
        .toSet();

    if (!tags.contains('@mobile') || include?.call(tags) == false) continue;

    final name = scenario['name'] as String;
    final uri = scenario['uri'] as String;
    final steps = scenario['steps'] as List;

    testWidgets('$uri: $name [${index + 1}]', (tester) async {
      Future<void> runSteps() async {
        for (final rawStep in steps) {
          final step = rawStep as Map<String, dynamic>;

          final text = step['text'] as String;

          if (step['argument'] != null) {
            throw UnsupportedError(
              'Data Tables e Doc Strings ainda não são '
              'suportados: "$text"',
            );
          }

          await executeStep(
            tester: tester,
            text: text,
            stepDefinitions: stepDefinitions,
          );
        }
      }

      await runScenario(tester, tags, runSteps);
    }, skip: isPendingMobileScenario(tags));
  }
}
