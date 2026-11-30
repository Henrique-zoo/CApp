/// Textos públicos da inscrição e do gerenciamento de participantes (§ 9.1).
///
/// A interface escolhe a mensagem pelo motivo tipado da falha; o texto técnico
/// do servidor não faz parte do contrato e nunca é exibido.
library;

import '../application/models/participant_role.dart';
import '../application/models/participant_status.dart';
import '../application/participation_failure.dart';

/// Rótulo apresentado para [role].
String participantRoleLabel(ParticipantRole role) => switch (role) {
  ParticipantRole.calouro => 'Calouro',
  ParticipantRole.veterano => 'Veterano',
};

/// Descrição curta do que [role] significa no programa.
String participantRoleHint(ParticipantRole role) => switch (role) {
  ParticipantRole.calouro => 'Quero receber um padrinho.',
  ParticipantRole.veterano => 'Quero apadrinhar calouros.',
};

/// Rótulo apresentado para [status].
String participantStatusLabel(ParticipantStatus status) => switch (status) {
  ParticipantStatus.active => 'Ativo',
  ParticipantStatus.inactive => 'Inativo',
};

/// Mensagem para [failure], sem expor detalhes técnicos.
String participationFailureMessage(ParticipationFailure failure) =>
    switch (failure.reason) {
      ParticipationFailureReason.notEligible =>
        'Você precisa de uma verificação estudantil válida na instituição '
            'deste CA para participar do apadrinhamento.',
      ParticipationFailureReason.courseNotAllowed =>
        'Este programa só aceita veteranos dos cursos representados pelo CA. '
            'O seu curso está fora desse alcance.',
      ParticipationFailureReason.alreadyEnrolled =>
        'Você já está inscrito neste programa.',
      ParticipationFailureReason.enrollmentClosed =>
        'Este programa não aceita inscrições no momento.',
      ParticipationFailureReason.invalidState =>
        'Essa ação não é possível na situação atual da inscrição.',
      ParticipationFailureReason.forbidden =>
        'Você não tem a permissão "Gerenciar o apadrinhamento" neste CA.',
      ParticipationFailureReason.notFound =>
        'O programa de apadrinhamento não foi encontrado.',
      ParticipationFailureReason.notEnrolled =>
        'Você não está inscrito neste programa.',
      ParticipationFailureReason.invalidRequest =>
        'O pedido foi recusado. Confira os dados e tente novamente.',
      ParticipationFailureReason.unauthorized =>
        'Sua sessão expirou. Entre novamente para continuar.',
      ParticipationFailureReason.unavailable =>
        'Não foi possível falar com o servidor. Tente novamente.',
      ParticipationFailureReason.unexpectedResponse =>
        'O servidor respondeu de forma inesperada. Tente novamente mais tarde.',
    };

/// Data local no formato `dd/mm/aaaa`.
String participationDate(DateTime date) {
  final local = date.toLocal();
  final day = local.day.toString().padLeft(2, '0');
  final month = local.month.toString().padLeft(2, '0');
  return '$day/$month/${local.year}';
}
