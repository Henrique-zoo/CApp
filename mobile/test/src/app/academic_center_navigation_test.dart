/// Exercita os dados e as rotas que passam a compor Início, Notícias e CA.
library;

import 'dart:async';

import 'package:capp/src/app/academic_center_home.dart';
import 'package:capp/src/app/election_workspace.dart';
import 'package:capp/src/infrastructure/backend/ca/academic_center_mandates_api.dart';
import 'package:capp/src/modules/ca/infrastructure/backend_current_mandate.dart';
import 'package:capp/src/modules/ca/ca_widgets.dart';
import 'package:capp/src/modules/elections/elections.dart';
import 'package:capp/src/modules/mentorship/mentorship.dart';
import 'package:capp/src/modules/news/news.dart';
import 'package:capp/src/modules/news/news_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:uuid/uuid.dart';

import '../../support/http_fakes.dart';

const _first = UuidValue.raw('00000000-0000-0000-0000-000000000031');
const _second = UuidValue.raw('00000000-0000-0000-0000-000000000032');

void main() {
  testWidgets('abre o histórico pelo CA e mostra a composição anterior', (
    tester,
  ) async {
    final dio = createTestDio(
      FakeHttpAdapter((options) {
        expect(
          options.path,
          '/academic-centers/${_first.uuid}/mandates/history',
        );
        expect(options.extra['firebaseAuth'], isTrue);
        expect(options.extra['firebaseAppCheck'], isTrue);
        return jsonTestResponse([
          {
            'title': 'Gestão anterior Ada',
            'startDate': '2024-01-01',
            'endDate': '2025-01-01',
            'members': [
              {
                'name': 'Ada',
                'role': 'Presidente',
                'leftAt': '2024-08-02T12:00:00Z',
              },
            ],
          },
        ]);
      }),
    );
    final gateway = BackendCurrentMandate(AcademicCenterMandatesApi(dio));
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: AcademicCenterPage(
            mandateHistory: (_) =>
                MandateHistoryPage(load: () => gateway.history(_first)),
          ),
        ),
      ),
    );
    await tester.tap(find.text('Histórico de gestões'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Gestão anterior Ada'));
    await tester.pumpAndSettle();
    expect(find.text('Ada'), findsOneWidget);
    expect(find.text('Presidente'), findsOneWidget);
    expect(find.textContaining('Saída em'), findsOneWidget);
  });

  testWidgets('troca o conteúdo do CA abaixo da identificação', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: AcademicCenterPage(
            name: 'Centro Acadêmico de Estatística',
            acronym: 'CAEST',
            courses: const ['Estatística'],
            elections: (_) => const _ListViewFixture('Histórico eleitoral'),
            mentorship: (_) =>
                const _ListViewFixture('Histórico de apadrinhamento'),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Eleições'));
    await tester.pumpAndSettle();
    expect(find.text('Histórico eleitoral'), findsOneWidget);
    expect(find.text('Centro Acadêmico de Estatística'), findsOneWidget);

    await tester.tap(find.text('Apadrinhamento'));
    await tester.pumpAndSettle();
    expect(find.text('Histórico de apadrinhamento'), findsOneWidget);
  });

  testWidgets('gestão confirma indicação e a comissão configura a preparação', (
    tester,
  ) async {
    UuidValue? designation;
    Future<void> mount({bool manager = false, bool commission = false}) =>
        tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: ElectionWorkspace(
                key: ValueKey((manager, commission)),
                account: commission ? _second : _first,
                loadElections: () async => [],
                loadPreparations: () async => [
                  if (designation case final id?)
                    (
                      id: id,
                      representative: 'Beatriz',
                      canConfigure: commission,
                    ),
                ],
                findMembers: (_) async => [(id: _second, nickname: 'Beatriz')],
                designate: manager
                    ? (id, account) async {
                        expect(account, _second);
                        designation = id;
                      }
                    : null,
                configure: (_, _) async {},
                open: (_, _) {},
              ),
            ),
          ),
        );

    await mount(manager: true);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Indicar comissão eleitoral'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'Beatriz');
    await tester.tap(find.byTooltip('Buscar integrantes'));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(ListTile, 'Beatriz'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Confirmar indicação'));
    await tester.pumpAndSettle();
    expect(designation, isNotNull);
    expect(find.text('Aguardando configuração'), findsOneWidget);
    expect(find.text('Configurar eleição'), findsNothing);

    await mount(commission: true);
    await tester.pumpAndSettle();
    expect(find.text('Indicar comissão eleitoral'), findsNothing);
    await tester.tap(find.text('Configurar eleição'));
    await tester.pumpAndSettle();
    expect(find.text('Início da votação'), findsOneWidget);
    expect(find.text('Adicionar chapa'), findsOneWidget);
  });

  testWidgets('Início destaca a votação aberta e abre o programa do CA', (
    tester,
  ) async {
    final now = DateTime.now();
    final yesterday = now.subtract(const Duration(days: 1));
    final tomorrow = now.add(const Duration(days: 1));
    final active = (
      id: _first,
      status: 'published',
      startsAt: yesterday,
      endsAt: tomorrow,
    );
    final closed = (
      id: _second,
      status: 'closed',
      startsAt: yesterday,
      endsAt: tomorrow,
    );
    final future = (
      id: _second,
      status: 'published',
      startsAt: tomorrow,
      endsAt: tomorrow.add(const Duration(days: 1)),
    );
    ElectionSummary? openedElection;
    var openedMentorship = false;

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: AcademicCenterHome(
            loadElections: () async => [closed, active, future],
            loadPrograms: () async => [
              OpenProgram(
                id: _second.uuid,
                caId: _first.uuid,
                name: 'Padrinhos de Computação',
                mentorsPerMentee: 1,
                allowOtherCourses: false,
                startsAt: yesterday,
                endsAt: tomorrow,
              ),
            ],
            openElection: (_, election) => openedElection = election,
            openMentorship: (_) => openedMentorship = true,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    final vote = find.text('Votação em andamento');
    expect(vote, findsOneWidget);
    await tester.tap(vote);
    expect(openedElection, active);

    await tester.tap(find.text('Padrinhos de Computação'));
    expect(openedMentorship, isTrue);
  });

  testWidgets('página do CA apresenta a gestão e abre a FAQ e as contas', (
    tester,
  ) async {
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: AcademicCenterPage(
            name: 'Centro de Computação',
            acronym: 'CACC',
            loadMandate: () async => (
              title: 'Gestão Ada',
              startDate: DateTime(2026, 1),
              endDate: DateTime(2027, 1),
              members: [(name: 'Ada Lovelace', role: 'Presidente')],
            ),
            faq: (_) => const Text('Como usar o espaço do CA?'),
            finances: (_) => const Text('Lançamentos do CA'),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Centro de Computação'), findsOneWidget);
    expect(find.text('Gestão Ada'), findsOneWidget);
    expect(find.text('Ada Lovelace'), findsOneWidget);
    expect(find.text('Presidente'), findsOneWidget);

    await tester.tap(find.text('FAQ'));
    await tester.pumpAndSettle();
    expect(find.text('Como usar o espaço do CA?'), findsOneWidget);

    await tester.tap(find.text('Prestação de contas'));
    await tester.pumpAndSettle();
    expect(find.text('Lançamentos do CA'), findsOneWidget);

    await tester.tap(find.text('Gestão'));
    await tester.pumpAndSettle();
    expect(find.text('Ada Lovelace'), findsOneWidget);
  });

  testWidgets('mural abre o artigo e troca de CA sem exibir notícias antigas', (
    tester,
  ) async {
    final gateway = _NewsFeed();
    Future<void> show(UuidValue center) => tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: NewsFeedPage(gateway: gateway, academicCenterId: center),
        ),
      ),
    );

    await show(_first);
    gateway.requests[_first]!.complete([
      (
        id: _second,
        revision: 1,
        title: 'Feira de cursos',
        body: 'Veja a programação',
        publishedAt: null,
        shared: false,
      ),
    ]);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Feira de cursos'));
    await tester.pumpAndSettle();
    expect(find.text('Veja a programação'), findsOneWidget);

    await tester.pageBack();
    await tester.pumpAndSettle();
    await show(_second);
    expect(find.text('Feira de cursos'), findsNothing);
    expect(find.byType(CircularProgressIndicator), findsOneWidget);

    gateway.requests[_second]!.complete([]);
    await tester.pumpAndSettle();
    expect(find.text('Nenhuma notícia publicada neste CA.'), findsOneWidget);
    expect(gateway.requests.keys, [_first, _second]);
  });
}

final class _NewsFeed implements NewsFeedGateway {
  @override
  Future<List<PublishedNews>> listPending(UuidValue academicCenterId) async =>
      [];
  @override
  Future<void> edit(UuidValue id, String title, String body) async {}
  @override
  Future<void> review(PublishedNews article, bool approved) async {}

  final requests = <UuidValue, Completer<List<PublishedNews>>>{};

  @override
  Future<List<PublishedNews>> listPublished(UuidValue academicCenterId) =>
      requests.putIfAbsent(academicCenterId, Completer.new).future;
}

class _ListViewFixture extends StatelessWidget {
  const _ListViewFixture(this.label);

  final String label;

  @override
  Widget build(BuildContext context) => ListView(children: [Text(label)]);
}
