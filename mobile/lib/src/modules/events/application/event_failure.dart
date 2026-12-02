/// Diagnósticos e exceções da camada de aplicação para consultas, gestão e inscrições em eventos.
library;

/// Categorias semânticas de falha ao consultar, gerenciar ou inscrever-se em eventos.
enum EventQueryFailureKind {
  /// O evento solicitado não existe, não está publicado ou pertence a outro CA.
  notFound,

  /// O usuário autenticado não possui permissão para gerenciar eventos neste CA (`403 Forbidden`).
  permissionDenied,

  /// O identificador do CA ativo ou parâmetro obrigatório está ausente/inválido.
  invalidRequest,

  /// O backend recusou a redução do limite de vagas abaixo do número atual de inscritos.
  capacityBelowRegistered,

  /// O evento atingiu o limite máximo de participantes (`409 event_full`).
  eventFull,

  /// O usuário já possui inscrição ativa no evento (`409 already_registered`).
  alreadyRegistered,

  /// Não há inscrição ativa para cancelar (`409 no_active_registration`).
  noActiveRegistration,

  /// O evento não está disponível para inscrição (`422 event_not_available`).
  eventNotAvailable,

  /// O prazo de inscrição para o evento já foi encerrado.
  deadlinePassed,

  /// Falha de comunicação, tempo esgotado ou indisponibilidade do servidor.
  unavailable,

  /// Erro inesperado ao interpretar ou processar a resposta.
  unexpected,
}

/// Exceção tipada lançada pelos casos de uso de visualização, gestão e participação em eventos.
final class EventQueryException implements Exception {
  const EventQueryException({
    required this.kind,
    required this.message,
    this.cause,
  });

  final EventQueryFailureKind kind;
  final String message;
  final Object? cause;

  @override
  String toString() => 'EventQueryException($kind: $message)';
}
