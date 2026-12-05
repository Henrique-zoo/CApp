/// Observa o vínculo recebido do backend na conta e na navegação do CApp.
///
/// O Graph é verificado pela suíte do backend. Aqui, a interface precisa
/// distinguir evidência confirmada, dados ausentes e indisponibilidade da
/// verificação para exibir o perfil e conceder o acesso adequado.
library;

import 'package:capp/src/app/app.dart';
import 'package:capp/src/modules/identity/identity.dart';
import 'package:capp/src/modules/identity/identity_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/identity_scenario.dart';
import '../../support/step_registry.dart';

const _course = 'Ciência da Computação';

final academicDataSteps = <StepDefinition>[
  identityStep(
    r'^que o estudante possui uma identidade institucional autenticada$',
    (s) => s.launch(
      configure: (h) => h.ms.onSignIn = () async {
        h.auth.setUserId(firstAccount.firebaseUid);
      },
    ),
  ),
  identityStep(
    r'^a instituição disponibiliza o curso e a situação acadêmica do estudante$',
    (s) => s.useInstitutionalEvidence(course: _course),
  ),
  identityStep(
    r'^a instituição não disponibiliza os dados acadêmicos necessários para identificar seu contexto$',
    (s) => s.useInstitutionalEvidence(course: null),
  ),
  identityStepWithArguments(
    r'^a instituição não disponibiliza a informação "([^"]*)" do estudante$',
    (s, match) {
      expect(['curso', 'situação acadêmica'], contains(match[1]));
      s.useInstitutionalEvidence(course: null);
    },
  ),
  identityStep(r'^não foi possível obter os dados acadêmicos da instituição$', (
    s,
  ) {
    s.harness.gateway.proof = null;
    s.harness.identity.onVerify = () async => throw const IdentityException(
      kind: IdentityFailureKind.serviceUnavailable,
      cause: 'Graph temporariamente indisponível',
      stackTrace: StackTrace.empty,
    );
  }),
  identityStep(
    r'^o sistema (?:obtém os dados acadêmicos do estudante|tenta obter os dados acadêmicos do estudante|tenta associar os dados acadêmicos ao perfil|tenta concluir a associação dos dados acadêmicos)$',
    (s) => s.tapText('Entrar com Microsoft'),
  ),
  identityStep(r'^o curso do estudante fica associado ao seu perfil$', (
    s,
  ) async {
    await s.openAccount();
    expect(find.text('Curso'), findsOneWidget);
    expect(find.text(_course), findsOneWidget);
  }),
  identityStep(
    r'^a situação acadêmica do estudante fica associada ao seu perfil$',
    (s) {
      final state = s.harness.controller.state as SessionSignedIn;
      final affiliation =
          state.verification!.profile.affiliation as StudentAffiliation;
      expect(affiliation.courseName, _course);
      expect(find.byType(LimitedStudentAccessNotice), findsNothing);
    },
  ),
  identityStep(
    r'^essas informações ficam disponíveis para as regras de acesso do aplicativo$',
    (s) async {
      await s.openAcademicCenter();
      expect(find.widgetWithText(ListTile, 'Materiais'), findsOneWidget);
    },
  ),
  identityStep(
    r'^o sistema não associa dados acadêmicos que não foram recuperados$',
    (s) {
      final state = s.harness.controller.state as SessionSignedIn;
      expect(
        state.verification!.profile.affiliation,
        isA<NonStudentAffiliation>(),
      );
      expect(s.harness.gateway.completedProfile, isNull);
    },
  ),
  identityStep(
    r'^o perfil não apresenta esses dados como se estivessem confirmados$',
    (s) async {
      await s.openAccount();
      expect(find.text('Curso'), findsNothing);
      expect(find.byType(TextFormField), findsNothing);
      expect(find.byType(LimitedStudentAccessNotice), findsOneWidget);
    },
  ),
  identityStep(
    r'^as regras de acesso não tratam os dados ausentes como informações acadêmicas confirmadas$',
    (s) async {
      await s.openAcademicCenter();
      expect(find.widgetWithText(ListTile, 'Materiais'), findsNothing);
    },
  ),
  identityStepWithArguments(
    r'^a informação "([^"]*)" não é apresentada como confirmada$',
    (s, match) async {
      await s.openAccount();

      switch (match[1]) {
        case 'curso':
          expect(find.text('Curso'), findsNothing);
        case 'situação acadêmica':
          expect(find.textContaining('Acesso limitado'), findsOneWidget);
        default:
          throw StateError('Informação acadêmica desconhecida: ${match[1]}');
      }
    },
  ),
  identityStep(
    r'^o sistema não considera completo o contexto acadêmico do estudante$',
    (s) async {
      expect(find.byType(LimitedStudentAccessNotice), findsOneWidget);
      await s.openAcademicCenter();
      expect(find.widgetWithText(ListTile, 'Materiais'), findsNothing);
    },
  ),
  identityStep(
    r'^o sistema não confirma uma associação que não foi concluída$',
    (s) {
      final state = s.harness.controller.state as SessionSignedIn;
      expect(state.verification, isNull);
      expect(state.failure, SessionFailure.serviceUnavailable);
    },
  ),
  identityStep(
    r'^as informações acadêmicas não obtidas permanecem indisponíveis para as regras de acesso$',
    (s) {
      expect(find.byType(AccountLoginPage), findsOneWidget);
      expect(find.byType(MainPage), findsNothing);
      expect(find.byIcon(Icons.school_outlined), findsNothing);
    },
  ),
];
