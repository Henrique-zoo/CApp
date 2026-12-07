/// Cliente HTTP para os endpoints de listagem, detalhes, gestão e inscrição em eventos do backend.
library;

import 'package:dio/dio.dart';
import 'package:uuid/uuid.dart';

import 'event_dto.dart';

/// Encapsula as chamadas HTTP de consulta da agenda, participação e gestão de eventos.
final class EventsApi {
  const EventsApi(this._dio);

  final Dio _dio;

  /// Lista os eventos publicados do Centro Acadêmico ativo informado.
  ///
  /// Consome `GET /api/v1/academic-centers/{ca_id}/events` (compatível também
  /// com o cabeçalho `X-Academic-Center-Id`).
  Future<List<EventDto>> listPublishedEventsByCa(UuidValue academicCenterId) =>
      listEventsByCa(academicCenterId, onlyPublished: true);

  /// Lista eventos do Centro Acadêmico ativo, permitindo incluir rascunhos para gestão.
  Future<List<EventDto>> listEventsByCa(
    UuidValue academicCenterId, {
    bool onlyPublished = true,
  }) async {
    final response = await _dio.get<List<dynamic>>(
      '/api/v1/academic-centers/${academicCenterId.uuid}/events',
      queryParameters: {'only_published': onlyPublished},
      options: Options(
        headers: {'X-Academic-Center-Id': academicCenterId.uuid},
        extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
        followRedirects: false,
      ),
    );

    final data = response.data;
    if (data == null) {
      throw const FormatException('Resposta vazia na listagem de eventos.');
    }

    return data
        .map((item) {
          if (item is! Map<String, dynamic>) {
            throw const FormatException('Item de evento inválido na listagem.');
          }
          return EventDto.fromJson(item);
        })
        .toList(growable: false);
  }

  /// Obtém os detalhes completos de um evento publicado de um Centro Acadêmico específico.
  ///
  /// Consome `GET /api/v1/academic-centers/{ca_id}/events/{id}`.
  Future<EventDto> getPublishedEventDetail({
    required UuidValue academicCenterId,
    required UuidValue eventId,
  }) async {
    final response = await _dio.get<Map<String, dynamic>>(
      '/api/v1/academic-centers/${academicCenterId.uuid}/events/${eventId.uuid}',
      options: Options(
        headers: {'X-Academic-Center-Id': academicCenterId.uuid},
        extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
        followRedirects: false,
      ),
    );

    final data = response.data;
    if (data == null) {
      throw const FormatException('Resposta vazia nos detalhes do evento.');
    }

    return EventDto.fromJson(data);
  }

  /// Obtém os detalhes de um evento (incluindo rascunhos quando [onlyPublished] é `false`).
  ///
  /// Consome `GET /api/v1/events/{id}?ca_id={ca_id}&only_published={onlyPublished}`.
  Future<EventDto> getEventDetail({
    required UuidValue academicCenterId,
    required UuidValue eventId,
    bool onlyPublished = true,
  }) async {
    if (onlyPublished) {
      return getPublishedEventDetail(
        academicCenterId: academicCenterId,
        eventId: eventId,
      );
    }

    final response = await _dio.get<Map<String, dynamic>>(
      '/api/v1/events/${eventId.uuid}',
      queryParameters: {
        'ca_id': academicCenterId.uuid,
        'only_published': false,
      },
      options: Options(
        headers: {'X-Academic-Center-Id': academicCenterId.uuid},
        extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
        followRedirects: false,
      ),
    );

    final data = response.data;
    if (data == null) {
      throw const FormatException('Resposta vazia nos detalhes do evento.');
    }

    return EventDto.fromJson(data);
  }

  /// Cria um novo evento (rascunho ou publicação direta) para o CA informado.
  ///
  /// Consome `POST /api/v1/events`.
  Future<EventDto> createEvent(CreateEventRequestDto request) async {
    final response = await _dio.post<Map<String, dynamic>>(
      '/api/v1/events',
      data: request.toJson(),
      options: Options(
        headers: {'X-Academic-Center-Id': request.academicCenterId.uuid},
        extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
        followRedirects: false,
      ),
    );

    final data = response.data;
    if (data == null) {
      throw const FormatException('Resposta vazia ao criar o evento.');
    }

    return EventDto.fromJson(data);
  }

  /// Edita as informações de um evento existente no CA.
  ///
  /// Consome `PUT /api/v1/events/{id}`.
  Future<EventDto> updateEvent({
    required UuidValue eventId,
    required UpdateEventRequestDto request,
  }) async {
    final response = await _dio.put<Map<String, dynamic>>(
      '/api/v1/events/${eventId.uuid}',
      data: request.toJson(),
      options: Options(
        headers: {
          if (request.academicCenterId != null)
            'X-Academic-Center-Id': request.academicCenterId!.uuid,
        },
        extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
        followRedirects: false,
      ),
    );

    final data = response.data;
    if (data == null) {
      throw const FormatException('Resposta vazia ao atualizar o evento.');
    }

    return EventDto.fromJson(data);
  }

  /// Envia a decisão do gestor sobre a revisão exibida.
  Future<EventDto> reviewEvent(
    UuidValue id,
    int revision,
    bool approved,
  ) async {
    final response = await _dio.post<Map<String, dynamic>>(
      '/api/v1/events/${id.uuid}/review',
      data: {'revision': revision, 'approved': approved},
      options: Options(
        extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
        followRedirects: false,
      ),
    );
    final data = response.data;
    if (data == null) {
      throw const FormatException('Resposta vazia ao homologar o evento.');
    }
    return EventDto.fromJson(data);
  }

  /// Publica diretamente um evento salvo em rascunho.
  ///
  /// Consome `POST /api/v1/events/{id}/publish`.
  Future<EventDto> publishEventDirectly({
    required UuidValue eventId,
    PublishEventRequestDto? request,
  }) async {
    final response = await _dio.post<Map<String, dynamic>>(
      '/api/v1/events/${eventId.uuid}/publish',
      data: request?.toJson(),
      options: Options(
        headers: {
          if (request?.academicCenterId != null)
            'X-Academic-Center-Id': request!.academicCenterId!.uuid,
        },
        extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
        followRedirects: false,
      ),
    );

    final data = response.data;
    if (data == null) {
      throw const FormatException('Resposta vazia ao publicar o evento.');
    }

    return EventDto.fromJson(data);
  }

  /// Inscreve o usuário autenticado em um evento publicado do Centro Acadêmico ativo.
  ///
  /// Consome `POST /api/v1/academic-centers/{ca_id}/events/{id}/registrations`.
  Future<EventRegistrationDto> registerInEvent({
    required UuidValue academicCenterId,
    required UuidValue eventId,
  }) async {
    final response = await _dio.post<Map<String, dynamic>>(
      '/api/v1/academic-centers/${academicCenterId.uuid}/events/${eventId.uuid}/registrations',
      options: Options(
        headers: {'X-Academic-Center-Id': academicCenterId.uuid},
        extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
        followRedirects: false,
      ),
    );

    final data = response.data;
    if (data == null) {
      throw const FormatException('Resposta vazia ao inscrever-se no evento.');
    }

    return EventRegistrationDto.fromJson(data);
  }

  /// Cancela a inscrição ativa do usuário autenticado em um evento do Centro Acadêmico ativo.
  ///
  /// Consome `DELETE /api/v1/academic-centers/{ca_id}/events/{id}/registrations`.
  Future<EventRegistrationDto> cancelRegistration({
    required UuidValue academicCenterId,
    required UuidValue eventId,
  }) async {
    final response = await _dio.delete<Map<String, dynamic>>(
      '/api/v1/academic-centers/${academicCenterId.uuid}/events/${eventId.uuid}/registrations',
      options: Options(
        headers: {'X-Academic-Center-Id': academicCenterId.uuid},
        extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
        followRedirects: false,
      ),
    );

    final data = response.data;
    if (data == null) {
      throw const FormatException(
        'Resposta vazia ao cancelar inscrição no evento.',
      );
    }

    return EventRegistrationDto.fromJson(data);
  }
}
