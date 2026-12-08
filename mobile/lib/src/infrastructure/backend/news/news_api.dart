/// Transporte HTTP da leitura e das operações editoriais de notícias.
///
/// A identidade do autor vem da credencial Firebase no transporte. A requisição
/// informa o CA, o conteúdo e o destino editorial.
library;

import 'package:dio/dio.dart';

/// Cliente dos endpoints de consulta e criação de notícias.
final class NewsApi {
  const NewsApi(this._dio);

  final Dio _dio;

  Options _authenticated() =>
      Options(extra: const {'firebaseAuth': true, 'firebaseAppCheck': true});

  Future<void> share(String id, String target, int revision) => _dio.post<void>(
    '/news/$id/shares',
    data: {'target_ca_id': target, 'revision': revision},
    options: _authenticated(),
  );

  Future<Response<List<dynamic>>> pendingShares(String center) => _dio.get(
    '/academic-centers/$center/news-shares',
    options: _authenticated(),
  );

  Future<void> decideShare(
    String center,
    String share,
    int revision,
    bool approved,
  ) => _dio.post<void>(
    '/academic-centers/$center/news-shares/$share',
    data: {'revision': revision, 'approved': approved},
    options: _authenticated(),
  );

  /// Lista os artigos publicados no mural do CA identificado pelo UUID.
  Future<Response<List<dynamic>>> list(
    String academicCenterId, {
    bool pendingReview = false,
  }) => _dio.get(
    '/news',
    queryParameters: {
      'ca_id': academicCenterId,
      if (pendingReview) 'pending_review': true,
    },
    options: Options(
      extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
    ),
  );

  /// Homologa ou rejeita uma revisão usando o transporte autenticado.
  Future<void> review(String id, int revision, bool approved) =>
      _dio.post<void>(
        '/news/$id/review',
        data: {'revision': revision, 'approved': approved},
        options: Options(
          extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
        ),
      );

  /// Envia a atualização de uma notícia para o fluxo editorial.
  Future<void> edit(String id, String title, String body) => _dio.put<void>(
    '/news/$id',
    data: {'title': title, 'body': body},
    options: Options(
      extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
    ),
  );

  /// Envia o JSON de criação. O chamador pode ignorar a representação gravada.
  Future<void> create(Map<String, Object?> body) => _dio.post<void>(
    '/news',
    data: body,
    options: Options(
      extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
    ),
  );
}
