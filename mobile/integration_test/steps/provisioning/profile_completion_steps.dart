/// Preenche e valida os dados complementares pela interface real.
///
/// Os passos verificam qual etapa o usuário vê e quais dados o controlador
/// envia à API e à porta de credenciais durante a conclusão do perfil.
library;

import 'package:capp/src/app/app.dart';
import 'package:capp/src/modules/identity/identity.dart';
import 'package:capp/src/modules/identity/identity_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/identity_scenario.dart';
import '../../support/step_registry.dart';

final profileCompletionSteps = <StepDefinition>[
  identityStep(
    r'^o Firebase usa o e-mail escolhido para a credencial interna$',
    (s) {
      expect(s.harness.accounts.linkEmail, chosenEmail);
    },
  ),
  identityStep(
    r'^que seu perfil interno está completo e possui uma credencial de e-mail e senha vinculada$',
    (s) {
      expect(s.harness.gateway.user.status, InternalUserStatus.active);
      expect(s.harness.accounts.hasPassword, isTrue);
    },
  ),
  identityStep(
    r'^o sistema provisiona uma única conta interna com status Incomplete$',
    (s) {
      expect(s.harness.identity.calls, 1);
      final state = s.harness.controller.state as SessionSignedIn;
      expect(state.user!.status, InternalUserStatus.incomplete);
      expect(s.harness.users.values.keys, [firstAccount.firebaseUid]);
    },
  ),
  identityStep(
    r'^a primeira etapa da conclusão pede apelido, período atual do curso e semestre de ingresso na instituição$',
    (s) {
      for (final label in [nicknameLabel, semesterLabel, entrySemesterLabel]) {
        expect(s.field(label), findsOneWidget);
      }
    },
  ),
  identityStep(
    r'^a segunda etapa pede e-mail de entrada, senha e confirmação da senha$',
    (s) async {
      await s.fillAcademicData();
      await s.advance();
      for (final label in [emailLabel, passwordLabel, confirmPasswordLabel]) {
        expect(s.field(label), findsOneWidget);
      }
    },
  ),
  identityStep(r'^o acesso à área principal aguarda a conclusão do perfil$', (
    s,
  ) {
    expect(s.harness.controller.state.access, SessionAccess.profileRequired);
    expect(find.byType(MainPage), findsNothing);
  }),
  identityStep(
    r'^que a conta foi provisionada como Incomplete após a confirmação institucional$',
    (s) async {
      await s.launch(incomplete: true, firstAccess: true);
      await s.tapText('Entrar com Microsoft');
      expect(s.harness.identity.calls, 1);
      expect(s.harness.controller.state.access, SessionAccess.profileRequired);
    },
  ),
  identityStep(r'^o usuário abre o formulário de conclusão do cadastro$', (s) {
    expect(find.byType(ProfileCompletionPage), findsOneWidget);
  }),
  identityStep(
    r'^a primeira etapa pede apelido, período atual do curso e semestre de ingresso na instituição$',
    (s) {
      for (final label in [nicknameLabel, semesterLabel, entrySemesterLabel]) {
        expect(s.field(label), findsOneWidget);
      }
    },
  ),
  identityStep(
    r'^apresenta nome e curso confirmados pelo Graph em campos de texto$',
    (s) {
      expect(
        s.input('Nome completo').controller!.text,
        s.harness.proof.profile.name,
      );
      expect(s.input('Curso').controller!.text, 'Engenharia de Software');
      expect(s.input('Curso').readOnly, isTrue);
    },
  ),
  identityStep(r'^só permite completar o nome quando o Graph não o informou$', (
    s,
  ) {
    expect(s.input('Nome completo').readOnly, isTrue);
  }),
  identityStep(r'^não pede as credenciais internas$', (s) {
    expect(s.field(emailLabel), findsNothing);
    expect(s.field(passwordLabel), findsNothing);
  }),
  identityStep(r'^ele informa dados acadêmicos válidos e avança$', (s) async {
    await s.fillAcademicData();
    await s.advance();
  }),
  identityStep(
    r'^o mesmo formulário muda para a segunda etapa sem abrir outra tela$',
    (s) {
      expect(
        s.tester.state(find.byType(ProfileCompletionPage)),
        same(s.firstStage),
      );
      expect(find.text('Dados de acesso'), findsOneWidget);
    },
  ),
  identityStep(
    r'^passa a pedir e-mail de entrada, senha e confirmação da senha$',
    (s) {
      for (final label in [emailLabel, passwordLabel, confirmPasswordLabel]) {
        expect(s.field(label), findsOneWidget);
      }
    },
  ),
  identityStep(r'^o e-mail institucional aparece como sugestão editável$', (s) {
    final field = s.input(emailLabel);
    expect(field.controller!.text, institutionalEmail);
    expect(field.readOnly, isFalse);
  }),
  identityStep(r'^a conta permanece Incomplete até concluir a segunda etapa$', (
    s,
  ) {
    expect(s.harness.controller.state.access, SessionAccess.profileRequired);
    expect(s.harness.gateway.completedProfile, isNull);
    expect(s.harness.accounts.linkEmail, isNull);
    expect(find.byType(MainPage), findsNothing);
  }),
  identityStep(
    r'^ele escolhe outro e-mail e define sua senha interna$',
    (s) => s.editCredentials(),
  ),
  identityStep(
    r'^confirma a conclusão do cadastro$',
    (s) => s.tapText('Concluir cadastro'),
  ),
  identityStep(
    r'^escolhe concluir o cadastro sem vincular e-mail e senha$',
    (s) => s.tapText('Pular e concluir'),
  ),
  identityStep(
    r'^a credencial interna é vinculada ao mesmo usuário Firebase$',
    (s) {
      expect(s.harness.accounts.linkUid, firstAccount.firebaseUid);
      expect(s.harness.auth.currentUserId, firstAccount.firebaseUid);
    },
  ),
  identityStep(
    r'^o aplicativo envia os dados obrigatórios e recebe o perfil ativo$',
    (s) {
      final command = s.harness.gateway.completedProfile;
      expect(command?.nickname, 'Meu apelido');
      expect(command?.currentSemester, 4);
      expect(command?.institutionEntrySemester, '2023.2');
      expect(command?.favoriteAcademicCenterId, isNull);
      final state = s.harness.controller.state as SessionSignedIn;
      expect(state.user?.id, s.originalAccount.id);
      expect(state.user?.status, InternalUserStatus.active);
    },
  ),
  identityStep(r'^o usuário pode entrar na área principal$', (s) {
    expect(find.byType(MainPage), findsOneWidget);
  }),
  identityStep(
    r'^que o usuário está na primeira etapa da conclusão do cadastro$',
    (s) async {
      await s.launch(signedIn: true, incomplete: true);
      expect(s.field(nicknameLabel), findsOneWidget);
    },
  ),
  identityStep(
    r'^ele tenta avançar sem um apelido válido, com período zero ou ingresso fora do formato AAAA\.1 ou AAAA\.2$',
    (s) async {
      await s.tester.enterText(s.field(semesterLabel), '0');
      await s.tester.enterText(s.field(entrySemesterLabel), '2023.3');
      await s.advance();
    },
  ),
  identityStep(r'^o aplicativo indica os campos inválidos$', (s) {
    expect(find.text('Informe um apelido.'), findsOneWidget);
    expect(find.text('Informe um período a partir de 1.'), findsOneWidget);
    expect(find.text('Use o formato AAAA.1 ou AAAA.2.'), findsOneWidget);
  }),
  identityStep(r'^não abre a etapa de e-mail e senha$', (s) {
    expect(find.text('Dados de acesso'), findsNothing);
    expect(s.harness.gateway.completedProfile, isNull);
    expect(s.harness.controller.state.access, SessionAccess.profileRequired);
  }),
  identityStep(r'^nenhuma credencial interna é vinculada$', (s) {
    expect(s.harness.accounts.linkEmail, isNull);
    expect(s.harness.accounts.hasPassword, isFalse);
  }),
  identityStep(
    r'^que o usuário avançou à segunda etapa com dados acadêmicos válidos$',
    (s) async {
      await s.launch(signedIn: true, incomplete: true);
      await s.fillAcademicData();
      await s.advance();
    },
  ),
  identityStep(
    r'^editou o e-mail de entrada e começou a preencher a senha$',
    (s) => s.editCredentials(),
  ),
  identityStep(r'^ele volta à primeira etapa$', (s) async {
    await s.tester.tap(find.byType(BackButton));
    await s.tester.pumpAndSettle();
  }),
  identityStep(
    r'^os dados acadêmicos preenchidos continuam disponíveis para edição$',
    (s) {
      expect(s.input(nicknameLabel).controller!.text, 'Meu apelido');
      expect(s.input(semesterLabel).controller!.text, '4');
      expect(s.input(entrySemesterLabel).controller!.text, '2023.2');
    },
  ),
  identityStep(r'^ele revisa esses dados e avança novamente$', (s) async {
    await s.tester.enterText(s.field(semesterLabel), '5');
    await s.advance();
  }),
  identityStep(r'^o e-mail escolhido é preservado$', (s) {
    expect(s.input(emailLabel).controller!.text, chosenEmail);
  }),
  identityStep(r'^os campos de senha e confirmação estão vazios$', (s) {
    expect(s.input(passwordLabel).controller!.text, isEmpty);
    expect(s.input(confirmPasswordLabel).controller!.text, isEmpty);
  }),
  identityStep(r'^a conclusão usará os dados acadêmicos revisados$', (s) async {
    await s.editCredentials();
    await s.tapText('Concluir cadastro');
    expect(s.harness.gateway.completedProfile?.currentSemester, 5);
  }),
  identityStep(
    r'^que o Graph retornou nome nulo e curso válido para um estudante confirmado$',
    (s) async {
      await s.launch(signedIn: true, incomplete: true, institutionalName: null);
      expect(s.input('Nome completo').readOnly, isFalse);
      expect(s.input('Curso').controller!.text, 'Engenharia de Software');
    },
  ),
  identityStep(r'^ele informa seu nome e conclui seu cadastro$', (s) async {
    await s.tester.enterText(s.field('Nome completo'), 'Nome declarado');
    await s.fillAcademicData();
    await s.advance();
    await s.tapText('Pular e concluir');
  }),
  identityStep(r'^os complementos são guardados em seu perfil CApp$', (s) {
    expect(s.harness.gateway.completedProfile?.name, 'Nome declarado');
    expect(
      s.harness.users.values[firstAccount.firebaseUid]?.name,
      'Nome declarado',
    );
  }),
  identityStep(
    r'^a evidência institucional preserva os valores nulos do Graph$',
    (s) {
      final state = s.harness.controller.state as SessionSignedIn;
      expect(state.verification!.profile.name, isNull);
    },
  ),
  identityStep(
    r'^os complementos são apresentados como informados pelo usuário$',
    (s) async {
      await s.openAccount();
      expect(find.text('Nome declarado'), findsOneWidget);
      expect(find.text('Informado por você'), findsOneWidget);
    },
  ),
  pendingStep(r'^que o Graph retornou nome e curso não nulos$'),
  pendingStep(
    r'^uma requisição tenta substituir esses dados por complementos$',
  ),
  pendingStep(r'^a atualização é recusada$'),
  pendingStep(r'^os dados institucionais são preservados$'),
  identityStep(
    r'^que o semestre civil corrente é 2026\.2$',
    (s) => s.launch(
      signedIn: true,
      incomplete: true,
      profileDate: DateTime(2026, 11, 12),
    ),
  ),
  identityStep(
    r'^o usuário informa que está no quarto período do curso$',
    (s) => s.tester.enterText(s.field(semesterLabel), '4'),
  ),
  identityStep(r'^o ingresso sugerido é 2025\.1$', (s) {
    expect(s.input(entrySemesterLabel).controller!.text, '2025.1');
  }),
  identityStep(r'^ele ajusta manualmente o ingresso e muda o período atual$', (
    s,
  ) async {
    await s.tester.enterText(s.field(entrySemesterLabel), '2021.2');
    await s.tester.enterText(s.field(semesterLabel), '5');
  }),
  identityStep(r'^o ingresso informado manualmente é preservado$', (s) {
    expect(s.input(entrySemesterLabel).controller!.text, '2021.2');
  }),
];
