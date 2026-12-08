/// Testes unitários e de widget para a gestão de eventos pela diretoria do CA (#87, #89, #90 e #98).
///
/// Cobre:
/// - validação pura de formulário (campos obrigatórios, período `término > início`, limite positivo);
/// - contratos JSON e mapeamento de erros (`403 Forbidden` e redução de vagas abaixo de inscritos);
/// - controle de acesso por autenticação e permissão por CA ativo no controlador e na UI;
/// - criação (rascunho e publicação direta), edição, remoção de limite de vagas e publicação direta
///   com atualização imediata da agenda e dos detalhes.
library;

import 'package:capp/src/app/theme.dart';
import 'package:capp/src/infrastructure/backend/events/events.dart';
import 'package:capp/src/modules/events/events.dart';
import 'package:capp/src/modules/events/events_widgets.dart';
import 'package:capp/src/modules/events/infrastructure/backend_events_gateway.dart';
import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:uuid/uuid.dart';

final class _FakeManagedEventsGateway implements EventsGateway {
  @override
  Future<PublishedEvent> reviewEvent(PublishedEvent event, bool approved) =>
      throw UnimplementedError();

  final Map<UuidValue, List<PublishedEvent>> eventsByCa = {};
  EventQueryException? nextCreateError;
  EventQueryException? nextUpdateError;
  EventQueryException? nextPublishError;
  int createCalls = 0;
  int updateCalls = 0;
  int publishCalls = 0;
  CreateEventInput? lastCreateInput;
  UpdateEventInput? lastUpdateInput;

  @override
  Future<List<PublishedEvent>> listPublishedByAcademicCenter(
    UuidValue academicCenterId,
  ) async {
    return (eventsByCa[academicCenterId] ?? const [])
        .where((event) => event.isPublished)
        .toList(growable: false);
  }

  @override
  Future<List<PublishedEvent>> listAllByAcademicCenter(
    UuidValue academicCenterId,
  ) async {
    return List.of(eventsByCa[academicCenterId] ?? const []);
  }

  @override
  Future<PublishedEvent> getPublishedDetail({
    required UuidValue academicCenterId,
    required UuidValue eventId,
  }) async {
    final list = eventsByCa[academicCenterId] ?? const [];
    for (final event in list) {
      if (event.id == eventId) {
        return event;
      }
    }
    throw const EventQueryException(
      kind: EventQueryFailureKind.notFound,
      message: 'Os detalhes do evento não estão disponíveis.',
    );
  }

  @override
  Future<PublishedEvent> createEvent({
    required UuidValue academicCenterId,
    required UuidValue authorId,
    required CreateEventInput input,
  }) async {
    createCalls += 1;
    lastCreateInput = input;
    final error = nextCreateError;
    if (error != null) {
      throw error;
    }

    final created = PublishedEvent(
      id: UuidValue.fromString(
        '660e8400-e29b-41d4-a716-446655440${100 + createCalls}',
      ),
      academicCenterId: academicCenterId,
      authorId: authorId,
      title: input.title,
      description: input.description,
      location: input.location,
      startsAt: input.startsAt,
      endsAt: input.endsAt,
      status: input.publishDirectly
          ? EventPublicationStatus.published
          : EventPublicationStatus.draft,
      requiresRegistration: input.requiresRegistration,
      maxCapacity: input.maxCapacity,
      confirmedRegistrations: 0,
      remainingSpots: input.maxCapacity,
      hasAvailableSpots: true,
      registrationDeadline: null,
      publishedAt: input.publishDirectly
          ? DateTime.utc(2026, 11, 20, 12)
          : null,
    );

    final list = eventsByCa.putIfAbsent(academicCenterId, () => []);
    list.insert(0, created);
    return created;
  }

  @override
  Future<PublishedEvent> updateEvent({
    required UuidValue academicCenterId,
    required UuidValue eventId,
    UuidValue? actorId,
    required UpdateEventInput input,
  }) async {
    updateCalls += 1;
    lastUpdateInput = input;
    final error = nextUpdateError;
    if (error != null) {
      throw error;
    }

    final list = eventsByCa[academicCenterId] ?? [];
    final index = list.indexWhere((e) => e.id == eventId);
    if (index == -1) {
      throw const EventQueryException(
        kind: EventQueryFailureKind.notFound,
        message: 'Evento não encontrado.',
      );
    }

    final existing = list[index];
    final nextCap = input.updateMaxCapacity
        ? input.maxCapacity
        : existing.maxCapacity;
    if (nextCap != null && nextCap < existing.confirmedRegistrations) {
      throw const EventQueryException(
        kind: EventQueryFailureKind.capacityBelowRegistered,
        message: 'Não é possível reduzir o limite de vagas abaixo do número atual de inscritos.',
      );
    }

    final updated = existing.copyWith(
      title: input.title,
      description: input.description,
      location: input.location,
      startsAt: input.startsAt,
      endsAt: input.endsAt,
      requiresRegistration: input.requiresRegistration,
      maxCapacity: nextCap,
      clearMaxCapacity: input.updateMaxCapacity && input.maxCapacity == null,
    );
    list[index] = updated;
    return updated;
  }

  @override
  Future<PublishedEvent> publishEventDirectly({
    required UuidValue academicCenterId,
    required UuidValue eventId,
    UuidValue? actorId,
  }) async {
    publishCalls += 1;
    final error = nextPublishError;
    if (error != null) {
      throw error;
    }

    final list = eventsByCa[academicCenterId] ?? [];
    final index = list.indexWhere((e) => e.id == eventId);
    if (index == -1) {
      throw const EventQueryException(
        kind: EventQueryFailureKind.notFound,
        message: 'Evento não encontrado.',
      );
    }

    final published = list[index].copyWith(
      status: EventPublicationStatus.published,
    );
    list[index] = published;
    return published;
  }

  @override
  Future<EventRegistrationRecord> registerInEvent({
    required UuidValue academicCenterId,
    required UuidValue eventId,
  }) {
    throw UnimplementedError();
  }

  @override
  Future<EventRegistrationRecord> cancelRegistration({
    required UuidValue academicCenterId,
    required UuidValue eventId,
  }) {
    throw UnimplementedError();
  }
}

final class _StubHttpAdapter implements HttpClientAdapter {
  _StubHttpAdapter(this.handler);

  final ResponseBody Function(RequestOptions options) handler;
  RequestOptions? lastRequest;

  @override
  void close({bool force = false}) {}

  @override
  Future<ResponseBody> fetch(
    RequestOptions options,
    Stream<List<int>>? requestStream,
    Future<void>? cancelFuture,
  ) async {
    lastRequest = options;
    return handler(options);
  }
}

void main() {
  final caComputacao = AcademicCenterContext(
    id: UuidValue.fromString('550e8400-e29b-41d4-a716-446655440010'),
    name: 'CA de Computação',
    acronym: 'CACOMP',
  );
  final caMatematica = AcademicCenterContext(
    id: UuidValue.fromString('550e8400-e29b-41d4-a716-446655440020'),
    name: 'CA de Matemática',
    acronym: 'CAMAT',
  );
  final managerId = UuidValue.fromString(
    '770e8400-e29b-41d4-a716-446655440099',
  );

  PublishedEvent buildEvent({
    required UuidValue id,
    required UuidValue caId,
    required String title,
    EventPublicationStatus status = EventPublicationStatus.published,
    int? maxCapacity = 30,
    int confirmedRegistrations = 0,
  }) => PublishedEvent(
    id: id,
    academicCenterId: caId,
    authorId: managerId,
    title: title,
    description: 'Descrição oficial do evento.',
    location: 'Auditório FT',
    startsAt: DateTime.utc(2026, 11, 20, 14),
    endsAt: DateTime.utc(2026, 11, 20, 17),
    status: status,
    requiresRegistration: true,
    maxCapacity: maxCapacity,
    confirmedRegistrations: confirmedRegistrations,
    remainingSpots: maxCapacity == null
        ? null
        : (maxCapacity - confirmedRegistrations).clamp(0, maxCapacity),
    hasAvailableSpots:
        maxCapacity == null || confirmedRegistrations < maxCapacity,
    registrationDeadline: null,
    publishedAt: status == EventPublicationStatus.published
        ? DateTime.utc(2026, 11, 1, 10)
        : null,
  );

  Widget wrapWithApp(Widget child) =>
      MaterialApp(theme: createDarkTheme(), home: child);

  group('EventFormValidator (unitário)', () {
    test('valida campos obrigatórios de título, descrição e local', () {
      expect(EventFormValidator.validateTitle(''), isNotNull);
      expect(EventFormValidator.validateTitle('   '), isNotNull);
      expect(EventFormValidator.validateTitle('Semana Acadêmica'), isNull);

      expect(EventFormValidator.validateDescription(''), isNotNull);
      expect(EventFormValidator.validateDescription('Palestras'), isNull);

      expect(EventFormValidator.validateLocation(''), isNotNull);
      expect(EventFormValidator.validateLocation('Auditório'), isNull);
    });

    test('exige término estritamente posterior ao início', () {
      final start = DateTime.utc(2026, 11, 20, 14);
      final earlier = DateTime.utc(2026, 11, 20, 12);
      final later = DateTime.utc(2026, 11, 20, 16);

      expect(EventFormValidator.validatePeriod(null, later), isNotNull);
      expect(EventFormValidator.validatePeriod(start, null), isNotNull);
      expect(EventFormValidator.validatePeriod(start, earlier), isNotNull);
      expect(EventFormValidator.validatePeriod(start, start), isNotNull);
      expect(EventFormValidator.validatePeriod(start, later), isNull);
    });

    test(
      'valida limite opcional de vagas (vazio = sem limite, > 0 válido)',
      () {
        expect(EventFormValidator.validateMaxCapacity(null), isNull);
        expect(EventFormValidator.validateMaxCapacity(''), isNull);
        expect(EventFormValidator.validateMaxCapacity('   '), isNull);
        expect(EventFormValidator.validateMaxCapacity('25'), isNull);
        expect(EventFormValidator.parseMaxCapacity('25'), 25);
        expect(EventFormValidator.parseMaxCapacity(''), isNull);

        expect(EventFormValidator.validateMaxCapacity('0'), isNotNull);
        expect(EventFormValidator.validateMaxCapacity('-5'), isNotNull);
        expect(EventFormValidator.validateMaxCapacity('abc'), isNotNull);
      },
    );
  });

  group('BackendEventsGateway e DTOs (unitário)', () {
    test(
      'mapeia 403 Forbidden para permissionDenied com mensagem clara',
      () async {
        final dio = Dio(BaseOptions(baseUrl: 'https://api.example.com'));
        dio.httpClientAdapter = _StubHttpAdapter(
          (_) => ResponseBody.fromString(
            '{"code":"permission_denied","message":"operação recusada por falta de permissão"}',
            403,
            headers: {
              Headers.contentTypeHeader: [Headers.jsonContentType],
            },
          ),
        );

        final gateway = BackendEventsGateway(EventsApi(dio));

        await expectLater(
          () => gateway.createEvent(
            academicCenterId: caComputacao.id,
            authorId: managerId,
            input: CreateEventInput(
              title: 'Evento',
              description: 'Desc',
              location: 'Local',
              startsAt: DateTime.utc(2026, 11, 20, 14),
              endsAt: DateTime.utc(2026, 11, 20, 16),
              publishDirectly: true,
            ),
          ),
          throwsA(
            isA<EventQueryException>()
                .having(
                  (e) => e.kind,
                  'kind',
                  EventQueryFailureKind.permissionDenied,
                )
                .having((e) => e.message, 'message', contains('permissão')),
          ),
        );
      },
    );

    test('mapeia recusa de redução de vagas abaixo de inscritos para capacityBelowRegistered', () async {
      final dio = Dio(BaseOptions(baseUrl: 'https://api.example.com'));
      dio.httpClientAdapter = _StubHttpAdapter(
        (_) => ResponseBody.fromString(
          '{"code":"validation_error","message":"o limite de vagas não pode ser menor que o número de inscritos"}',
          400,
          headers: {
            Headers.contentTypeHeader: [Headers.jsonContentType],
          },
        ),
      );

      final gateway = BackendEventsGateway(EventsApi(dio));

      await expectLater(
        () => gateway.updateEvent(
          academicCenterId: caComputacao.id,
          eventId: UuidValue.fromString('660e8400-e29b-41d4-a716-446655440001'),
          actorId: managerId,
          input: UpdateEventInput(
            title: 'Evento',
            description: 'Desc',
            location: 'Local',
            startsAt: DateTime.utc(2026, 11, 20, 14),
            endsAt: DateTime.utc(2026, 11, 20, 16),
            maxCapacity: 2,
            updateMaxCapacity: true,
          ),
        ),
        throwsA(
          isA<EventQueryException>().having(
            (e) => e.kind,
            'kind',
            EventQueryFailureKind.capacityBelowRegistered,
          ),
        ),
      );
    });

    test('UpdateEventRequestDto envia max_capacity null ao remover limite e EventDto aceita pending_review', () {
      final req = UpdateEventRequestDto(
        academicCenterId: caComputacao.id,
        actorId: managerId,
        title: 'Editado',
        description: 'Desc',
        location: 'Local',
        startsAt: DateTime.utc(2026, 11, 20, 14),
        endsAt: DateTime.utc(2026, 11, 20, 16),
        maxCapacity: null,
        includeMaxCapacity: true,
      );
      final json = req.toJson();
      expect(json.containsKey('max_capacity'), isTrue);
      expect(json['max_capacity'], isNull);

      final dto = EventDto.fromJson({
        'id': '660e8400-e29b-41d4-a716-446655440001',
        'academic_center_id': caComputacao.id.uuid,
        'author_id': managerId.uuid,
        'title': 'Editado',
        'description': 'Desc',
        'location': 'Local',
        'starts_at': '2026-11-20T14:00:00Z',
        'ends_at': '2026-11-20T16:00:00Z',
        'status': 'pending_review',
        'revision': 2,
        'requires_registration': true,
        'max_capacity': null,
        'remaining_spots': null,
        'has_available_spots': true,
      });
      expect(
        EventPublicationStatus.fromWire(dto.status),
        EventPublicationStatus.pendingApproval,
      );
    });
  });

  group('Controle de acesso e controlador (#90)', () {
    test('permite gestão apenas para usuário autenticado com permissão no CA ativo', () async {
      final gateway = _FakeManagedEventsGateway();

      final unauthenticated = EventsScheduleController(
        gateway: gateway,
        academicCenters: [caComputacao],
        canManageEvents: true,
      );
      expect(unauthenticated.canManageActiveAcademicCenter, isFalse);

      final student = EventsScheduleController(
        gateway: gateway,
        academicCenters: [caComputacao],
        currentUserId: managerId,
        canManageEvents: false,
      );
      expect(student.canManageActiveAcademicCenter, isFalse);
      await expectLater(
        () => student.createEvent(
          CreateEventInput(
            title: 'Bloqueado',
            description: 'Desc',
            location: 'Local',
            startsAt: DateTime.utc(2026, 11, 20, 14),
            endsAt: DateTime.utc(2026, 11, 20, 16),
          ),
        ),
        throwsA(
          isA<EventQueryException>().having(
            (e) => e.kind,
            'kind',
            EventQueryFailureKind.permissionDenied,
          ),
        ),
      );

      final scopedManager = EventsScheduleController(
        gateway: gateway,
        academicCenters: [caComputacao, caMatematica],
        currentUserId: managerId,
        manageableAcademicCenterIds: {caComputacao.id},
      );
      expect(scopedManager.canManageActiveAcademicCenter, isTrue);

      await scopedManager.selectAcademicCenter(caMatematica);
      expect(scopedManager.canManageActiveAcademicCenter, isFalse);
    });
  });

  group('Widgets de gestão de eventos (#87, #89, #90 e #98)', () {
    testWidgets(
      'oculta ações de gestão para estudante comum e exibe para gestor autorizado',
      (tester) async {
        final gateway = _FakeManagedEventsGateway();
        final event = buildEvent(
          id: UuidValue.fromString('660e8400-e29b-41d4-a716-446655440001'),
          caId: caComputacao.id,
          title: 'Palestra Aberta',
        );
        gateway.eventsByCa[caComputacao.id] = [event];

        final studentController = EventsScheduleController(
          gateway: gateway,
          academicCenters: [caComputacao],
          currentUserId: managerId,
          canManageEvents: false,
          canProposeEvents: true,
        );

        await tester.pumpWidget(
          wrapWithApp(
            Scaffold(body: EventsSchedulePage(controller: studentController)),
          ),
        );
        await tester.pumpAndSettle();

        expect(find.byKey(const ValueKey('create-event-button')), findsNothing);
        await tester.tap(find.text('Propor evento'));
        await tester.pumpAndSettle();
        expect(find.text('Publicar diretamente'), findsNothing);
        final submit = find.text('Enviar para homologação');
        await tester.ensureVisible(submit);
        expect(submit, findsOneWidget);
        await tester.pageBack();
        await tester.pumpAndSettle();
        expect(
          find.byKey(ValueKey('edit-event-card-button-${event.id.uuid}')),
          findsNothing,
        );

        final managerController = EventsScheduleController(
          gateway: gateway,
          academicCenters: [caComputacao],
          currentUserId: managerId,
          canManageEvents: true,
        );

        await tester.pumpWidget(
          wrapWithApp(
            Scaffold(body: EventsSchedulePage(controller: managerController)),
          ),
        );
        await tester.pumpAndSettle();

        expect(
          find.byKey(const ValueKey('create-event-button')),
          findsOneWidget,
        );
        expect(
          find.byKey(ValueKey('edit-event-card-button-${event.id.uuid}')),
          findsOneWidget,
        );
      },
    );

    testWidgets(
      'valida campos obrigatórios, período inválido e limite de vagas não positivo no formulário',
      (tester) async {
        final gateway = _FakeManagedEventsGateway();
        final controller = EventsScheduleController(
          gateway: gateway,
          academicCenters: [caComputacao],
          currentUserId: managerId,
          canManageEvents: true,
        );

        await tester.pumpWidget(
          wrapWithApp(
            EventFormPage(
              controller: controller,
              initialStartsAt: DateTime.utc(2026, 11, 20, 16),
              initialEndsAt: DateTime.utc(2026, 11, 20, 14),
            ),
          ),
        );
        await tester.pumpAndSettle();

        await tester.enterText(
          find.byKey(const ValueKey('event-form-max-capacity-field')),
          '0',
        );
        final submitFinder = find.byKey(
          const ValueKey('event-form-submit-button'),
        );
        await tester.ensureVisible(submitFinder);
        await tester.tap(submitFinder);
        await tester.pumpAndSettle();

        expect(find.text('O título do evento é obrigatório.'), findsOneWidget);
        expect(
          find.text('A descrição do evento é obrigatória.'),
          findsOneWidget,
        );
        expect(find.text('O local do evento é obrigatório.'), findsOneWidget);
        expect(
          find.text('O horário de término deve ser posterior ao início.'),
          findsOneWidget,
        );
        expect(
          find.text(
            'Informe um número inteiro positivo de vagas (maior que zero).',
          ),
          findsOneWidget,
        );
        expect(gateway.createCalls, 0);
      },
    );

    testWidgets(
      'cria evento como rascunho com limite de vagas e publica diretamente na agenda',
      (tester) async {
        final gateway = _FakeManagedEventsGateway();
        final controller = EventsScheduleController(
          gateway: gateway,
          academicCenters: [caComputacao],
          currentUserId: managerId,
          canManageEvents: true,
        );

        await tester.pumpWidget(
          wrapWithApp(
            Scaffold(body: EventsSchedulePage(controller: controller)),
          ),
        );
        await tester.pumpAndSettle();

        await tester.tap(find.byKey(const ValueKey('create-event-button')));
        await tester.pumpAndSettle();

        await tester.enterText(
          find.byKey(const ValueKey('event-form-title-field')),
          'Oficina de Flutter',
        );
        await tester.enterText(
          find.byKey(const ValueKey('event-form-description-field')),
          'Prática guiada de desenvolvimento mobile.',
        );
        await tester.enterText(
          find.byKey(const ValueKey('event-form-location-field')),
          'Laboratório LINF',
        );
        await tester.enterText(
          find.byKey(const ValueKey('event-form-max-capacity-field')),
          '25',
        );

        final submitFinder = find.byKey(
          const ValueKey('event-form-submit-button'),
        );
        await tester.ensureVisible(submitFinder);
        await tester.tap(submitFinder);
        await tester.pumpAndSettle();

        expect(gateway.createCalls, 1);
        expect(gateway.lastCreateInput?.publishDirectly, isFalse);
        expect(gateway.lastCreateInput?.maxCapacity, 25);
        expect(find.text('Rascunhos e pendentes'), findsOneWidget);
        expect(find.text('Oficina de Flutter'), findsOneWidget);
        expect(find.text('Rascunho'), findsOneWidget);

        final draftId = controller.draftEvents.single.id;
        final publishButton = find.byKey(
          ValueKey('publish-draft-button-${draftId.uuid}'),
        );
        await tester.ensureVisible(publishButton);
        await tester.tap(publishButton);
        await tester.pumpAndSettle();

        expect(gateway.publishCalls, 1);
        expect(controller.draftEvents, isEmpty);
        expect(controller.events.single.title, 'Oficina de Flutter');
        expect(find.text('Rascunhos e pendentes'), findsNothing);
      },
    );

    testWidgets(
      'edita evento pelos detalhes, trata erro de redução de vagas e permite remover o limite',
      (tester) async {
        final gateway = _FakeManagedEventsGateway();
        final event = buildEvent(
          id: UuidValue.fromString('660e8400-e29b-41d4-a716-446655440055'),
          caId: caComputacao.id,
          title: 'Hackathon CApp',
          maxCapacity: 20,
          confirmedRegistrations: 10,
        );
        gateway.eventsByCa[caComputacao.id] = [event];

        final controller = EventsScheduleController(
          gateway: gateway,
          academicCenters: [caComputacao],
          currentUserId: managerId,
          canManageEvents: true,
        );
        await controller.loadEvents();

        await tester.pumpWidget(
          wrapWithApp(
            EventDetailPage(
              controller: controller,
              eventId: event.id,
              initialEvent: event,
            ),
          ),
        );
        await tester.pumpAndSettle();

        await tester.tap(find.byKey(const ValueKey('edit-event-button')));
        await tester.pumpAndSettle();

        // Tenta reduzir abaixo dos 10 inscritos atuais -> erro amigável
        await tester.enterText(
          find.byKey(const ValueKey('event-form-max-capacity-field')),
          '5',
        );
        final submitFinder = find.byKey(
          const ValueKey('event-form-submit-button'),
        );
        await tester.ensureVisible(submitFinder);
        await tester.tap(submitFinder);
        await tester.pumpAndSettle();

        expect(
          find.text(
            'Não é possível reduzir o limite de vagas abaixo do número atual de inscritos.',
          ),
          findsOneWidget,
        );

        // Remove o limite de vagas clicando no botão de limpar e atualiza o título
        await tester.enterText(
          find.byKey(const ValueKey('event-form-title-field')),
          'Hackathon CApp 2026',
        );
        final clearButton = find.byKey(
          const ValueKey('event-form-clear-capacity-button'),
        );
        await tester.ensureVisible(clearButton);
        await tester.tap(clearButton);
        await tester.pumpAndSettle();

        await tester.ensureVisible(submitFinder);
        await tester.tap(submitFinder);
        await tester.pumpAndSettle();

        expect(gateway.lastUpdateInput?.updateMaxCapacity, isTrue);
        expect(gateway.lastUpdateInput?.maxCapacity, isNull);
        expect(find.text('Hackathon CApp 2026'), findsOneWidget);
        expect(find.textContaining('Vagas ilimitadas'), findsOneWidget);
      },
    );

    testWidgets(
      'exibe erro amigável de permissão negada (403) ao tentar criar evento sem autorização no backend',
      (tester) async {
        final gateway = _FakeManagedEventsGateway()
          ..nextCreateError = const EventQueryException(
            kind: EventQueryFailureKind.permissionDenied,
            message: 'Você não tem permissão para gerenciar eventos neste Centro Acadêmico.',
          );
        final controller = EventsScheduleController(
          gateway: gateway,
          academicCenters: [caComputacao],
          currentUserId: managerId,
          canManageEvents: true,
        );

        await tester.pumpWidget(
          wrapWithApp(
            EventFormPage(
              controller: controller,
              initialStartsAt: DateTime.utc(2026, 11, 20, 14),
              initialEndsAt: DateTime.utc(2026, 11, 20, 16),
            ),
          ),
        );
        await tester.pumpAndSettle();

        await tester.enterText(
          find.byKey(const ValueKey('event-form-title-field')),
          'Evento Restrito',
        );
        await tester.enterText(
          find.byKey(const ValueKey('event-form-description-field')),
          'Teste de recusa 403.',
        );
        await tester.enterText(
          find.byKey(const ValueKey('event-form-location-field')),
          'Sala 1',
        );

        final submitFinder = find.byKey(
          const ValueKey('event-form-submit-button'),
        );
        await tester.ensureVisible(submitFinder);
        await tester.tap(submitFinder);
        await tester.pumpAndSettle();

        expect(
          find.text(
            'Você não tem permissão para gerenciar eventos neste Centro Acadêmico.',
          ),
          findsOneWidget,
        );
      },
    );
  });
}
