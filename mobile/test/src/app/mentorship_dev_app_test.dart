import 'package:capp/src/app/mentorship_dev_app.dart';
import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:capp/src/modules/mentorship/mentorship_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

/// Gateway que não atende chamadas: a tela de teste só precisa ser montada.
class _UnusedGateway implements ProgramConfigurationGateway {
  @override
  dynamic noSuchMethod(Invocation invocation) =>
      throw UnimplementedError('${invocation.memberName}');
}

void main() {
  Widget app(DevSignIn signIn) => MentorshipDevApp(
    signIn: signIn,
    service: ProgramConfigurationService(_UnusedGateway()),
    caId: '00000000-0000-0000-0000-000000000001',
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
}
