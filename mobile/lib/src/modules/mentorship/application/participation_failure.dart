/// Falhas da inscrição e do gerenciamento de participantes (§ 9.1).
library;

/// Motivo pelo qual uma operação de participação não foi concluída.
///
/// Mapeia o envelope `ApiError` do servidor e as recusas locais. A mensagem
/// técnica nunca é parte do contrato: a interface escolhe o texto pelo motivo.
enum ParticipationFailureReason {
  /// A conta não tem verificação estudantil válida na instituição do CA (403
  /// `mentorship_not_eligible`, `not_verified_student`).
  notEligible,

  /// Veterano de curso fora do alcance do programa (403
  /// `mentorship_not_eligible`, `course_not_allowed`).
  courseNotAllowed,

  /// A conta já está inscrita neste programa (409).
  alreadyEnrolled,

  /// O programa não aceita inscrições agora: rascunho, encerrado ou fora da
  /// janela de vigência (409).
  enrollmentClosed,

  /// A inscrição não está em estado que permita a operação, por exemplo sair
  /// de novo depois de já ter saído (409).
  invalidState,

  /// A conta não pode gerir os participantes do programa (403).
  forbidden,

  /// Programa ou centro acadêmico inexistente (404).
  notFound,

  /// A conta não está inscrita no programa (404).
  notEnrolled,

  /// Pedido recusado pelo servidor como malformado (400).
  invalidRequest,

  /// Sem sessão válida (401).
  unauthorized,

  /// Rede ou servidor indisponível; vale tentar de novo.
  unavailable,

  /// Resposta fora do contrato.
  unexpectedResponse,
}

/// Exceção tipada das operações de `ParticipationService`.
final class ParticipationFailure implements Exception {
  /// Cria a falha.
  const ParticipationFailure(this.reason);

  /// Classificação para a interface.
  final ParticipationFailureReason reason;

  @override
  String toString() => 'ParticipationFailure($reason)';
}
