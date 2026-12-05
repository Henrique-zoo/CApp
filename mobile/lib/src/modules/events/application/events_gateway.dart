/// Porta de saída para consulta de eventos publicados, detalhes, gestão e inscrição.
library;

import 'package:uuid/uuid.dart';

import 'event_models.dart';

/// Contrato de comunicação da camada de aplicação com a fonte de dados de eventos.
abstract interface class EventsGateway {
  /// Lista os eventos publicados do Centro Acadêmico identificado por [academicCenterId].
  Future<List<PublishedEvent>> listPublishedByAcademicCenter(
    UuidValue academicCenterId,
  );

  /// Lista todos os eventos do Centro Acadêmico (incluindo rascunhos) para uso da gestão.
  Future<List<PublishedEvent>> listAllByAcademicCenter(
    UuidValue academicCenterId,
  );

  /// Busca as informações detalhadas de um evento publicado específico em [academicCenterId].
  Future<PublishedEvent> getPublishedDetail({
    required UuidValue academicCenterId,
    required UuidValue eventId,
  });

  /// Cria um novo evento (rascunho ou publicado diretamente) no CA [academicCenterId].
  Future<PublishedEvent> createEvent({
    required UuidValue academicCenterId,
    required UuidValue authorId,
    required CreateEventInput input,
  });

  /// Atualiza os dados e o limite opcional de vagas de um evento existente no CA [academicCenterId].
  Future<PublishedEvent> updateEvent({
    required UuidValue academicCenterId,
    required UuidValue eventId,
    UuidValue? actorId,
    required UpdateEventInput input,
  });

  /// Publica diretamente um evento em rascunho no CA [academicCenterId].
  Future<PublishedEvent> publishEventDirectly({
    required UuidValue academicCenterId,
    required UuidValue eventId,
    UuidValue? actorId,
  });

  /// Registra uma decisão de homologação da revisão específica.
  Future<PublishedEvent> reviewEvent(PublishedEvent event, bool approved);

  /// Realiza a inscrição do participante autenticado no evento [eventId] do CA [academicCenterId].
  Future<EventRegistrationRecord> registerInEvent({
    required UuidValue academicCenterId,
    required UuidValue eventId,
  });

  /// Cancela a inscrição ativa do participante autenticado no evento [eventId] do CA [academicCenterId].
  Future<EventRegistrationRecord> cancelRegistration({
    required UuidValue academicCenterId,
    required UuidValue eventId,
  });
}
