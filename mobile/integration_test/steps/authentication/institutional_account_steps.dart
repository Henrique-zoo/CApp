import 'package:capp/src/modules/identity/identity.dart';
import 'package:capp/src/app/app.dart';
import 'package:capp/src/modules/identity/identity_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/identity_scenario.dart';
import '../../support/step_registry.dart';

final institutionalAccountSteps = <StepDefinition>[
  identityStepWithArguments(
    r'^o curso retornado pela instituição está "([^"]+)"$',
    (s, match) {
      expect([
        'ausente',
        'nulo',
        'vazio',
        'somente em branco',
      ], contains(match[1]));
      s.useInstitutionalEvidence(
        course: null,
        institutionName: s.accountInstitution,
      );
    },
  ),
  identityStep(r'^o acesso à plataforma é concedido com limitações$', (s) {
    expect(find.byType(MainPage), findsOneWidget);
    expect(find.byType(LimitedStudentAccessNotice), findsOneWidget);
  }),
  identityStep(r'^o usuário não recebe direitos de estudante em nenhum CA$', (
    s,
  ) async {
    await s.openAcademicCenter();
    expect(find.widgetWithText(ListTile, 'Materiais'), findsNothing);
    expect(
      find.textContaining('não tem permissões de estudante em nenhum CA'),
      findsOneWidget,
    );
  }),
  pendingStep(
    r'^o aplicativo apresenta um aviso explícito de acesso limitado$',
  ),
  pendingStep(r'^o aplicativo não permite informar o curso manualmente$'),
  // -----------------------------------------
  // GIVEN / DADO
  // Preparação das condições iniciais
  // -----------------------------------------
  identityStepWithArguments(
    r'^que a instituição "([^"]+)" está cadastrada no CApp$',
    (s, match) => s.registeredInstitutions.add(match[1]!),
  ),
  identityStepWithArguments(
    r'^que a instituição "([^"]+)" não está cadastrada no CApp$',
    (s, match) => s.registeredInstitutions.remove(match[1]!),
  ),
  identityStepWithArguments(
    r'^que o estudante possui uma conta institucional válida da instituição "([^"]+)" com o e-mail "([^"]+)"$',
    (s, match) {
      final name = match[1]!;
      final h = s.harness;
      s.accountInstitution = name;
      h.ms.onSignIn = () async => h.auth.setUserId(firstAccount.firebaseUid);

      if (s.registeredInstitutions.contains(name)) {
        s.useInstitutionalEvidence(
          course: 'Ciência da Computação',
          institutionName: name,
        );
      } else {
        h.gateway.restoreFailure = const IdentityException(
          kind: IdentityFailureKind.accountNotProvisioned,
          cause: 'Conta ainda não provisionada',
          stackTrace: StackTrace.empty,
        );
        h.identity.onVerify = () async => throw const IdentityException(
          kind: IdentityFailureKind.institutionNotSupported,
          cause: 'Tenant fora do catálogo',
          stackTrace: StackTrace.empty,
        );
      }
    },
  ),
  identityStepWithArguments(
    r'^que um estudante com o e-mail "([^"]+)" realiza o primeiro acesso com conta institucional válida da instituição "([^"]+)"$',
    (s, match) {
      s.accountInstitution = match[2]!;
      expect(s.registeredInstitutions, contains(match[2]!));
      s.prepareFirstAccess();
      s.harness.identity.suggestedEmail = match[1]!;
      s.useInstitutionalEvidence(
        course: 'Ciência da Computação',
        institutionName: match[2]!,
      );
    },
  ),

  identityStepWithArguments(
    r'^a instituição "([^"]+)" reconhece essa conta como estudante$',
    (s, match) {
      expect(s.registeredInstitutions, contains(match[1]!));
      if (match[1] == s.accountInstitution) {
        s.useInstitutionalEvidence(
          course: 'Ciência da Computação',
          institutionName: match[1]!,
        );
      }
    },
  ),

  identityStepWithArguments(
    r'^a instituição "([^"]+)" não reconhece essa conta como estudante$',
    (s, match) {
      expect(s.accountInstitution, match[1]);
      s.useInstitutionalEvidence(course: null, institutionName: match[1]!);
    },
  ),

  identityStepWithArguments(
    r'^a conta informa o curso "([^"]+)"$',
    (s, match) => s.useInstitutionalEvidence(
      course: match[1]!,
      institutionName: s.accountInstitution,
    ),
  ),

  identityStep(
    r'^que um usuário possui credenciais institucionais inválidas para o e-mail "([^"]+)"$',
    (s) {
      s.failMicrosoftSignIn(IdentityFailureKind.credentialsRejected);
    },
  ),

  identityStep(
    r'^que o estudante possui uma conta institucional com o e-mail "([^"]+)" revogada pela instituição "([^"]+)"$',
    (s) {
      s.failMicrosoftSignIn(IdentityFailureKind.credentialsRejected);
    },
  ),

  identityStep(r'^o serviço de autenticação recusa o acesso dessa conta$', (s) {
    expect(s.harness.ms.onSignIn, isNotNull);
  }),

  pendingStep(r'^que o usuário possui uma conta pessoal Microsoft válida$'),

  identityStepWithArguments(
    r'^o serviço de autenticação confirma que a conta pertence à instituição "([^"]+)"$',
    (s, match) => expect(s.accountInstitution, match[1]),
  ),

  identityStep(
    r'^o serviço de autenticação está temporariamente indisponível$',
    (s) {
      s.failMicrosoftSignIn(IdentityFailureKind.serviceUnavailable);
    },
  ),
];
