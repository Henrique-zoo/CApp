/// Monta a composição real de identidade para cada cenário Gherkin.
///
/// A interface usa o controlador de sessão real. O harness controla as portas
/// de autenticação, API e cache para que cada cenário possa exercer as decisões
/// do aplicativo sem depender de contas remotas ou de um dispositivo.
library;

import 'dart:async';

import 'package:capp/src/app/app.dart';
import 'package:capp/src/modules/identity/identity.dart';
import 'package:capp/src/modules/identity/identity_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../test/support/account_identity_fakes.dart';
import 'step_registry.dart';

const firstAccount = SavedAccount(
  firebaseUid: 'a',
  requiresPassword: false,
  name: 'Minha conta',
  email: 'pessoal@example.test',
);

const secondAccount = SavedAccount(
  firebaseUid: 'b',
  requiresPassword: true,
  name: 'Outra conta',
  email: 'outra@example.test',
);

const institutionalEmail = 'estudante@institucional.example';
const chosenEmail = 'escolhido@example.test';
const nicknameLabel = 'Apelido';
const semesterLabel = 'Período atual do curso';
const entrySemesterLabel = 'Semestre de ingresso na instituição';
const emailLabel = 'E-mail de entrada';
const passwordLabel = 'Criar senha';
const confirmPasswordLabel = 'Confirmar senha';

final _scenarios = Expando<IdentityScenario>();

Future<void> runIdentityScenario(
  WidgetTester tester,
  Future<void> Function() steps,
) async {
  final scenario = IdentityScenario(tester);
  _scenarios[tester] = scenario;

  try {
    await steps();
  } finally {
    _scenarios[tester] = null;
    await scenario.close();
  }
}

typedef IdentityAction = FutureOr<void> Function(IdentityScenario);

/// Registra uma ação para o mesmo cenário, com o estado limpo entre testes.
StepDefinition identityStep(String pattern, IdentityAction action) =>
    identityStepWithArguments(pattern, (scenario, _) => action(scenario));

/// Relaciona os argumentos de um esquema Gherkin à preparação ou à verificação.
StepDefinition identityStepWithArguments(
  String pattern,
  FutureOr<void> Function(IdentityScenario, RegExpMatch) action,
) => StepDefinition(RegExp(pattern), (tester, match) async {
  final scenario = _scenarios[tester];

  if (scenario == null) {
    throw StateError('Cenário de identidade sem suporte inicializado.');
  }

  await action(scenario, match);
});

final class IdentityScenario {
  IdentityScenario(this.tester);

  final WidgetTester tester;
  final _readiness = BackendReadinessController(checkReadiness: () async {});
  AccountIdentityHarness? _harness;
  State<ProfileCompletionPage>? firstStage;
  late InternalUser originalAccount;
  Completer<InstitutionalVerification>? inFlightRenewal;
  DateTime? priorExpiration;
  Completer<void>? completeMicrosoftSignIn;
  final registeredInstitutions = <String>{};
  String? accountInstitution;

  AccountIdentityHarness get harness => _harness!;

  /// Prepara a conta ou o seletor antes de montar o gate real da sessão.
  ///
  /// Em primeiro acesso, a ausência do perfil na consulta inicial faz o
  /// controlador solicitar verificação e receber a sugestão de e-mail. Em
  /// retomadas, a API devolve a confirmação existente.
  Future<void> launch({
    bool signedIn = false,
    bool incomplete = false,
    bool firstAccess = false,
    List<SavedAccount> saved = const [firstAccount],
    String? institutionalName = 'Pessoa Exemplo',
    bool student = true,
    DateTime? profileDate,
    void Function(AccountIdentityHarness)? configure,
  }) async {
    assert(_harness == null);

    final h = AccountIdentityHarness(
      uid: signedIn ? firstAccount.firebaseUid : null,
      student: student,
      institutionalName: institutionalName,
      suggestedEmail: institutionalEmail,
    );
    _harness = h;
    originalAccount = testInternalUser(complete: !incomplete);
    h.gateway.user = originalAccount;
    h.accounts.hasPassword = !incomplete;
    h.accounts.accounts = [...saved];

    if (firstAccess) prepareFirstAccess();

    configure?.call(h);
    h.controller.start();

    if (profileDate == null) {
      await remount();
    } else {
      await tester.pump();
      await tester.pumpWidget(
        MaterialApp(
          home: ProfileCompletionPage(
            controller: h.controller,
            state: h.controller.state as SessionSignedIn,
            now: () => profileDate,
          ),
        ),
      );
      await tester.pumpAndSettle();
    }
  }

  /// Simula a resposta de conta ausente seguida de verificação institucional.
  void prepareFirstAccess() {
    final h = harness;
    h.gateway.user = testInternalUser(complete: false);
    h.accounts.hasPassword = false;
    h.ms.onSignIn = () async => h.auth.setUserId(firstAccount.firebaseUid);
    h.gateway.restoreFailure = const IdentityException(
      kind: IdentityFailureKind.accountNotProvisioned,
      cause: 'Conta ainda não provisionada',
      stackTrace: StackTrace.empty,
    );
    h.identity.onVerify = () async {
      h.gateway.restoreFailure = null;
      return h.proof;
    };
  }

  /// Configura o resultado institucional devolvido à sessão autenticada.
  void useInstitutionalEvidence({
    required String? course,
    String? institutionName,
  }) {
    final h = harness;
    final original = h.proof;
    final institution = original.institution;

    final proof = InstitutionalVerification(
      profile: InstitutionalProfile(
        microsoftObjectId: original.profile.microsoftObjectId,
        name: original.profile.name,
        affiliation: course == null
            ? const NonStudentAffiliation()
            : StudentAffiliation(courseName: course),
      ),
      institution: InstitutionSummary(
        id: institution.id,
        name: institutionName ?? institution.name,
        acronym: institution.acronym,
      ),
      expiresAt: original.expiresAt,
    );

    h.gateway.proof = proof;
    h.identity.onVerify = () async {
      h.gateway.restoreFailure = null;
      return proof;
    };
  }

  /// Faz o provedor retornar uma falha operacional antes de autenticar a conta.
  void failMicrosoftSignIn(IdentityFailureKind kind) {
    harness.ms.onSignIn = () async => throw IdentityException(
      kind: kind,
      cause: 'Falha no provedor de teste',
      stackTrace: StackTrace.current,
    );
  }

  /// Reconstrói a interface preservando as portas do dispositivo.
  Future<void> remount() async {
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pumpWidget(
      CApp(
        sessionController: harness.controller,
        backendReadinessController: _readiness,
        materialsBuilder: (_) => const SizedBox.shrink(),
      ),
    );
    await tester.pumpAndSettle();
  }

  Finder field(String label) => find.widgetWithText(TextFormField, label);

  TextField input(String label) => tester.widget<TextField>(
    find.descendant(of: field(label), matching: find.byType(TextField)),
  );

  Future<void> tap(Finder target) async {
    await tester.ensureVisible(target);
    await tester.tap(target);
    await tester.pumpAndSettle();
  }

  Future<void> tapText(String value) => tap(find.text(value));

  Future<void> openAccount() => tap(find.byIcon(Icons.person_outline));

  Future<void> openAcademicCenter() async {
    final navigation = tester.widget<NavigationBar>(find.byType(NavigationBar));
    if (navigation.selectedIndex != 2) {
      await tap(find.byIcon(Icons.apartment_outlined));
    }
  }

  Future<void> openSignOut() => tapText('Sair da conta');

  CheckboxListTile checkbox(String value) => tester.widget<CheckboxListTile>(
    find.widgetWithText(CheckboxListTile, value),
  );

  Future<void> fillAcademicData() async {
    await tester.enterText(field(nicknameLabel), 'Meu apelido');
    await tester.enterText(field(semesterLabel), '4');
    await tester.enterText(field(entrySemesterLabel), '2023.2');
  }

  Future<void> advance() async {
    firstStage = tester.state(find.byType(ProfileCompletionPage));
    await tapText('Continuar');
  }

  Future<void> editCredentials() async {
    await tester.enterText(field(emailLabel), chosenEmail);
    await tester.enterText(field(passwordLabel), 'senha-transitoria');
    await tester.enterText(field(confirmPasswordLabel), 'senha-transitoria');
  }

  Future<void> close() async {
    await tester.pumpWidget(const SizedBox.shrink());

    if (_harness case final h?) {
      await tester.runAsync(h.dispose);
    }

    _readiness.dispose();
  }
}
