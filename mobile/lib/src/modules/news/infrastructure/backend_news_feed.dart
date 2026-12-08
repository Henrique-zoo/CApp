/// Converte a resposta HTTP do mural para os dados usados na leitura.
library;

import 'package:uuid/uuid.dart';

import '../../../infrastructure/backend/news/news_api.dart';
import '../application/published_news.dart';

/// Adaptador do catálogo de notícias publicadas.
final class BackendNewsFeed implements NewsFeedGateway, NewsSharingGateway {
  const BackendNewsFeed(this._api);

  final NewsApi _api;

  @override
  Future<List<PublishedNews>> listPublished(UuidValue academicCenterId) =>
      _list(academicCenterId, pendingReview: false);

  @override
  Future<List<PublishedNews>> listPending(UuidValue academicCenterId) =>
      _list(academicCenterId, pendingReview: true);

  Future<List<PublishedNews>> _list(
    UuidValue ca, {
    required bool pendingReview,
  }) async {
    final response = await _api.list(ca.uuid, pendingReview: pendingReview);
    return response.data!.cast<Map<String, dynamic>>().map((article) {
      final publishedAt = article['published_at'] as String?;

      return (
        id: UuidValue.withFormatValidation(article['id'] as String),
        revision: article['revision'] as int,
        title: article['title'] as String,
        body: article['body'] as String,
        shared: article['ca_id'] != null && article['ca_id'] != ca.uuid,
        publishedAt: publishedAt == null ? null : DateTime.parse(publishedAt),
      );
    }).toList();
  }

  @override
  Future<void> share(PublishedNews article, UuidValue target) =>
      _api.share(article.id.uuid, target.uuid, article.revision);

  @override
  Future<List<PendingNewsShare>> pendingShares(UuidValue center) async {
    final data = (await _api.pendingShares(center.uuid)).data!;
    return [
      for (final item in data.cast<Map<String, dynamic>>())
        (
          id: UuidValue.withFormatValidation(item['id'] as String),
          revision: item['revision'] as int,
          source: item['source'] as String,
          title: item['title'] as String,
          body: item['body'] as String,
        ),
    ];
  }

  @override
  Future<void> decideShare(
    UuidValue center,
    PendingNewsShare share,
    bool approved,
  ) => _api.decideShare(center.uuid, share.id.uuid, share.revision, approved);

  @override
  Future<void> review(PublishedNews article, bool approved) =>
      _api.review(article.id.uuid, article.revision, approved);

  @override
  Future<void> edit(UuidValue id, String title, String body) =>
      _api.edit(id.uuid, title, body);
}
