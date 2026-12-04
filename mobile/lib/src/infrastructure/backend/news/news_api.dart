/// Transporte HTTP das operações editoriais de notícias.
///
/// A identidade do autor vem da credencial Firebase no transporte. A requisição
/// informa o CA, o conteúdo e o destino editorial.
library;

import 'package:dio/dio.dart';

/// Cliente do endpoint de criação de notícias.
final class NewsApi {
  const NewsApi(this._dio);

  final Dio _dio;

  /// Envia o JSON de criação. O chamador pode ignorar a representação gravada.
  Future<void> create(Map<String, Object?> body) => _dio.post<void>(
    '/news',
    data: body,
    options: Options(
      extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
    ),
  );
}
