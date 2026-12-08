import 'package:capp/src/app/mentorship_dev_app.dart';
import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:capp/src/modules/mentorship/mentorship_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

/// Gateway que não atende chamadas: a tela de teste só precisa ser montada.
class _UnusedGateway implements ProgramConfigurationGateway {
  @override
  Future<List<MentorshipProgram>> listPrograms(String caId) async => [];

  // A primeira aba lê o programa ao abrir; a falha evita um carregamento
  // eterno quando o teste informa um programa.
  @override
  Future<MentorshipProgram> read(String programId) async =>
      throw const ProgramConfigurationFailure(
        ProgramConfigurationFailureReason.unavailable,
      );

  @override
  dynamic noSuchMethod(Invocation invocation) =>
      throw UnimplementedError('${invocation.memberName}');
}

/// Gateway de participação que responde sem programas nem participantes.
class _EmptyParticipationGateway implements ParticipationGateway {
  @override
  Future<List<OpenProgram>> programHistory(String caId) async => [];

  final opened = <String>[];

  @override
  Future<List<OpenProgram>> listOpenPrograms(String caId) async {
    opened.add(caId);
    return const [];
  }

  @override
  Future<List<ParticipantSummary>> listParticipants(
    String programId, {
    ParticipantRole? role,
    ParticipantStatus? status,
  }) async => const [];

  @override
  dynamic noSuchMethod(Invocation invocation) =>
      throw UnimplementedError('${invocation.memberName}');
}

/// Gateway de pareamento que responde sem vínculos.
class _EmptyPairingGateway implements PairingGateway {
  final listed = <String>[];

  @override
  Future<List<PairingSummary>> list(
    String programId, {
    PairingStatus? status,
  }) async {
    listed.add(programId);
    return const [];
  }

  @override
  dynamic noSuchMethod(Invocation invocation) =>
      throw UnimplementedError('${invocation.memberName}');
}

void main() {
  final pairingGateway = _EmptyPairingGateway();
  final participationGateway = _EmptyParticipationGateway();

  Widget app(DevSignIn signIn, {String? programId}) => MentorshipDevApp(
    signIn: signIn,
    service: ProgramConfigurationService(_UnusedGateway()),
    participation: ParticipationService(participationGateway),
    pairing: PairingService(pairingGateway),
    caId: '00000000-0000-0000-0000-000000000001',
    programId: programId,
  );

  testWidgets('credencial recusada mantém o formulário e mostra o motivo', (
    tester,
  ) async {
    await tester.pumpWidget(
      app(({required email, required password}) async {
        throw Exception('senha incorreta');
      }),
    );

    await tester.enterText(find.byKey(const Key('dev-email')), 'a@b.com');
    await tester.enterText(find.byKey(const Key('dev-password')), 'errada');
    await tester.tap(find.byKey(const Key('dev-submit')));
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('dev-submit')), findsOneWidget);
    expect(find.byKey(const Key('dev-error')), findsOneWidget);
    expect(find.textContaining('senha incorreta'), findsOneWidget);
    expect(find.byType(ProgramConfigurationPage), findsNothing);
  });

  testWidgets('envia e-mail e senha digitados ao login de teste', (
    tester,
  ) async {
    String? sentEmail;
    String? sentPassword;
    await tester.pumpWidget(
      app(({required email, required password}) async {
        sentEmail = email;
        sentPassword = password;
        throw Exception('interrompe após registrar as credenciais');
      }),
    );

    await tester.enterText(find.byKey(const Key('dev-email')), 'teste@x.com');
    await tester.enterText(find.byKey(const Key('dev-password')), 'segredo');
    await tester.tap(find.byKey(const Key('dev-submit')));
    await tester.pumpAndSettle();

    expect(sentEmail, 'teste@x.com');
    expect(sentPassword, 'segredo');
  });

  testWidgets('credencial aceita libera a configuração do apadrinhamento', (
    tester,
  ) async {
    await tester.pumpWidget(
      app(({required email, required password}) async {}),
    );

    await tester.enterText(find.byKey(const Key('dev-email')), 'a@b.com');
    await tester.enterText(find.byKey(const Key('dev-password')), 'certa');
    await tester.tap(find.byKey(const Key('dev-submit')));
    await tester.pump();

    expect(find.byType(ProgramConfigurationPage), findsOneWidget);
    expect(find.byKey(const Key('dev-submit')), findsNothing);
  });

  testWidgets('abas levam à participação e à gestão de participantes', (
    tester,
  ) async {
    await tester.pumpWidget(
      app(({required email, required password}) async {}),
    );
    await tester.enterText(find.byKey(const Key('dev-email')), 'a@b.com');
    await tester.enterText(find.byKey(const Key('dev-password')), 'certa');
    await tester.tap(find.byKey(const Key('dev-submit')));
    await tester.pumpAndSettle();

    expect(find.text('Configuração'), findsOneWidget);
    expect(find.text('Participação'), findsOneWidget);
    expect(find.text('Participantes'), findsOneWidget);
    expect(find.text('Pareamentos'), findsOneWidget);
    expect(find.byType(ParticipationPage), findsNothing);

    await tester.tap(find.text('Participação'));
    await tester.pumpAndSettle();

    expect(find.byType(ParticipationPage), findsOneWidget);
    expect(participationGateway.opened, [
      '00000000-0000-0000-0000-000000000001',
    ]);

    // Sem programa informado, a gestão orienta a configurar o ambiente.
    await tester.tap(find.text('Participantes'));
    await tester.pumpAndSettle();

    expect(find.byType(ParticipantsManagementPage), findsNothing);
    expect(find.textContaining('MENTORSHIP_PROGRAM_ID'), findsOneWidget);
  });

  testWidgets('aba Pareamentos orienta quando falta o programa', (
    tester,
  ) async {
    await tester.pumpWidget(
      app(({required email, required password}) async {}),
    );
    await tester.enterText(find.byKey(const Key('dev-email')), 'a@b.com');
    await tester.enterText(find.byKey(const Key('dev-password')), 'certa');
    await tester.tap(find.byKey(const Key('dev-submit')));
    await tester.pumpAndSettle();

    await tester.tap(find.text('Pareamentos'));
    await tester.pumpAndSettle();

    expect(find.byType(ManualPairingPage), findsNothing);
    expect(find.textContaining('MENTORSHIP_PROGRAM_ID'), findsOneWidget);
  });

  testWidgets('aba Pareamentos abre o pareamento manual do programa', (
    tester,
  ) async {
    await tester.pumpWidget(
      app(({required email, required password}) async {}, programId: 'p1'),
    );
    await tester.enterText(find.byKey(const Key('dev-email')), 'a@b.com');
    await tester.enterText(find.byKey(const Key('dev-password')), 'certa');
    await tester.tap(find.byKey(const Key('dev-submit')));
    await tester.pumpAndSettle();

    await tester.tap(find.text('Pareamentos'));
    await tester.pumpAndSettle();

    expect(find.byType(ManualPairingPage), findsOneWidget);
    expect(pairingGateway.listed, ['p1']);
  });
}
