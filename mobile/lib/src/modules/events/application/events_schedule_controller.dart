/// Controlador da agenda pública, detalhes, inscrição e gestão de eventos por CA ativo.
library;

import 'package:flutter/foundation.dart';
import 'package:uuid/uuid.dart';

import 'event_failure.dart';
import 'event_models.dart';
import 'events_gateway.dart';

/// Coordena a seleção do CA ativo, a listagem de eventos publicados, a consulta de detalhes,
/// o ciclo de inscrição/cancelamento e as operações de gestão de eventos pela diretoria (#87).
final class EventsScheduleController extends ChangeNotifier {
  EventsScheduleController({
    required EventsGateway gateway,
    List<AcademicCenterContext> academicCenters = const [],
    AcademicCenterContext? initialAcademicCenter,
    Set<UuidValue> initialRegisteredEventIds = const {},
    this.currentUserId,
    bool canManageEvents = false,
    this.canProposeEvents = false,
    this.canApproveEvents = false,
    Set<UuidValue> manageableAcademicCenterIds = const {},
  }) : _academicCenters = List.unmodifiable(academicCenters),
       // ignore: prefer_initializing_formals
       _gateway = gateway,
       _activeAcademicCenter =
           initialAcademicCenter ??
           (academicCenters.isNotEmpty ? academicCenters.first : null),
       _registeredEventIds = {...initialRegisteredEventIds},
       _canManageAllCenters = canManageEvents,
       _manageableAcademicCenterIds = Set.unmodifiable(
         manageableAcademicCenterIds,
       );

  final EventsGateway _gateway;

  /// Identificador do usuário autenticado na sessão atual (`null` se não autenticado).
  final UuidValue? currentUserId;

  /// Permite decidir revisões pendentes no contexto fornecido pela sessão.
  final bool canApproveEvents;
  final bool canProposeEvents;

  bool get canProposeInActiveAcademicCenter =>
      canProposeEvents &&
      currentUserId != null &&
      _activeAcademicCenter != null;

  final bool _canManageAllCenters;
  final Set<UuidValue> _manageableAcademicCenterIds;

  List<AcademicCenterContext> _academicCenters;
  AcademicCenterContext? _activeAcademicCenter;
  List<PublishedEvent> _events = const [];
  List<PublishedEvent> _draftEvents = const [];
  final Set<UuidValue> _registeredEventIds;
  final Map<UuidValue, EventRegistrationRecord> _registrationsByEventId = {};
  bool _isLoading = false;
  bool _isSubmittingRegistration = false;
  bool _isSavingEvent = false;
  EventQueryException? _error;
  int _loadGeneration = 0;
  int _registrationRevision = 0;
  bool _disposed = false;

  @override
  void notifyListeners() {
    if (!_disposed) super.notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    _loadGeneration++;
    super.dispose();
  }

  /// Centros Acadêmicos disponíveis para seleção na agenda.
  List<AcademicCenterContext> get academicCenters => _academicCenters;

  /// Centro Acadêmico atualmente ativo na visualização.
  AcademicCenterContext? get activeAcademicCenter => _activeAcademicCenter;

  /// Eventos publicados pertencentes exclusivamente ao CA ativo.
  List<PublishedEvent> get events => _events;

  /// Eventos em rascunho ou pendentes de homologação visíveis apenas para a gestão do CA ativo.
  List<PublishedEvent> get draftEvents => _draftEvents;

  /// Indica se o usuário atual está autenticado e possui permissão de gestão no CA ativo (#90).
  bool get canManageActiveAcademicCenter {
    final activeCa = _activeAcademicCenter;
    if (activeCa == null || currentUserId == null) {
      return false;
    }
    return _canManageAllCenters ||
        _manageableAcademicCenterIds.contains(activeCa.id);
  }

  /// Indica se uma consulta da listagem do CA ativo está em andamento.
  bool get isLoading => _isLoading;

  /// Indica se uma requisição de inscrição ou cancelamento está em andamento.
  bool get isSubmittingRegistration => _isSubmittingRegistration;

  /// Indica se uma operação de criação, edição ou publicação de evento está em andamento.
  bool get isSavingEvent => _isSavingEvent;

  /// Última falha ocorrida ao carregar os eventos do CA ativo, quando houver.
  EventQueryException? get error => _error;

  /// Verifica se o usuário possui inscrição ativa no evento [eventId].
  bool isRegisteredIn(UuidValue eventId) =>
      _registeredEventIds.contains(eventId);

  /// Retorna o último registro de inscrição conhecido para o evento [eventId], quando houver.
  EventRegistrationRecord? registrationFor(UuidValue eventId) =>
      _registrationsByEventId[eventId];

  /// Busca um evento já carregado em memória (publicado ou em gestão) pelo seu [eventId].
  PublishedEvent? findCachedEvent(UuidValue eventId) {
    for (final event in _events) {
      if (event.id == eventId) {
        return event;
      }
    }
    for (final event in _draftEvents) {
      if (event.id == eventId) {
        return event;
      }
    }
    return null;
  }

  /// Carrega os eventos do CA ativo atual.
  ///
  /// Para estudantes comuns, consulta apenas eventos publicados e filtra defensivamente
  /// por `isPublished` e `academicCenterId == activeCa.id`. Para gestores autorizados
  /// no CA ativo, carrega também os rascunhos/pendentes em [draftEvents].
  Future<void> loadEvents() async {
    final activeCa = _activeAcademicCenter;
    if (activeCa == null) {
      _events = const [];
      _draftEvents = const [];
      _error = null;
      _isLoading = false;
      notifyListeners();
      return;
    }

    final generation = ++_loadGeneration;
    final registrationRevision = _registrationRevision;
    _isLoading = true;
    _error = null;
    notifyListeners();

    try {
      final fetched = canManageActiveAcademicCenter
          ? await _gateway.listAllByAcademicCenter(activeCa.id)
          : await _gateway.listPublishedByAcademicCenter(activeCa.id);
      if (generation != _loadGeneration) return;

      final sameCa = fetched
          .where((event) => event.academicCenterId == activeCa.id)
          .toList(growable: false);
      for (final event in sameCa) {
        _restoreRegistration(event, registrationRevision);
      }

      _events = List.unmodifiable(sameCa.where((event) => event.isPublished));
      _draftEvents = canManageActiveAcademicCenter
          ? List.unmodifiable(sameCa.where((event) => !event.isPublished))
          : const [];
      _isLoading = false;
      _error = null;
      notifyListeners();
    } on EventQueryException catch (failure) {
      if (generation != _loadGeneration) return;
      _events = const [];
      _draftEvents = const [];
      _isLoading = false;
      _error = failure;
      notifyListeners();
    } catch (cause) {
      if (generation != _loadGeneration) return;
      _events = const [];
      _draftEvents = const [];
      _isLoading = false;
      _error = EventQueryException(
        kind: EventQueryFailureKind.unavailable,
        message: 'Não foi possível carregar os eventos.',
        cause: cause,
      );
      notifyListeners();
    }
  }

  /// Altera o Centro Acadêmico ativo e recarrega imediatamente a lista de eventos.
  Future<void> selectAcademicCenter(
    AcademicCenterContext academicCenter,
  ) async {
    if (!_academicCenters.contains(academicCenter)) {
      _academicCenters = List.unmodifiable([
        ..._academicCenters,
        academicCenter,
      ]);
    }
    _activeAcademicCenter = academicCenter;
    _events = const [];
    _draftEvents = const [];
    _error = null;
    await loadEvents();
  }

  /// Consulta os detalhes de um evento específico dentro do CA ativo.
  ///
  /// Para usuários sem permissão de gestão, recusa com [EventQueryFailureKind.notFound]
  /// caso o evento não esteja publicado ou pertença a outro CA.
  Future<PublishedEvent> loadEventDetail(UuidValue eventId) async {
    final activeCa = _activeAcademicCenter;
    if (activeCa == null) {
      throw const EventQueryException(
        kind: EventQueryFailureKind.invalidRequest,
        message: 'Selecione um Centro Acadêmico ativo para consultar o evento.',
      );
    }

    final cachedDraft = _draftEvents
        .where((event) => event.id == eventId)
        .firstOrNull;
    if (canManageActiveAcademicCenter && cachedDraft != null) {
      return cachedDraft;
    }

    final registrationRevision = _registrationRevision;
    final detail = await _gateway.getPublishedDetail(
      academicCenterId: activeCa.id,
      eventId: eventId,
    );

    if (!detail.isPublished || detail.academicCenterId != activeCa.id) {
      throw const EventQueryException(
        kind: EventQueryFailureKind.notFound,
        message: 'Os detalhes do evento não estão disponíveis.',
      );
    }

    _restoreRegistration(detail, registrationRevision);
    _upsertEvent(detail);
    return detail;
  }

  /// Cria um novo evento (rascunho ou publicado diretamente) no CA ativo (#89, #90 e #98).
  Future<PublishedEvent> createEvent(CreateEventInput input) async {
    if (input.submitForReview && !canProposeInActiveAcademicCenter) {
      throw const EventQueryException(
        kind: EventQueryFailureKind.permissionDenied,
        message: 'O envio de propostas exige vínculo estudantil confirmado.',
      );
    }
    final activeCa = input.submitForReview
        ? _activeAcademicCenter!
        : _requireManagementContext();
    final authorId = currentUserId!;

    _isSavingEvent = true;
    notifyListeners();

    try {
      final created = await _gateway.createEvent(
        academicCenterId: activeCa.id,
        authorId: authorId,
        input: input,
      );
      _upsertEvent(created, notify: false);
      return created;
    } finally {
      _isSavingEvent = false;
      notifyListeners();
    }
  }

  /// Edita um evento existente no CA ativo, preservando ou atualizando o limite de vagas (#89 e #98).
  Future<PublishedEvent> updateEvent(
    UuidValue eventId,
    UpdateEventInput input,
  ) async {
    final activeCa = _requireManagementContext();

    _isSavingEvent = true;
    notifyListeners();

    try {
      final updated = await _gateway.updateEvent(
        academicCenterId: activeCa.id,
        eventId: eventId,
        actorId: currentUserId,
        input: input,
      );
      _upsertEvent(updated, notify: false);
      return updated;
    } finally {
      _isSavingEvent = false;
      notifyListeners();
    }
  }

  /// Publica diretamente um evento em rascunho no CA ativo (#90).
  Future<PublishedEvent> publishEventDirectly(UuidValue eventId) async {
    final activeCa = _requireManagementContext();

    _isSavingEvent = true;
    notifyListeners();

    try {
      final published = await _gateway.publishEventDirectly(
        academicCenterId: activeCa.id,
        eventId: eventId,
        actorId: currentUserId,
      );
      _upsertEvent(published, notify: false);
      return published;
    } finally {
      _isSavingEvent = false;
      notifyListeners();
    }
  }

  /// Homologa ou rejeita a versão atualmente exibida.
  Future<PublishedEvent> reviewEvent(
    PublishedEvent event,
    bool approved,
  ) async {
    if (!canApproveEvents ||
        event.academicCenterId != _activeAcademicCenter?.id) {
      throw const EventQueryException(
        kind: EventQueryFailureKind.permissionDenied,
        message: 'Você não tem permissão para homologar este evento.',
      );
    }
    _isSavingEvent = true;
    notifyListeners();
    try {
      final updated = await _gateway.reviewEvent(event, approved);
      _upsertEvent(updated, notify: false);
      return updated;
    } finally {
      _isSavingEvent = false;
      notifyListeners();
    }
  }

  /// Realiza a inscrição do participante autenticado no evento [eventId] do CA ativo.
  ///
  /// Atualiza imediatamente a contagem de inscritos e as vagas disponíveis em memória.
  Future<EventRegistrationRecord> registerInEvent(
    UuidValue eventId, {
    PublishedEvent? currentEvent,
  }) async {
    final activeCa = _activeAcademicCenter;
    if (activeCa == null) {
      throw const EventQueryException(
        kind: EventQueryFailureKind.invalidRequest,
        message:
            'Selecione um Centro Acadêmico ativo para inscrever-se no evento.',
      );
    }

    _isSubmittingRegistration = true;
    notifyListeners();

    try {
      final record = await _gateway.registerInEvent(
        academicCenterId: activeCa.id,
        eventId: eventId,
      );

      _registeredEventIds.add(eventId);
      _registrationsByEventId[eventId] = record;

      final target = currentEvent ?? findCachedEvent(eventId);
      if (target != null) {
        final nextConfirmed = target.confirmedRegistrations + 1;
        final cap = target.maxCapacity;
        final nextRemaining = cap == null
            ? null
            : (cap - nextConfirmed).clamp(0, cap);
        final updated = target.copyWith(
          confirmedRegistrations: nextConfirmed,
          remainingSpots: nextRemaining,
          hasAvailableSpots: cap == null || (nextRemaining ?? 0) > 0,
        );
        _upsertEvent(updated, notify: false);
      }

      return record;
    } on EventQueryException catch (failure) {
      if (failure.kind == EventQueryFailureKind.alreadyRegistered) {
        _registeredEventIds.add(eventId);
      } else if (failure.kind == EventQueryFailureKind.eventFull) {
        final target = currentEvent ?? findCachedEvent(eventId);
        if (target != null && target.maxCapacity != null) {
          _upsertEvent(
            target.copyWith(
              confirmedRegistrations: target.maxCapacity,
              remainingSpots: 0,
              hasAvailableSpots: false,
            ),
            notify: false,
          );
        }
      }
      rethrow;
    } finally {
      _isSubmittingRegistration = false;
      _registrationRevision++;
      notifyListeners();
    }
  }

  /// Cancela a inscrição ativa do participante autenticado no evento [eventId] do CA ativo.
  ///
  /// Libera imediatamente a vaga correspondente nos contadores em memória.
  Future<EventRegistrationRecord> cancelRegistration(
    UuidValue eventId, {
    PublishedEvent? currentEvent,
  }) async {
    final activeCa = _activeAcademicCenter;
    if (activeCa == null) {
      throw const EventQueryException(
        kind: EventQueryFailureKind.invalidRequest,
        message: 'Selecione um Centro Acadêmico ativo para cancelar inscrição.',
      );
    }

    _isSubmittingRegistration = true;
    notifyListeners();

    try {
      final record = await _gateway.cancelRegistration(
        academicCenterId: activeCa.id,
        eventId: eventId,
      );

      _registeredEventIds.remove(eventId);
      _registrationsByEventId[eventId] = record;

      final target = currentEvent ?? findCachedEvent(eventId);
      if (target != null) {
        final nextConfirmed = (target.confirmedRegistrations - 1).clamp(
          0,
          1 << 30,
        );
        final cap = target.maxCapacity;
        final nextRemaining = cap == null
            ? null
            : (cap - nextConfirmed).clamp(0, cap);
        final updated = target.copyWith(
          confirmedRegistrations: nextConfirmed,
          remainingSpots: nextRemaining,
          hasAvailableSpots: cap == null || (nextRemaining ?? 0) > 0,
        );
        _upsertEvent(updated, notify: false);
      }

      return record;
    } on EventQueryException catch (failure) {
      if (failure.kind == EventQueryFailureKind.noActiveRegistration) {
        _registeredEventIds.remove(eventId);
      }
      rethrow;
    } finally {
      _isSubmittingRegistration = false;
      _registrationRevision++;
      notifyListeners();
    }
  }

  void _restoreRegistration(PublishedEvent event, int revision) {
    if (revision != _registrationRevision || _isSubmittingRegistration) return;
    if (event.registered == true) {
      _registeredEventIds.add(event.id);
    } else if (event.registered == false) {
      _registeredEventIds.remove(event.id);
      _registrationsByEventId.remove(event.id);
    }
  }

  AcademicCenterContext _requireManagementContext() {
    final activeCa = _activeAcademicCenter;
    if (activeCa == null) {
      throw const EventQueryException(
        kind: EventQueryFailureKind.invalidRequest,
        message: 'Selecione um Centro Acadêmico ativo para gerenciar eventos.',
      );
    }
    if (!canManageActiveAcademicCenter) {
      throw const EventQueryException(
        kind: EventQueryFailureKind.permissionDenied,
        message: 'Você não tem permissão para gerenciar eventos neste Centro Acadêmico.',
      );
    }
    return activeCa;
  }

  void _upsertEvent(PublishedEvent event, {bool notify = true}) {
    final activeCa = _activeAcademicCenter;
    if (activeCa != null && event.academicCenterId != activeCa.id) {
      return;
    }

    final nextPublished = _events.where((item) => item.id != event.id).toList();
    final nextDrafts = _draftEvents
        .where((item) => item.id != event.id)
        .toList();

    if (event.isPublished) {
      final originalIndex = _events.indexWhere((item) => item.id == event.id);
      if (originalIndex >= 0 && originalIndex <= nextPublished.length) {
        nextPublished.insert(originalIndex, event);
      } else {
        nextPublished.insert(0, event);
      }
    } else if (canManageActiveAcademicCenter) {
      final originalIndex = _draftEvents.indexWhere(
        (item) => item.id == event.id,
      );
      if (originalIndex >= 0 && originalIndex <= nextDrafts.length) {
        nextDrafts.insert(originalIndex, event);
      } else {
        nextDrafts.insert(0, event);
      }
    }

    _events = List.unmodifiable(nextPublished);
    _draftEvents = List.unmodifiable(nextDrafts);
    if (notify) {
      notifyListeners();
    }
  }
}
