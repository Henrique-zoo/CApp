/// Transporte HTTP do catálogo e da criação de Centros Acadêmicos.
///
/// As operações usam a sessão Firebase e o atestado App Check compartilhados
/// por BackendApi. O adaptador do módulo traduz as respostas em opções de uso.
library;

import 'package:dio/dio.dart';

/// Endpoints usados para preencher e enviar o formulário de CA.
final class AcademicCenterCreationApi {
  const AcademicCenterCreationApi(this._dio);

  final Dio _dio;

  /// Busca a oferta de cursos, cargos padrão e permissões da instituição.
  Future<Response<Map<String, dynamic>>> options() =>
      _dio.get('/academic-centers/creation-options', options: _authenticated());

  /// Consulta os possíveis integrantes cujo apelido contém [search].
  Future<Response<List<dynamic>>> findMembers(String search) => _dio.get(
    '/academic-centers/creation-members',
    queryParameters: {'search': search},
    options: _authenticated(),
  );

  /// Envia o JSON da criação e recebe um objeto com o UUID do novo CA.
  Future<Response<Map<String, dynamic>>> create(Map<String, Object?> body) =>
      _dio.post('/academic-centers', data: body, options: _authenticated());

  static Options _authenticated() =>
      Options(extra: const {'firebaseAuth': true, 'firebaseAppCheck': true});
}
