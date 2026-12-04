/// Publica ou envia uma proposta de notícia pelo transporte autenticado do CApp.
///
/// O adaptador envia o CA escolhido e a intenção editorial em uma única
/// chamada. A autorização e a mudança de estado ficam a cargo do servidor.
library;

import 'package:dio/dio.dart';

import '../../../infrastructure/backend/news/news_api.dart';
import '../application/news_creation.dart';

/// Adaptador do endpoint de criação de notícias.
final class BackendNewsCreation implements NewsCreationGateway {
  const BackendNewsCreation(this._api);

  final NewsApi _api;

  @override
  Future<void> create(NewsDraft draft) async {
    try {
      await _api.create({
        'ca_id': draft.academicCenterId.uuid,
        'title': draft.title,
        'body': draft.body,
        'publish_directly': draft.publishDirectly,
        'submit_for_review': !draft.publishDirectly,
      });
    } on DioException catch (error) {
      final response = error.response;
      final data = response?.data;
      final message = switch (response?.statusCode) {
        403 when draft.publishDirectly => 'Você não pode publicar diretamente neste CA. Envie a notícia para homologação.',
        403 => 'Não é possível enviar uma notícia a este CA com sua conta.',
        422 when data is Map && data['error'] is String =>
          data['error'] as String,
        _ => 'Não foi possível criar a notícia. Tente novamente.',
      };
      throw NewsCreationFailure(message);
    }
  }
}
