/// Cliente de protocolo da configuração do programa de apadrinhamento (§ 9.4).
///
/// Implementa os cinco endpoints do módulo `mentorship` do backend. Pertence ao
/// transporte compartilhado: conhece caminho, corpo, política de status e DTOs,
/// mas não decide o que uma resposta significa para o gestor.
///
/// ## Rotas
///
/// | Operação | Requisição | Sucesso |
/// | --- | --- | --- |
/// | [createProgram] | `POST /ca/{caId}/mentorship/programs` | 201 |
/// | [readConfiguration] | `GET /mentorship/programs/{id}/configuration` | 200 |
/// | [configureProgram] | `PUT /mentorship/programs/{id}/configuration` | 200 |
/// | [openProgram] | `POST /mentorship/programs/{id}/open` | 200 |
/// | [closeProgram] | `POST /mentorship/programs/{id}/close` | 200 |
///
/// Todas as operações marcam Firebase Auth e App Check para os interceptors do
/// transporte e aceitam somente o status de sucesso listado. Corpos de respostas
/// rejeitadas continuam disponíveis em [DioException] para o gateway do módulo,
/// que traduz o envelope `ApiError` (403, 404, 400, 409 e 422) em falhas de
/// aplicação. Este cliente não repete requisições, não persiste dados e não
/// interpreta estado do programa.
library;

import 'package:dio/dio.dart';
import 'package:uuid/uuid.dart';

import 'dto/configured_program_response.dart';
import 'dto/program_configuration_request.dart';
import 'dto/program_response.dart';

/// Endpoints HTTP do apadrinhamento definidos pelo backend.
final class MentorshipApi {
  /// Cria o cliente com um transporte configurado para autenticação Firebase.
  /// Não altera a URL nem instala interceptors.
  const MentorshipApi(this._dio);

  final Dio _dio;

  /// Cria um programa em rascunho para o CA [caId] com a [request] inicial.
  ///
  /// Retorna o programa criado (HTTP 201). Lança [DioException] para falhas de
  /// transporte ou status inesperado e [FormatException] se o corpo não for um
  /// objeto JSON; falhas de campo propagam da desserialização checked.
  Future<ProgramResponse> createProgram(
    UuidValue caId,
    ProgramConfigurationRequest request, {
    CancelToken? cancelToken,
  }) async => ProgramResponse.fromJson(
    await _send(
      'POST',
      '/ca/${_id(caId)}/mentorship/programs',
      expectedStatus: 201,
      data: request.toJson(),
      cancelToken: cancelToken,
    ),
  );

  /// Lê configuração e estado do programa [programId].
  Future<ProgramResponse> readConfiguration(
    UuidValue programId, {
    CancelToken? cancelToken,
  }) async => ProgramResponse.fromJson(
    await _send(
      'GET',
      '/mentorship/programs/${_id(programId)}/configuration',
      cancelToken: cancelToken,
    ),
  );

  /// Substitui a configuração do programa [programId] por [request].
  ///
  /// Retorna o programa gravado e o efeito da mudança. A substituição é
  /// completa: `endsAt` nulo remove o término da vigência.
  Future<ConfiguredProgramResponse> configureProgram(
    UuidValue programId,
    ProgramConfigurationRequest request, {
    CancelToken? cancelToken,
  }) async => ConfiguredProgramResponse.fromJson(
    await _send(
      'PUT',
      '/mentorship/programs/${_id(programId)}/configuration',
      data: request.toJson(),
      cancelToken: cancelToken,
    ),
  );

  /// Abre um programa em rascunho.
  Future<ProgramResponse> openProgram(
    UuidValue programId, {
    CancelToken? cancelToken,
  }) async => ProgramResponse.fromJson(
    await _send(
      'POST',
      '/mentorship/programs/${_id(programId)}/open',
      cancelToken: cancelToken,
    ),
  );

  /// Encerra um programa aberto. Vínculos vigentes não são encerrados.
  Future<ProgramResponse> closeProgram(
    UuidValue programId, {
    CancelToken? cancelToken,
  }) async => ProgramResponse.fromJson(
    await _send(
      'POST',
      '/mentorship/programs/${_id(programId)}/close',
      cancelToken: cancelToken,
    ),
  );

  static String _id(UuidValue id) => id.uuid.toLowerCase();

  /// Compartilha a configuração de transporte das cinco operações.
  ///
  /// Aceita somente [expectedStatus]; lança [FormatException] se o sucesso não
  /// trouxer um objeto JSON. Erros do Dio propagam com a resposta original.
  Future<Map<String, dynamic>> _send(
    String method,
    String path, {
    int expectedStatus = 200,
    Map<String, dynamic>? data,
    CancelToken? cancelToken,
  }) async {
    final response = await _dio.request<Object?>(
      path,
      data: data,
      cancelToken: cancelToken,
      options: Options(
        method: method,
        contentType: data == null ? null : Headers.jsonContentType,
        responseType: ResponseType.json,
        receiveDataWhenStatusError: true,
        validateStatus: (status) => status == expectedStatus,
        extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
      ),
    );

    final body = response.data;
    if (body is! Map<String, dynamic>) {
      throw const FormatException('Resposta do apadrinhamento sem objeto JSON');
    }
    return body;
  }
}
