/// Consultas estudantis com enquete no Centro Acadêmico.
library;

import 'package:uuid/uuid.dart';

/// Opção de voto e sua contagem apurada.
typedef StudentPollOption = ({UuidValue id, String title, int votes});

/// Proposta, período de votação e resultados agregados de uma consulta.
typedef StudentPoll = ({
  UuidValue id,
  String title,
  String? description,
  DateTime startsAt,
  DateTime? endsAt,
  bool closed,
  bool identified,
  bool hasVoted,
  bool eligibleToVote,
  bool resultsVisible,
  bool representedCoursesOnly,
  String? discussionAudience,
  int totalVotes,
  List<StudentPollOption> options,
});

/// Dados necessários para criar uma enquete.
typedef StudentPollDraft = ({
  String title,
  String description,
  List<String> options,
  DateTime? startsAt,
  DateTime? endsAt,
  bool representedCoursesOnly,
  bool secret,
  String? discussionAudience,
  bool restrictedAccess,
  bool restrictedResults,
});

typedef StudentPollMessage = ({String author, String body});

/// Operações disponíveis nas consultas do CA.
abstract interface class StudentPollsGateway {
  Future<List<StudentPoll>> list(UuidValue center);
  Future<StudentPoll> details(UuidValue center, UuidValue poll);
  Future<void> create(UuidValue center, StudentPollDraft draft);
  Future<void> vote(UuidValue center, UuidValue poll, UuidValue option);
  Future<StudentPoll> close(UuidValue center, UuidValue poll);
  Future<List<StudentPollMessage>> discussion(UuidValue center, UuidValue poll);
  Future<void> discuss(UuidValue center, UuidValue poll, String body);
}

/// Diagnóstico apresentado sem expor a resposta técnica do servidor.
class StudentPollFailure implements Exception {
  const StudentPollFailure(this.message, {this.alreadyVoted = false});

  final String message;
  final bool alreadyVoted;
}
