/// Contrato editorial usado para criar uma notícia de um CA.
///
/// A composição fornece o CA de destino. O servidor confere a permissão da
/// conta para enviar a proposta ou publicar a notícia.
library;

import 'package:uuid/uuid.dart';

/// Identificação do CA escolhido no formulário de notícia.
typedef NewsCenter = ({UuidValue id, String name});

/// Conteúdo e destino de uma nova notícia.
typedef NewsDraft = ({
  UuidValue academicCenterId,
  String title,
  String body,
  bool publishDirectly,
});

/// Entrada de criação disponível para o formulário editorial.
abstract interface class NewsCreationGateway {
  /// Grava [draft] como proposta para homologação ou notícia publicada, conforme solicitado.
  Future<void> create(NewsDraft draft);
}

/// Mensagem pública de uma tentativa de gravar uma notícia.
final class NewsCreationFailure implements Exception {
  const NewsCreationFailure(this.message);

  final String message;
}
