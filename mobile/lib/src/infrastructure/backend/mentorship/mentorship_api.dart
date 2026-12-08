/// Cliente de protocolo do apadrinhamento: configuração do programa (§ 9.4),
/// inscrição e gerenciamento de participantes (§ 9.1) e pareamento manual
/// (§ 9.2).
///
/// Implementa os endpoints do módulo `mentorship` do backend. Pertence ao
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
/// | [listOpenPrograms] | `GET /ca/{caId}/mentorship/programs/open` | 200 |
/// | [enroll] | `POST /mentorship/programs/{id}/participants` | 201 |
/// | [readOwnParticipation] | `GET /mentorship/programs/{id}/participants/me` | 200 |
/// | [leaveProgram] | `DELETE /mentorship/programs/{id}/participants/me` | 200 |
/// | [listParticipants] | `GET /mentorship/programs/{id}/participants` | 200 |
/// | [removeParticipant] | `DELETE /mentorship/programs/{id}/participants/{participantId}` | 200 |
/// | [assignPairing] | `POST /mentorship/programs/{id}/pairings` | 201 |
/// | [listPairings] | `GET /mentorship/programs/{id}/pairings` | 200 |
///
/// Todas as operações marcam Firebase Auth e App Check para os interceptors do
/// transporte e aceitam somente o status de sucesso listado. Corpos de respostas
/// rejeitadas continuam disponíveis em [DioException] para o gateway do módulo,
/// que traduz o envelope `ApiError` (400, 403, 404, 409 e 422) em falhas de
/// aplicação. Este cliente não repete requisições, não persiste dados e não
/// interpreta estado do programa.
library;

import 'package:dio/dio.dart';
import 'package:uuid/uuid.dart';

import 'dto/assign_pairing_request.dart';
import 'dto/configured_program_response.dart';
import 'dto/enrollment_request.dart';
import 'dto/open_program_list_response.dart';
import 'dto/pairing_list_response.dart';
import 'dto/pairing_response.dart';
import 'dto/participant_list_response.dart';
import 'dto/participant_response.dart';
import 'dto/program_configuration_request.dart';
import 'dto/program_response.dart';

/// Endpoints HTTP do apadrinhamento definidos pelo backend.
final class MentorshipApi {
  /// Cria o cliente com um transporte configurado para autenticação Firebase.
  /// Não altera a URL nem instala interceptors.
  const MentorshipApi(this._dio);

  final Dio _dio;

  /// Lista os programas do CA que a conta tem permissão para gerenciar.
  Future<List<ProgramResponse>> listPrograms(UuidValue caId) async {
    final data = await _send(
      'GET',
      '/ca/${_id(caId)}/mentorship/programs',
      expectedStatus: 200,
    );
    return (data['programs'] as List)
        .cast<Map<String, dynamic>>()
        .map(ProgramResponse.fromJson)
        .toList(growable: false);
  }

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

  /// Lista os programas do CA [caId] que aceitam inscrição agora.
  ///
  /// Exige verificação estudantil válida: sem ela o servidor responde 403
  /// `mentorship_not_eligible`.
  Future<OpenProgramListResponse> listOpenPrograms(
    UuidValue caId, {
    CancelToken? cancelToken,
  }) async => OpenProgramListResponse.fromJson(
    await _send(
      'GET',
      '/ca/${_id(caId)}/mentorship/programs/open',
      cancelToken: cancelToken,
    ),
  );

  /// Recupera o histórico de programas divulgado pelo CA.
  Future<OpenProgramListResponse> programHistory(UuidValue caId) async =>
      OpenProgramListResponse.fromJson(
        await _send('GET', '/ca/${_id(caId)}/mentorship/programs/history'),
      );

  /// Inscreve a conta em [programId] com o papel de [request] (HTTP 201).
  Future<ParticipantResponse> enroll(
    UuidValue programId,
    EnrollmentRequest request, {
    CancelToken? cancelToken,
  }) async => ParticipantResponse.fromJson(
    await _send(
      'POST',
      '/mentorship/programs/${_id(programId)}/participants',
      expectedStatus: 201,
      data: request.toJson(),
      cancelToken: cancelToken,
    ),
  );

  /// Lê a inscrição da própria conta em [programId], de qualquer situação.
  ///
  /// Sem inscrição o servidor responde 404 `participant_not_found`.
  Future<ParticipantResponse> readOwnParticipation(
    UuidValue programId, {
    CancelToken? cancelToken,
  }) async => ParticipantResponse.fromJson(
    await _send(
      'GET',
      '/mentorship/programs/${_id(programId)}/participants/me',
      cancelToken: cancelToken,
    ),
  );

  /// A conta sai de [programId]; devolve a inscrição já inativa.
  Future<ParticipantResponse> leaveProgram(
    UuidValue programId, {
    CancelToken? cancelToken,
  }) async => ParticipantResponse.fromJson(
    await _send(
      'DELETE',
      '/mentorship/programs/${_id(programId)}/participants/me',
      cancelToken: cancelToken,
    ),
  );

  /// Lista os participantes de [programId] (somente gestor).
  ///
  /// [role] e [status] são rótulos do contrato (`calouro`/`veterano` e
  /// `active`/`inactive`); omitidos, não filtram.
  Future<ParticipantListResponse> listParticipants(
    UuidValue programId, {
    String? role,
    String? status,
    CancelToken? cancelToken,
  }) async => ParticipantListResponse.fromJson(
    await _send(
      'GET',
      '/mentorship/programs/${_id(programId)}/participants',
      queryParameters: {'role': ?role, 'status': ?status},
      cancelToken: cancelToken,
    ),
  );

  /// O gestor retira [participantId] de [programId]; devolve a inscrição inativa.
  Future<ParticipantResponse> removeParticipant(
    UuidValue programId,
    UuidValue participantId, {
    CancelToken? cancelToken,
  }) async => ParticipantResponse.fromJson(
    await _send(
      'DELETE',
      '/mentorship/programs/${_id(programId)}/participants/${_id(participantId)}',
      cancelToken: cancelToken,
    ),
  );

  /// A gestão confirma o par de [request] em [programId] (HTTP 201).
  ///
  /// Os identificadores do corpo são das inscrições, não das contas.
  Future<PairingResponse> assignPairing(
    UuidValue programId,
    AssignPairingRequest request, {
    CancelToken? cancelToken,
  }) async => PairingResponse.fromJson(
    await _send(
      'POST',
      '/mentorship/programs/${_id(programId)}/pairings',
      expectedStatus: 201,
      data: request.toJson(),
      cancelToken: cancelToken,
    ),
  );

  /// Lista os vínculos de [programId] (somente gestor).
  ///
  /// [status] é o rótulo do contrato (`active` ou `ended`); omitido, não filtra.
  Future<PairingListResponse> listPairings(
    UuidValue programId, {
    String? status,
    CancelToken? cancelToken,
  }) async => PairingListResponse.fromJson(
    await _send(
      'GET',
      '/mentorship/programs/${_id(programId)}/pairings',
      queryParameters: {'status': ?status},
      cancelToken: cancelToken,
    ),
  );

  static String _id(UuidValue id) => id.uuid.toLowerCase();

  /// Compartilha a configuração de transporte das operações.
  ///
  /// Aceita somente [expectedStatus]; lança [FormatException] se o sucesso não
  /// trouxer um objeto JSON. Erros do Dio propagam com a resposta original.
  Future<Map<String, dynamic>> _send(
    String method,
    String path, {
    int expectedStatus = 200,
    Map<String, dynamic>? data,
    Map<String, dynamic>? queryParameters,
    CancelToken? cancelToken,
  }) async {
    final response = await _dio.request<Object?>(
      path,
      data: data,
      queryParameters: queryParameters,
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
