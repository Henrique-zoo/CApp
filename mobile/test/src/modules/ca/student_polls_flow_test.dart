import 'package:capp/src/infrastructure/backend/ca/student_polls_api.dart';
import 'package:capp/src/modules/ca/ca_widgets.dart';
import 'package:capp/src/modules/ca/infrastructure/backend_student_polls.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:uuid/uuid.dart';

import '../../../support/http_fakes.dart';

void main() {
  testWidgets('cadastra, vota e encerra a consulta pelo transporte do CA', (
    tester,
  ) async {
    const center = UuidValue.raw('11111111-1111-4111-8111-111111111111');
    const poll = '22222222-2222-4222-8222-222222222222';
    const first = '33333333-3333-4333-8333-333333333333';
    const second = '44444444-4444-4444-8444-444444444444';
    final root = '/academic-centers/${center.uuid}/polls';
    var created = false;
    var voted = false;
    var closed = false;
    final messages = <Map<String, String>>[];

    Map<String, Object?> response() => {
      'id': poll,
      'title': 'Funcionamento da biblioteca',
      'description': 'Decidir o horário.',
      'voteModality': 'identified',
      'targetAudience': 'represented_courses',
      'eligibleToVote': true,
      'discussionAudience': 'all_students',
      'startsAt': '2020-01-01T00:00:00Z',
      'endsAt': null,
      'status': closed ? 'closed' : 'open',
      'hasVoted': voted,
      'totalVotes': voted ? 1 : 0,
      'options': [
        {'id': first, 'title': 'Estender', 'voteCount': voted ? 1 : 0},
        {'id': second, 'title': 'Manter', 'voteCount': 0},
      ],
    };
    final dio = createTestDio(
      FakeHttpAdapter((options) {
        expect(options.extra['firebaseAuth'], isTrue);
        expect(options.extra['firebaseAppCheck'], isTrue);
        if (options.method == 'GET' && options.path == root) {
          return jsonTestResponse([if (created) response()]);
        }
        if (options.method == 'GET' && options.path == '$root/$poll') {
          return jsonTestResponse(response());
        }
        if (options.method == 'POST' && options.path == root) {
          expect(options.data['options'], ['Estender', 'Manter']);
          expect(options.data['targetAudience'], 'represented_courses');
          created = true;
          return jsonTestResponse(response(), status: 201);
        }
        if (options.method == 'POST' && options.path == '$root/$poll/votes') {
          expect(options.data, {'optionId': first});
          voted = true;
          return jsonTestResponse({}, status: 201);
        }
        if (options.method == 'POST' && options.path == '$root/$poll/close') {
          closed = true;
          return jsonTestResponse(response());
        }
        if (options.method == 'GET' &&
            options.path == '$root/$poll/discussion') {
          return jsonTestResponse(messages);
        }
        if (options.method == 'POST' &&
            options.path == '$root/$poll/discussion') {
          messages.add({
            'author': 'Estudante',
            'body': options.data['body'] as String,
          });
          return jsonTestResponse({}, status: 201);
        }
        throw StateError('Rota inesperada: ${options.path}');
      }),
    );
    await tester.pumpWidget(
      MaterialApp(
        home: StudentPollsPage(
          gateway: BackendStudentPolls(StudentPollsApi(dio)),
          center: center,
          isStudent: true,
          canManage: true,
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('Nova consulta'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.widgetWithText(TextFormField, 'Título'),
      'Funcionamento da biblioteca',
    );
    await tester.enterText(
      find.widgetWithText(TextFormField, 'Opções de voto'),
      'Estender\nManter',
    );
    final courseToggle = find.text('Somente cursos representados pelo CA');
    final formScroll = find
        .descendant(
          of: find.byType(ListView),
          matching: find.byType(Scrollable),
        )
        .first;
    await tester.scrollUntilVisible(courseToggle, 150, scrollable: formScroll);
    await tester.pumpAndSettle();
    await tester.tap(courseToggle);
    final submit = find.text('Cadastrar consulta');
    await tester.scrollUntilVisible(submit, 150, scrollable: formScroll);
    await tester.pumpAndSettle();
    await tester.tap(submit);
    await tester.pumpAndSettle();

    await tester.tap(find.text('Funcionamento da biblioteca'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Estender'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Confirmar voto'));
    await tester.pumpAndSettle();
    expect(find.text('Seu voto está registrado.'), findsOneWidget);

    await tester.pageBack();
    await tester.pumpAndSettle();
    await tester.tap(find.text('Funcionamento da biblioteca'));
    await tester.pumpAndSettle();
    expect(find.text('Confirmar voto'), findsNothing);
    await tester.tap(find.text('Encerrar votação'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Encerrar'));
    await tester.pumpAndSettle();
    expect(find.text('Total de votos registrados: 1'), findsOneWidget);
    await tester.tap(find.text('Abrir discussão'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byType(TextField),
      'Vamos discutir os próximos passos.',
    );
    await tester.tap(find.byTooltip('Enviar mensagem'));
    await tester.pumpAndSettle();
    expect(find.text('Vamos discutir os próximos passos.'), findsOneWidget);
  });
}
