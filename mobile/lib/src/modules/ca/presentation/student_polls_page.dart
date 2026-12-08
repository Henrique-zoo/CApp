/// Lista, criação e participação nas consultas estudantis de um CA.
library;

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../application/student_polls.dart';
import 'poll_discussion_page.dart';
import 'student_poll_form.dart';

/// Ponto de entrada para as consultas do Centro Acadêmico selecionado.
class StudentPollsPage extends StatefulWidget {
  const StudentPollsPage({
    super.key,
    required this.gateway,
    required this.center,
    required this.isStudent,
    required this.canManage,
  });

  final StudentPollsGateway gateway;
  final UuidValue center;
  final bool isStudent;
  final bool canManage;

  @override
  State<StudentPollsPage> createState() => _StudentPollsPageState();
}

class _StudentPollsPageState extends State<StudentPollsPage> {
  late Future<List<StudentPoll>> _polls = widget.gateway.list(widget.center);

  void _reload() {
    setState(() {
      _polls = widget.gateway.list(widget.center);
    });
  }

  Future<void> _create() async {
    final created = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (_) => StudentPollForm(
          save: (draft) => widget.gateway.create(widget.center, draft),
        ),
      ),
    );
    if (mounted && created == true) _reload();
  }

  Future<void> _open(StudentPoll poll) async {
    await Navigator.of(context).push<void>(
      MaterialPageRoute(
        builder: (_) => _PollDetails(
          gateway: widget.gateway,
          center: widget.center,
          pollId: poll.id,
          isStudent: widget.isStudent,
          canManage: widget.canManage,
        ),
      ),
    );
    if (mounted) _reload();
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    floatingActionButton: widget.canManage
        ? FloatingActionButton.extended(
            onPressed: _create,
            icon: const Icon(Icons.add),
            label: const Text('Nova consulta'),
          )
        : null,
    body: FutureBuilder(
      future: _polls,
      builder: (context, snapshot) {
        if (snapshot.connectionState != ConnectionState.done) {
          return const Center(child: CircularProgressIndicator());
        }
        if (snapshot.hasError) {
          return Center(
            child: TextButton(
              onPressed: _reload,
              child: const Text('Tentar novamente'),
            ),
          );
        }
        final polls = snapshot.requireData;
        if (polls.isEmpty) {
          return const Center(child: Text('Nenhuma consulta neste CA.'));
        }
        return ListView(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 88),
          children: [
            for (final poll in polls)
              ListTile(
                title: Text(poll.title),
                subtitle: Text(_status(poll, DateTime.now())),
                trailing: const Icon(Icons.chevron_right),
                onTap: () => _open(poll),
              ),
          ],
        );
      },
    ),
  );
}

bool _ended(StudentPoll poll, DateTime now) =>
    poll.closed || (poll.endsAt != null && !now.isBefore(poll.endsAt!));

String _status(StudentPoll poll, DateTime now) {
  if (poll.options.isEmpty) {
    if (_ended(poll, now)) return 'Consulta encerrada';
    if (now.isBefore(poll.startsAt)) return 'Consulta agendada';
    return 'Discussão disponível';
  }
  if (_ended(poll, now)) return 'Votação encerrada';
  if (now.isBefore(poll.startsAt)) return 'Votação agendada';
  return 'Votação aberta';
}

class _PollDetails extends StatefulWidget {
  const _PollDetails({
    required this.gateway,
    required this.center,
    required this.pollId,
    required this.isStudent,
    required this.canManage,
  });

  final StudentPollsGateway gateway;
  final UuidValue center;
  final UuidValue pollId;
  final bool isStudent;
  final bool canManage;

  @override
  State<_PollDetails> createState() => _PollDetailsState();
}

class _PollDetailsState extends State<_PollDetails> {
  late Future<StudentPoll> _details = _load();
  UuidValue? _option;
  bool _saving = false;
  bool _voted = false;
  String? _error;

  Future<StudentPoll> _load() =>
      widget.gateway.details(widget.center, widget.pollId);

  Future<void> _vote(UuidValue option) async {
    try {
      await widget.gateway.vote(widget.center, widget.pollId, option);
    } on StudentPollFailure catch (failure) {
      if (!failure.alreadyVoted) rethrow;
    }
    if (!mounted) return;
    setState(() {
      _voted = true;
      _details = _load();
    });
  }

  Future<void> _close({required bool hasVoting}) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(hasVoting ? 'Encerrar votação?' : 'Encerrar consulta?'),
        content: Text(
          hasVoting
              ? 'O resultado será exibido e a consulta deixará de receber votos.'
              : 'A discussão continuará disponível para seu público.',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('Cancelar'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, true),
            child: const Text('Encerrar'),
          ),
        ],
      ),
    );
    if (!mounted || confirmed != true) return;
    final closed = await widget.gateway.close(widget.center, widget.pollId);
    if (!mounted) return;
    setState(() {
      _details = Future.value(closed);
    });
  }

  Future<void> _run(Future<void> Function() action) async {
    if (_saving) return;
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await action();
    } on StudentPollFailure catch (failure) {
      if (mounted) setState(() => _error = failure.message);
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('Consulta estudantil')),
    body: FutureBuilder(
      future: _details,
      builder: (context, snapshot) {
        if (snapshot.connectionState != ConnectionState.done) {
          return const Center(child: CircularProgressIndicator());
        }
        if (snapshot.hasError) {
          return Center(
            child: TextButton(
              onPressed: () => setState(() {
                _details = _load();
              }),
              child: const Text('Tentar novamente'),
            ),
          );
        }
        final poll = snapshot.requireData;
        final now = DateTime.now();
        final ended = _ended(poll, now);
        final hasVoting = poll.options.isNotEmpty;
        final voted = poll.hasVoted || _voted;
        final canVote =
            widget.isStudent &&
            hasVoting &&
            poll.eligibleToVote &&
            !voted &&
            !ended &&
            !now.isBefore(poll.startsAt);
        final dates = MaterialLocalizations.of(context);
        return ListView(
          padding: const EdgeInsets.all(16),
          children: [
            Text(poll.title, style: Theme.of(context).textTheme.headlineSmall),
            if (poll.description case final description?)
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 12),
                child: Text(description),
              ),
            Text(_status(poll, now)),
            if (hasVoting)
              Text(poll.identified ? 'Voto identificado' : 'Voto secreto'),
            if (hasVoting && poll.representedCoursesOnly)
              const Text(
                'Votação para estudantes dos cursos representados pelo CA.',
              ),
            Text('Início em ${dates.formatCompactDate(poll.startsAt)}'),
            if (poll.endsAt case final end?)
              Text(
                'Fim em ${dates.formatCompactDate(end)} às '
                '${dates.formatTimeOfDay(TimeOfDay.fromDateTime(end))}',
              ),
            const SizedBox(height: 16),
            if (voted) const Text('Seu voto está registrado.'),
            if (hasVoting &&
                widget.isStudent &&
                !poll.eligibleToVote &&
                !ended &&
                !voted)
              const Text(
                'Seu vínculo acadêmico está fora do público desta consulta.',
              ),
            if (hasVoting && ended && !poll.resultsVisible)
              const Text(
                'O resultado está disponível para o público configurado.',
              ),
            if (hasVoting && poll.resultsVisible && (ended || poll.identified))
              Text('Total de votos registrados: ${poll.totalVotes}'),
            if (poll.discussionAudience != null)
              OutlinedButton(
                onPressed: () => Navigator.of(context).push<void>(
                  MaterialPageRoute(
                    builder: (_) => PollDiscussionPage(
                      load: () => widget.gateway.discussion(
                        widget.center,
                        widget.pollId,
                      ),
                      send: (message) => widget.gateway.discuss(
                        widget.center,
                        widget.pollId,
                        message,
                      ),
                    ),
                  ),
                ),
                child: const Text('Abrir discussão'),
              ),
            RadioGroup<UuidValue>(
              groupValue: _option,
              onChanged: (value) => setState(() => _option = value),
              child: Column(
                children: [
                  for (final option in poll.options)
                    if (canVote)
                      RadioListTile<UuidValue>(
                        value: option.id,
                        enabled: !_saving,
                        title: Text(option.title),
                        secondary: poll.resultsVisible && poll.identified
                            ? Text('${option.votes} voto(s)')
                            : null,
                      )
                    else
                      ListTile(
                        title: Text(option.title),
                        trailing:
                            poll.resultsVisible && (ended || poll.identified)
                            ? Text('${option.votes} voto(s)')
                            : null,
                      ),
                ],
              ),
            ),
            if (canVote)
              FilledButton(
                onPressed: _saving || _option == null
                    ? null
                    : () => _run(() => _vote(_option!)),
                child: const Text('Confirmar voto'),
              ),
            if (widget.canManage && !poll.closed)
              OutlinedButton(
                onPressed: _saving
                    ? null
                    : () => _run(() => _close(hasVoting: hasVoting)),
                child: Text(
                  hasVoting ? 'Encerrar votação' : 'Encerrar consulta',
                ),
              ),
            if (_error case final error?)
              Text(
                error,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
          ],
        );
      },
    ),
  );
}
