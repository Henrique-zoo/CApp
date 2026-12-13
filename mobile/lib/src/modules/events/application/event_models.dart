/// Modelos da camada de aplicação para visualização, detalhes, vagas, inscrição e gestão de eventos.
library;

import 'package:uuid/uuid.dart';

/// Valor reservado pelo contrato de eventos para o espaço físico do CA.
const academicCenterVenue = 'academic_center';

/// Nome apresentado para o local reservado.
const academicCenterVenueLabel = 'Ambiente físico do próprio CA';

/// Estado de publicação de um evento no Centro Acadêmico.
enum EventPublicationStatus {
  draft,
  pendingApproval,
  approved,
  rejected,
  published,
  cancelled;

  /// Interpreta a representação textual canônica do backend (`snake_case` ou português).
  static EventPublicationStatus fromWire(String raw) {
    switch (raw.trim().toLowerCase()) {
      case 'draft':
      case 'rascunho':
        return EventPublicationStatus.draft;
      case 'pending_approval':
      case 'pending_review':
      case 'pendente':
        return EventPublicationStatus.pendingApproval;
      case 'approved':
      case 'aprovado':
        return EventPublicationStatus.approved;
      case 'rejected':
      case 'rejeitado':
        return EventPublicationStatus.rejected;
      case 'published':
      case 'publicado':
        return EventPublicationStatus.published;
      case 'cancelled':
      case 'canceled':
      case 'cancelado':
        return EventPublicationStatus.cancelled;
      default:
        throw FormatException('Status de evento desconhecido: $raw');
    }
  }

  /// Indica se o evento é visível na agenda pública do Centro Acadêmico.
  bool get isVisibleInSchedule => this == EventPublicationStatus.published;

  /// Indica se o evento está salvo como rascunho.
  bool get isDraft => this == EventPublicationStatus.draft;

  /// Rótulo amigável em português para exibição na interface de gestão.
  String get displayLabel => switch (this) {
    EventPublicationStatus.draft => 'Rascunho',
    EventPublicationStatus.pendingApproval => 'Aguardando homologação',
    EventPublicationStatus.approved => 'Aprovado',
    EventPublicationStatus.rejected => 'Rejeitado',
    EventPublicationStatus.published => 'Publicado',
    EventPublicationStatus.cancelled => 'Cancelado',
  };
}

/// Estado de uma inscrição de participante em um evento.
enum EventRegistrationStatus {
  confirmed,
  cancelled,
  waitlisted;

  /// Interpreta a representação textual do backend (`registered`, `cancelled`, `waitlisted`).
  static EventRegistrationStatus fromWire(String raw) {
    switch (raw.trim().toLowerCase()) {
      case 'registered':
      case 'confirmed':
      case 'confirmada':
        return EventRegistrationStatus.confirmed;
      case 'cancelled':
      case 'canceled':
      case 'cancelada':
        return EventRegistrationStatus.cancelled;
      case 'waitlisted':
      case 'fila_espera':
        return EventRegistrationStatus.waitlisted;
      default:
        throw FormatException('Status de inscrição desconhecido: $raw');
    }
  }

  /// Indica se a inscrição está ativa/confirmada para o participante.
  bool get isActive => this == EventRegistrationStatus.confirmed;
}

/// Dados de entrada para criação de um novo evento pela gestão do CA (#89, #90 e #98).
final class CreateEventInput {
  const CreateEventInput({
    required this.title,
    required this.description,
    required this.location,
    required this.startsAt,
    required this.endsAt,
    this.publishDirectly = false,
    this.submitForReview = false,
    this.requiresRegistration = true,
    this.maxCapacity,
  });

  final String title;
  final String description;
  final String location;
  final DateTime startsAt;
  final DateTime endsAt;
  final bool publishDirectly;
  final bool submitForReview;
  final bool requiresRegistration;
  final int? maxCapacity;
}

/// Dados de entrada para edição de um evento existente pela gestão do CA (#89 e #98).
final class UpdateEventInput {
  const UpdateEventInput({
    required this.title,
    required this.description,
    required this.location,
    required this.startsAt,
    required this.endsAt,
    this.requiresRegistration,
    this.maxCapacity,
    this.updateMaxCapacity = false,
  });

  final String title;
  final String description;
  final String location;
  final DateTime startsAt;
  final DateTime endsAt;
  final bool? requiresRegistration;
  final int? maxCapacity;

  /// Quando `true`, envia `max_capacity` no payload (inclusive `null` para remover o limite).
  final bool updateMaxCapacity;
}

/// Regras puras de validação do formulário de criação e edição de eventos (#89 e #98).
abstract final class EventFormValidator {
  /// Valida o campo obrigatório de título.
  static String? validateTitle(String? value) {
    if (value == null || value.trim().isEmpty) {
      return 'O título do evento é obrigatório.';
    }
    return null;
  }

  /// Valida o campo obrigatório de descrição.
  static String? validateDescription(String? value) {
    if (value == null || value.trim().isEmpty) {
      return 'A descrição do evento é obrigatória.';
    }
    return null;
  }

  /// Valida o campo obrigatório de local.
  static String? validateLocation(String? value) {
    if (value == null || value.trim().isEmpty) {
      return 'O local do evento é obrigatório.';
    }
    return null;
  }

  /// Valida o período do evento exigindo início, término e `término > início`.
  static String? validatePeriod(DateTime? startsAt, DateTime? endsAt) {
    if (startsAt == null) {
      return 'A data e o horário de início são obrigatórios.';
    }
    if (endsAt == null) {
      return 'A data e o horário de término são obrigatórios.';
    }
    if (!endsAt.isAfter(startsAt)) {
      return 'O horário de término deve ser posterior ao início.';
    }
    return null;
  }

  /// Valida o limite opcional de vagas (`null`/vazio = sem limite; preenchido = inteiro positivo `> 0`).
  static String? validateMaxCapacity(String? raw) {
    final trimmed = raw?.trim() ?? '';
    if (trimmed.isEmpty) {
      return null;
    }
    final parsed = int.tryParse(trimmed);
    if (parsed == null || parsed <= 0) {
      return 'Informe um número inteiro positivo de vagas (maior que zero).';
    }
    return null;
  }

  /// Converte o texto do limite opcional de vagas para `int?` (`null` quando em branco).
  static int? parseMaxCapacity(String? raw) {
    final trimmed = raw?.trim() ?? '';
    if (trimmed.isEmpty) {
      return null;
    }
    final parsed = int.tryParse(trimmed);
    if (parsed == null || parsed <= 0) {
      return null;
    }
    return parsed;
  }
}

/// Registro retornado ao realizar ou cancelar uma inscrição em evento.
final class EventRegistrationRecord {
  const EventRegistrationRecord({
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
  final EventRegistrationStatus status;
  final DateTime registeredAt;
  final DateTime? cancelledAt;
  final String message;

  /// Indica se o registro representa uma inscrição ativa.
  bool get isActive => status.isActive;
}

/// Identificação do Centro Acadêmico ativo na consulta da agenda de eventos.
final class AcademicCenterContext {
  const AcademicCenterContext({
    required this.id,
    required this.name,
    this.acronym,
  });

  final UuidValue id;
  final String name;
  final String? acronym;

  /// Rótulo amigável combinando nome e sigla quando disponível.
  String get displayLabel {
    final trimmedAcronym = acronym?.trim();
    if (trimmedAcronym == null || trimmedAcronym.isEmpty) {
      return name;
    }
    return '$name ($trimmedAcronym)';
  }

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is AcademicCenterContext &&
          other.id == id &&
          other.name == name &&
          other.acronym == acronym;

  @override
  int get hashCode => Object.hash(id, name, acronym);
}

/// Representação de um evento no contexto do Centro Acadêmico.
final class PublishedEvent {
  const PublishedEvent({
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
    this.registered,
  });

  final UuidValue id;
  final UuidValue academicCenterId;
  final UuidValue authorId;
  final String title;
  final String description;
  final String location;
  final int revision;

  /// Local para exibição a estudantes e gestores.
  String get locationLabel =>
      location == academicCenterVenue ? academicCenterVenueLabel : location;
  final DateTime startsAt;
  final DateTime endsAt;
  final EventPublicationStatus status;
  final bool requiresRegistration;
  final int? maxCapacity;
  final int confirmedRegistrations;
  final int? remainingSpots;
  final bool hasAvailableSpots;
  final DateTime? registrationDeadline;
  final DateTime? publishedAt;

  /// Inscrição ativa da conta atual, quando a consulta da agenda a informou.
  final bool? registered;

  /// Indica se o evento está efetivamente publicado.
  bool get isPublished => status.isVisibleInSchedule;

  /// Indica se o evento está salvo como rascunho.
  bool get isDraft => status.isDraft;

  /// Calcula as vagas restantes efetivas quando o evento possui limite configurado.
  int? get effectiveRemainingSpots {
    final cap = maxCapacity;
    if (cap == null) {
      return null;
    }
    final remaining = remainingSpots ?? (cap - confirmedRegistrations);
    return remaining.clamp(0, cap);
  }

  /// Indica se o evento atingiu a capacidade máxima de participantes.
  bool get isFull {
    if (maxCapacity == null) {
      return false;
    }
    final remaining = effectiveRemainingSpots ?? 0;
    return !hasAvailableSpots || remaining <= 0;
  }

  /// Verifica se o prazo de inscrição já expirou em relação a [referenceTime] (ou `DateTime.now().toUtc()`).
  bool isRegistrationDeadlinePassed({DateTime? referenceTime}) {
    final deadline = registrationDeadline;
    if (deadline == null) {
      return false;
    }
    final now = (referenceTime ?? DateTime.now()).toUtc();
    return now.isAfter(deadline.toUtc());
  }

  /// Retorna uma cópia do evento com campos ou contadores de inscrição atualizados.
  PublishedEvent copyWith({
    String? title,
    String? description,
    String? location,
    DateTime? startsAt,
    DateTime? endsAt,
    EventPublicationStatus? status,
    bool? requiresRegistration,
    int? maxCapacity,
    bool clearMaxCapacity = false,
    int? confirmedRegistrations,
    int? remainingSpots,
    bool? hasAvailableSpots,
  }) {
    final nextConfirmed =
        (confirmedRegistrations ?? this.confirmedRegistrations).clamp(
          0,
          1 << 30,
        );
    final cap = clearMaxCapacity ? null : (maxCapacity ?? this.maxCapacity);
    final nextRemaining = cap == null
        ? null
        : (remainingSpots ?? (cap - nextConfirmed)).clamp(0, cap);
    final nextHasSpots =
        hasAvailableSpots ?? (cap == null || (nextRemaining ?? 0) > 0);

    return PublishedEvent(
      id: id,
      academicCenterId: academicCenterId,
      authorId: authorId,
      title: title ?? this.title,
      description: description ?? this.description,
      location: location ?? this.location,
      revision: revision,
      startsAt: startsAt ?? this.startsAt,
      endsAt: endsAt ?? this.endsAt,
      status: status ?? this.status,
      requiresRegistration: requiresRegistration ?? this.requiresRegistration,
      maxCapacity: cap,
      confirmedRegistrations: nextConfirmed,
      remainingSpots: nextRemaining,
      hasAvailableSpots: nextHasSpots,
      registrationDeadline: registrationDeadline,
      publishedAt: publishedAt,
      registered: registered,
    );
  }
}
