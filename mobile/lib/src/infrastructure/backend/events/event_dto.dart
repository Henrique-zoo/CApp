/// Contratos JSON de transporte para listagem, detalhes, gestão e inscrições em eventos do backend.
///
/// Espelha exatamente `CreateEventRequest`, `UpdateEventRequest`, `PublishEventRequest`,
/// `EventResponse` / `EventDetailResponse`, `EventRegistrationResponse` e `EventErrorResponse`
/// definidos no módulo `modules::events::api::dto` do servidor Rust.
library;

import 'package:uuid/uuid.dart';

import '../converters/uuid_value_converter.dart';

const _uuidConverter = UuidValueConverter();

/// DTO de requisição para criação de um novo evento (`POST /api/v1/events`).
final class CreateEventRequestDto {
  const CreateEventRequestDto({
    required this.academicCenterId,
    required this.authorId,
    required this.title,
    required this.description,
    required this.location,
    required this.startsAt,
    required this.endsAt,
    this.publishDirectly = false,
    this.submitForReview = false,
    this.requiresRegistration = true,
    this.maxCapacity,
    this.registrationOpensAt,
    this.registrationDeadline,
  });

  final UuidValue academicCenterId;
  final UuidValue authorId;
  final String title;
  final String description;
  final String location;
  final DateTime startsAt;
  final DateTime endsAt;
  final bool publishDirectly;
  final bool submitForReview;
  final bool requiresRegistration;
  final int? maxCapacity;
  final DateTime? registrationOpensAt;
  final DateTime? registrationDeadline;

  Map<String, dynamic> toJson() => {
    'academic_center_id': _uuidConverter.toJson(academicCenterId),
    'author_id': _uuidConverter.toJson(authorId),
    'title': title,
    'description': description,
    'location': location,
    'starts_at': startsAt.toUtc().toIso8601String(),
    'ends_at': endsAt.toUtc().toIso8601String(),
    'publish_directly': publishDirectly,
    if (submitForReview) 'submit_for_review': true,
    'requires_registration': requiresRegistration,
    if (maxCapacity != null) 'max_capacity': maxCapacity,
    if (registrationOpensAt != null)
      'registration_opens_at': registrationOpensAt!.toUtc().toIso8601String(),
    if (registrationDeadline != null)
      'registration_deadline': registrationDeadline!.toUtc().toIso8601String(),
  };
}

/// DTO de requisição para edição de um evento existente (`PUT /api/v1/events/{id}`).
final class UpdateEventRequestDto {
  const UpdateEventRequestDto({
    this.academicCenterId,
    this.actorId,
    required this.title,
    required this.description,
    required this.location,
    required this.startsAt,
    required this.endsAt,
    this.requiresRegistration,
    this.maxCapacity,
    this.includeMaxCapacity = false,
    this.registrationOpensAt,
    this.registrationDeadline,
  });

  final UuidValue? academicCenterId;
  final UuidValue? actorId;
  final String title;
  final String description;
  final String location;
  final DateTime startsAt;
  final DateTime endsAt;
  final bool? requiresRegistration;
  final int? maxCapacity;

  /// Quando `true`, inclui explicitamente a chave `max_capacity` no JSON (inclusive `null` para remover o limite).
  final bool includeMaxCapacity;
  final DateTime? registrationOpensAt;
  final DateTime? registrationDeadline;

  Map<String, dynamic> toJson() => {
    if (academicCenterId != null)
      'academic_center_id': _uuidConverter.toJson(academicCenterId!),
    if (actorId != null) 'actor_id': _uuidConverter.toJson(actorId!),
    'title': title,
    'description': description,
    'location': location,
    'starts_at': startsAt.toUtc().toIso8601String(),
    'ends_at': endsAt.toUtc().toIso8601String(),
    if (requiresRegistration != null)
      'requires_registration': requiresRegistration,
    if (includeMaxCapacity) 'max_capacity': maxCapacity,
    if (registrationOpensAt != null)
      'registration_opens_at': registrationOpensAt!.toUtc().toIso8601String(),
    if (registrationDeadline != null)
      'registration_deadline': registrationDeadline!.toUtc().toIso8601String(),
  };
}

/// DTO de requisição para publicação direta de um evento em rascunho (`POST /api/v1/events/{id}/publish`).
final class PublishEventRequestDto {
  const PublishEventRequestDto({this.academicCenterId, this.actorId});

  final UuidValue? academicCenterId;
  final UuidValue? actorId;

  Map<String, dynamic> toJson() => {
    if (academicCenterId != null)
      'academic_center_id': _uuidConverter.toJson(academicCenterId!),
    if (actorId != null) 'actor_id': _uuidConverter.toJson(actorId!),
  };
}

/// DTO de resposta de um evento retornado pelos endpoints `/api/v1/events`
/// e `/api/v1/academic-centers/{ca_id}/events`.
final class EventDto {
  const EventDto({
    required this.id,
    required this.academicCenterId,
    required this.authorId,
    required this.title,
    required this.description,
    required this.location,
    this.revision = 1,
    required this.startsAt,
    required this.endsAt,
    required this.status,
    required this.requiresRegistration,
    required this.maxCapacity,
    required this.confirmedRegistrations,
    required this.remainingSpots,
    required this.hasAvailableSpots,
    required this.registrationDeadline,
    required this.publishedAt,
    required this.createdAt,
    required this.updatedAt,
    this.registered,
  });

  final UuidValue id;
  final UuidValue academicCenterId;
  final UuidValue authorId;
  final String title;
  final String description;
  final String location;
  final int revision;
  final DateTime startsAt;
  final DateTime endsAt;
  final String status;
  final bool requiresRegistration;
  final int? maxCapacity;
  final int confirmedRegistrations;
  final int? remainingSpots;
  final bool hasAvailableSpots;
  final DateTime? registrationDeadline;
  final DateTime? publishedAt;
  final DateTime createdAt;
  final DateTime updatedAt;
  final bool? registered;

  /// Desserializa um objeto JSON de evento validando tipos e formatos obrigatórios.
  factory EventDto.fromJson(Map<String, dynamic> json) {
    final idRaw = json['id'];
    final revision = json['revision'];
    if (revision != null && (revision is! int || revision < 1)) {
      throw const FormatException('Revisão do evento inválida.');
    }
    final caIdRaw = json['academic_center_id'];
    final authorIdRaw = json['author_id'];
    final title = json['title'];
    final description = json['description'];
    final location = json['location'];
    final startsAtRaw = json['starts_at'];
    final endsAtRaw = json['ends_at'];
    final status = json['status'];
    final requiresRegistration = json['requires_registration'];
    final maxCapacity = json['max_capacity'];
    final confirmedRegistrationsRaw = json['confirmed_registrations'];
    final remainingSpots = json['remaining_spots'];
    final hasAvailableSpots = json['has_available_spots'];
    final registrationDeadlineRaw = json['registration_deadline'];
    final publishedAtRaw = json['published_at'];
    final createdAtRaw = json['created_at'];
    final updatedAtRaw = json['updated_at'];
    final registered = json['registered'];

    if (idRaw is! String ||
        caIdRaw is! String ||
        authorIdRaw is! String ||
        title is! String ||
        description is! String ||
        location is! String ||
        startsAtRaw is! String ||
        endsAtRaw is! String ||
        status is! String ||
        requiresRegistration is! bool ||
        (maxCapacity != null && maxCapacity is! int) ||
        (confirmedRegistrationsRaw != null &&
            confirmedRegistrationsRaw is! int) ||
        (remainingSpots != null && remainingSpots is! int) ||
        hasAvailableSpots is! bool ||
        (registrationDeadlineRaw != null &&
            registrationDeadlineRaw is! String) ||
        (publishedAtRaw != null && publishedAtRaw is! String) ||
        (createdAtRaw != null && createdAtRaw is! String) ||
        (updatedAtRaw != null && updatedAtRaw is! String) ||
        (registered != null && registered is! bool)) {
      throw const FormatException('Contrato JSON de evento inválido.');
    }

    final parsedStartsAt = DateTime.parse(startsAtRaw).toUtc();
    final parsedMaxCapacity = maxCapacity as int?;
    final parsedRemainingSpots = remainingSpots as int?;
    final derivedConfirmed =
        confirmedRegistrationsRaw as int? ??
        (parsedMaxCapacity != null && parsedRemainingSpots != null
            ? (parsedMaxCapacity - parsedRemainingSpots).clamp(
                0,
                parsedMaxCapacity,
              )
            : 0);

    return EventDto(
      revision: revision as int? ?? 1,
      id: _uuidConverter.fromJson(idRaw),
      academicCenterId: _uuidConverter.fromJson(caIdRaw),
      authorId: _uuidConverter.fromJson(authorIdRaw),
      title: title,
      description: description,
      location: location,
      startsAt: parsedStartsAt,
      endsAt: DateTime.parse(endsAtRaw).toUtc(),
      status: status,
      requiresRegistration: requiresRegistration,
      maxCapacity: parsedMaxCapacity,
      confirmedRegistrations: derivedConfirmed,
      remainingSpots: parsedRemainingSpots,
      hasAvailableSpots: hasAvailableSpots,
      registrationDeadline: registrationDeadlineRaw == null
          ? null
          : DateTime.parse(registrationDeadlineRaw as String).toUtc(),
      publishedAt: publishedAtRaw == null
          ? null
          : DateTime.parse(publishedAtRaw as String).toUtc(),
      createdAt: createdAtRaw == null
          ? parsedStartsAt
          : DateTime.parse(createdAtRaw as String).toUtc(),
      updatedAt: updatedAtRaw == null
          ? parsedStartsAt
          : DateTime.parse(updatedAtRaw as String).toUtc(),
      registered: registered as bool?,
    );
  }

  Map<String, dynamic> toJson() => {
    'id': _uuidConverter.toJson(id),
    'academic_center_id': _uuidConverter.toJson(academicCenterId),
    'author_id': _uuidConverter.toJson(authorId),
    'title': title,
    'description': description,
    'location': location,
    'starts_at': startsAt.toUtc().toIso8601String(),
    'ends_at': endsAt.toUtc().toIso8601String(),
    'status': status,
    'requires_registration': requiresRegistration,
    'max_capacity': maxCapacity,
    'confirmed_registrations': confirmedRegistrations,
    if (registered != null) 'registered': registered,
    'remaining_spots': remainingSpots,
    'has_available_spots': hasAvailableSpots,
    'registration_deadline': registrationDeadline?.toUtc().toIso8601String(),
    'published_at': publishedAt?.toUtc().toIso8601String(),
    'created_at': createdAt.toUtc().toIso8601String(),
    'updated_at': updatedAt.toUtc().toIso8601String(),
  };
}

/// DTO de resposta da operação de inscrição ou cancelamento (`EventRegistrationResponse` no backend).
final class EventRegistrationDto {
  const EventRegistrationDto({
    required this.id,
    required this.eventId,
    required this.participantId,
    required this.status,
    required this.registeredAt,
    required this.cancelledAt,
    required this.message,
  });

  final UuidValue id;
  final UuidValue eventId;
  final UuidValue participantId;
  final String status;
  final DateTime registeredAt;
  final DateTime? cancelledAt;
  final String message;

  /// Desserializa um objeto JSON de participação/inscrição em evento.
  factory EventRegistrationDto.fromJson(Map<String, dynamic> json) {
    final idRaw = json['id'];
    final eventIdRaw = json['event_id'];
    final participantIdRaw = json['participant_id'];
    final status = json['status'];
    final registeredAtRaw = json['registered_at'];
    final cancelledAtRaw = json['cancelled_at'];
    final message = json['message'];

    if (idRaw is! String ||
        eventIdRaw is! String ||
        participantIdRaw is! String ||
        status is! String ||
        registeredAtRaw is! String ||
        (cancelledAtRaw != null && cancelledAtRaw is! String) ||
        message is! String) {
      throw const FormatException(
        'Contrato JSON de inscrição em evento inválido.',
      );
    }

    return EventRegistrationDto(
      id: _uuidConverter.fromJson(idRaw),
      eventId: _uuidConverter.fromJson(eventIdRaw),
      participantId: _uuidConverter.fromJson(participantIdRaw),
      status: status,
      registeredAt: DateTime.parse(registeredAtRaw).toUtc(),
      cancelledAt: cancelledAtRaw == null
          ? null
          : DateTime.parse(cancelledAtRaw as String).toUtc(),
      message: message,
    );
  }

  Map<String, dynamic> toJson() => {
    'id': _uuidConverter.toJson(id),
    'event_id': _uuidConverter.toJson(eventId),
    'participant_id': _uuidConverter.toJson(participantId),
    'status': status,
    'registered_at': registeredAt.toUtc().toIso8601String(),
    'cancelled_at': cancelledAt?.toUtc().toIso8601String(),
    'message': message,
  };
}

/// DTO de erro retornado pelos endpoints de eventos (`EventErrorResponse` no backend).
final class EventErrorDto {
  const EventErrorDto({required this.code, required this.message});

  final String code;
  final String message;

  static EventErrorDto? tryFromDynamic(Object? raw) {
    if (raw is Map<String, dynamic>) {
      final code = raw['code'];
      final message = raw['message'];
      if (code is String && message is String) {
        return EventErrorDto(code: code, message: message);
      }
    }
    return null;
  }
}
