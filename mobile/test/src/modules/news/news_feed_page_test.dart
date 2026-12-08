import 'dart:async';

import 'package:capp/src/modules/news/news.dart';
import 'package:capp/src/modules/news/news_widgets.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:uuid/uuid.dart';

const _center = UuidValue.raw('11111111-1111-4111-8111-111111111111');

final class _NewsFeed implements NewsFeedGateway {
  final pending = Completer<List<PublishedNews>>();
  int publishedCalls = 0;

  @override
  Future<List<PublishedNews>> listPublished(UuidValue academicCenterId) async {
    publishedCalls++;
    return [
      (
        id: const UuidValue.raw('22222222-2222-4222-8222-222222222222'),
        revision: 1,
        title: 'Notícia publicada',
        body: 'Conteúdo da notícia.',
        publishedAt: DateTime.utc(2026, 12, 1),
        shared: false,
      ),
    ];
  }

  @override
  Future<List<PublishedNews>> listPending(UuidValue academicCenterId) =>
      pending.future;

  @override
  Future<void> edit(UuidValue id, String title, String body) async {}

  @override
  Future<void> review(PublishedNews article, bool approved) async {}
}

void main() {
  testWidgets('limpa as publicadas enquanto carrega a fila de homologação', (
    tester,
  ) async {
    final gateway = _NewsFeed();
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: NewsFeedPage(
            gateway: gateway,
            academicCenterId: _center,
            canReview: true,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.text('Notícia publicada'), findsOneWidget);

    await tester.tap(find.text('Ver pendentes de homologação'));
    await tester.pump();
    expect(find.text('Notícia publicada'), findsNothing);
    expect(find.byType(CircularProgressIndicator), findsOneWidget);

    gateway.pending.complete([]);
    await tester.pumpAndSettle();
    expect(find.text('Nenhuma notícia pendente.'), findsOneWidget);
  });

  testWidgets('preserva a leitura ao cancelar a edição da notícia', (
    tester,
  ) async {
    final gateway = _NewsFeed();
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: NewsFeedPage(
            gateway: gateway,
            academicCenterId: _center,
            onEdit: (_) async => null,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('Notícia publicada'));
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Editar notícia'));
    await tester.pumpAndSettle();

    expect(find.text('Conteúdo da notícia.'), findsOneWidget);
    expect(gateway.publishedCalls, 1);
  });
}
