/// Conteúdo do mural de notícias usado na navegação do CA ativo.
library;

import 'package:uuid/uuid.dart';

/// Texto e data de publicação usados na lista e na leitura do artigo.
typedef PublishedNews = ({
  UuidValue id,
  int revision,
  String title,
  String body,
  DateTime? publishedAt,
});

/// Consulta de notícias visíveis no mural de um Centro Acadêmico.
abstract interface class NewsFeedGateway {
  /// Carrega as notícias publicadas em [academicCenterId], da mais recente à
  /// mais antiga, conforme a ordem fornecida pelo backend.
  Future<List<PublishedNews>> listPublished(UuidValue academicCenterId);

  /// Carrega propostas pendentes para os gestores que homologam notícias.
  Future<List<PublishedNews>> listPending(UuidValue academicCenterId);

  /// Registra a decisão para a versão exibida pelo app.
  Future<void> review(PublishedNews article, bool approved);

  /// Atualiza o conteúdo e permite a nova homologação exigida pelo backend.
  Future<void> edit(UuidValue id, String title, String body);
}
