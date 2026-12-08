/// Traduz os dados da API de consultas para o módulo do CA.
library;

import 'package:dio/dio.dart';
import 'package:uuid/uuid.dart';

import '../../../infrastructure/backend/ca/student_polls_api.dart';
import '../application/student_polls.dart';

/// Adaptador do catálogo e das ações sobre enquetes.
final class BackendStudentPolls implements StudentPollsGateway {
  const BackendStudentPolls(this._api);

  final StudentPollsApi _api;

  @override
  Future<List<StudentPoll>> list(UuidValue center) => _request(() async {
    final response = await _api.list(center);
    return response.cast<Map<String, dynamic>>().map(_poll).toList();
  });

  @override
  Future<StudentPoll> details(UuidValue center, UuidValue poll) =>
      _request(() async => _poll(await _api.details(center, poll)));

  @override
  Future<void> create(UuidValue center, StudentPollDraft draft) => _request(
    () => _api.create(center, {
      'title': draft.title,
      'description': draft.description.isEmpty ? null : draft.description,
      'options': draft.options,
      'startsAt': draft.startsAt?.toUtc().toIso8601String(),
      'endsAt': draft.endsAt?.toUtc().toIso8601String(),
      'voteModality': draft.secret ? 'secret' : 'identified',
      if (draft.representedCoursesOnly) 'targetAudience': 'represented_courses',
      'discussionAudience': ?draft.discussionAudience,
      if (draft.restrictedAccess) 'accessAudience': 'represented_courses',
      if (draft.restrictedResults) 'resultsAudience': 'represented_courses',
    }),
  );

  @override
  Future<void> vote(UuidValue center, UuidValue poll, UuidValue option) =>
      _request(() => _api.vote(center, poll, option));

  @override
  Future<StudentPoll> close(UuidValue center, UuidValue poll) =>
      _request(() async => _poll(await _api.close(center, poll)));

  @override
  Future<List<StudentPollMessage>> discussion(
    UuidValue center,
    UuidValue poll,
  ) => _request(
    () async => [
      for (final row in (await _api.discussion(
        center,
        poll,
      )).cast<Map<String, dynamic>>())
        (author: row['author'] as String, body: row['body'] as String),
    ],
  );

  @override
  Future<void> discuss(UuidValue center, UuidValue poll, String body) =>
      _request(() => _api.discuss(center, poll, body));

  StudentPoll _poll(Map<String, dynamic> data) => (
    id: UuidValue.withFormatValidation(data['id'] as String),
    title: data['title'] as String,
    description: data['description'] as String?,
    startsAt: DateTime.parse(data['startsAt'] as String).toLocal(),
    endsAt: switch (data['endsAt'] as String?) {
      final date? => DateTime.parse(date).toLocal(),
      null => null,
    },
    closed: data['status'] == 'closed',
    identified: data['voteModality'] == 'identified',
    hasVoted: data['hasVoted'] == true,
    eligibleToVote: data['eligibleToVote'] != false,
    resultsVisible: data['resultsVisible'] != false,
    representedCoursesOnly: data['targetAudience'] == 'represented_courses',
    discussionAudience: data['discussionAudience'] as String?,
    totalVotes: data['totalVotes'] as int,
    options: [
      for (final option
          in (data['options'] as List).cast<Map<String, dynamic>>())
        (
          id: UuidValue.withFormatValidation(option['id'] as String),
          title: option['title'] as String,
          votes: option['voteCount'] as int,
        ),
    ],
  );

  Future<T> _request<T>(Future<T> Function() call) async {
    try {
      return await call();
    } on DioException catch (failure) {
      final data = failure.response?.data;
      final error = data is Map ? data['error'] : null;
      throw switch (error is Map ? error['code'] : null) {
        'duplicate_vote' => const StudentPollFailure(
          'Seu voto já está registrado.',
          alreadyVoted: true,
        ),
        'student_not_eligible' => const StudentPollFailure(
          'Seu vínculo acadêmico não permite votar nesta consulta.',
        ),
        'discussion_forbidden' => const StudentPollFailure(
          'Seu vínculo acadêmico está fora do público da discussão.',
        ),
        'user_not_permitted_in_ca' => const StudentPollFailure(
          'Sua conta não tem permissão para gerenciar esta consulta.',
        ),
        'poll_closed' || 'poll_voting_ended' => const StudentPollFailure(
          'O período de votação já terminou.',
        ),
        'poll_voting_not_started' => const StudentPollFailure(
          'O período de votação ainda não começou.',
        ),
        'invalid_poll_dates' => const StudentPollFailure(
          'Informe um período válido para a votação.',
        ),
        'invalid_poll_options' => const StudentPollFailure(
          'Informe pelo menos duas opções diferentes e válidas.',
        ),
        'invalid_poll_title' ||
        'invalid_poll_description' => const StudentPollFailure(
          'Confira o título e a descrição da consulta.',
        ),
        _ => const StudentPollFailure(
          'Não foi possível acessar a consulta. Tente novamente.',
        ),
      };
    }
  }
}
