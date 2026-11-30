/// Tela de inscrição do estudante no apadrinhamento (§ 9.1).
library;

import 'dart:async';

import 'package:flutter/material.dart';

import '../application/models/mentorship_participant.dart';
import '../application/models/open_program.dart';
import '../application/models/participant_role.dart';
import '../application/participation_failure.dart';
import '../application/participation_service.dart';
import 'participation_message.dart';

/// Programas abertos do CA com a situação do estudante em cada um.
///
/// Para cada programa aberto, mostra a inscrição existente (papel, data de
/// entrada e saída) ou o formulário de inscrição: o estudante declara o papel
/// (calouro ou veterano) e confirma. O papel não pode ser corrigido depois e a
/// saída é definitiva para o programa, por isso as duas ações pedem confirmação.
///
/// Elegibilidade, janela de inscrição e curso permitido são decididos pelo
/// servidor; a tela apresenta as recusas pelo motivo tipado. Sair apenas
/// desativa a inscrição: vínculos vigentes não são encerrados aqui (§ 9.2).
///
/// O widget é um corpo de página, sem `Scaffold`, para poder ocupar uma aba ou
/// uma rota. A sessão e a navegação pertencem à composição.
class ParticipationPage extends StatefulWidget {
  /// Cria a tela sobre [service] para os programas do CA [caId].
  const ParticipationPage({
    super.key,
    required this.service,
    required this.caId,
  });

  /// Casos de uso da inscrição.
  final ParticipationService service;

  /// Centro acadêmico cujos programas abertos são listados.
  final String caId;

  @override
  State<ParticipationPage> createState() => _ParticipationPageState();
}

/// Programa aberto e a inscrição da conta nele, quando existe.
class _Entry {
  const _Entry(this.program, this.participant);

  final OpenProgram program;
  final MentorshipParticipant? participant;
}

class _ParticipationPageState extends State<ParticipationPage> {
  List<_Entry> _entries = const [];
  final _selected = <String, ParticipantRole>{};

  bool _loading = true;
  String? _loadError;
  String? _busyProgram;
  String? _error;
  String? _success;

  @override
  void initState() {
    super.initState();
    unawaited(_load());
  }

  @override
  void didUpdateWidget(ParticipationPage oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.caId != widget.caId) unawaited(_load());
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _loadError = null;
      _error = null;
      _success = null;
    });
    try {
      final programs = await widget.service.listOpenPrograms(widget.caId);
      final entries = await Future.wait([
        for (final program in programs)
          widget.service
              .readOwn(program.id)
              .then((participant) => _Entry(program, participant)),
      ]);
      if (!mounted) return;
      setState(() {
        _entries = entries;
        _selected.removeWhere(
          (id, _) => !entries.any((entry) => entry.program.id == id),
        );
        _loading = false;
      });
    } on ParticipationFailure catch (failure) {
      if (!mounted) return;
      setState(() {
        _loading = false;
        _loadError = participationFailureMessage(failure);
      });
    }
  }

  void _replace(String programId, MentorshipParticipant participant) {
    _entries = [
      for (final entry in _entries)
        entry.program.id == programId
            ? _Entry(entry.program, participant)
            : entry,
    ];
  }

  Future<bool> _confirm({
    required String title,
    required String content,
    required String action,
  }) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(title),
        content: Text(content),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: const Text('Cancelar'),
          ),
          FilledButton(
            key: const Key('confirm-action'),
            onPressed: () => Navigator.pop(context, true),
            child: Text(action),
          ),
        ],
      ),
    );
    return confirmed == true && mounted;
  }

  Future<void> _run(OpenProgram program, Future<void> Function() action) async {
    if (_busyProgram != null) return;
    setState(() {
      _busyProgram = program.id;
      _error = null;
      _success = null;
    });
    try {
      await action();
    } on ParticipationFailure catch (failure) {
      if (!mounted) return;
      setState(() => _error = participationFailureMessage(failure));
    } finally {
      if (mounted) setState(() => _busyProgram = null);
    }
  }

  Future<void> _enroll(OpenProgram program) async {
    final role = _selected[program.id];
    if (role == null) return;
    final confirmed = await _confirm(
      title: 'Inscrever-se como ${participantRoleLabel(role).toLowerCase()}?',
      content:
          'O papel não pode ser alterado depois da inscrição. Se escolher '
          'errado, não há como corrigir neste programa.',
      action: 'Inscrever-se',
    );
    if (!confirmed) return;
    await _run(program, () async {
      final participant = await widget.service.enroll(program.id, role);
      if (!mounted) return;
      setState(() {
        _replace(program.id, participant);
        _success = 'Inscrição feita como ${participantRoleLabel(role)}.';
      });
    });
  }

  Future<void> _leave(OpenProgram program) async {
    final confirmed = await _confirm(
      title: 'Sair do programa?',
      content:
          'Você deixa de participar de "${program.name}" e não poderá se '
          'inscrever de novo neste programa. Vínculos vigentes não são '
          'encerrados por esta ação.',
      action: 'Sair',
    );
    if (!confirmed) return;
    await _run(program, () async {
      final participant = await widget.service.leave(program.id);
      if (!mounted) return;
      setState(() {
        _replace(program.id, participant);
        _success = 'Você saiu do programa.';
      });
    });
  }

  @override
  Widget build(BuildContext context) {
    if (_loading) {
      return const Center(
        child: CircularProgressIndicator(
          semanticsLabel: 'Carregando programas abertos',
        ),
      );
    }
    if (_loadError case final message?) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(message, textAlign: TextAlign.center),
              const SizedBox(height: 12),
              FilledButton(
                onPressed: _load,
                child: const Text('Tentar novamente'),
              ),
            ],
          ),
        ),
      );
    }

    final theme = Theme.of(context);
    return RefreshIndicator(
      onRefresh: _load,
      child: ListView(
        padding: const EdgeInsets.all(20),
        children: [
          Text('Participação', style: theme.textTheme.headlineSmall),
          const SizedBox(height: 12),
          if (_error case final message?)
            _Notice(
              key: const Key('participation-error'),
              message: message,
              color: theme.colorScheme.error,
            ),
          if (_success case final message?)
            _Notice(
              key: const Key('participation-success'),
              message: message,
              color: theme.colorScheme.primary,
            ),
          if (_entries.isEmpty)
            const Text('Nenhum programa aberto à inscrição neste CA.'),
          for (final entry in _entries)
            _ProgramCard(
              key: ValueKey(entry.program.id),
              program: entry.program,
              participant: entry.participant,
              selected: _selected[entry.program.id],
              busy: _busyProgram == entry.program.id,
              locked: _busyProgram != null,
              onSelect: (role) =>
                  setState(() => _selected[entry.program.id] = role),
              onEnroll: () => _enroll(entry.program),
              onLeave: () => _leave(entry.program),
            ),
        ],
      ),
    );
  }
}

/// Cartão de um programa aberto com a inscrição ou o formulário dela.
class _ProgramCard extends StatelessWidget {
  const _ProgramCard({
    super.key,
    required this.program,
    required this.participant,
    required this.selected,
    required this.busy,
    required this.locked,
    required this.onSelect,
    required this.onEnroll,
    required this.onLeave,
  });

  final OpenProgram program;
  final MentorshipParticipant? participant;
  final ParticipantRole? selected;
  final bool busy;
  final bool locked;
  final ValueChanged<ParticipantRole> onSelect;
  final VoidCallback onEnroll;
  final VoidCallback onLeave;

  String get _validity {
    final starts = participationDate(program.startsAt);
    final ends = program.endsAt;
    return ends == null
        ? 'A partir de $starts'
        : '$starts a ${participationDate(ends)}';
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final current = participant;
    return Card(
      margin: const EdgeInsets.only(bottom: 16),
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(program.name, style: theme.textTheme.titleMedium),
            const SizedBox(height: 4),
            Text('Vigência: $_validity'),
            Text('Padrinhos por calouro: ${program.mentorsPerMentee}'),
            Text(
              program.allowOtherCourses
                  ? 'Veteranos de outros cursos são aceitos.'
                  : 'Veteranos apenas de cursos representados pelo CA.',
            ),
            const SizedBox(height: 12),
            if (current == null)
              ..._enrollment(context)
            else
              ..._situation(context, current),
            if (busy)
              const Padding(
                padding: EdgeInsets.only(top: 12),
                child: LinearProgressIndicator(),
              ),
          ],
        ),
      ),
    );
  }

  List<Widget> _enrollment(BuildContext context) => [
    Text('Seu papel', style: Theme.of(context).textTheme.titleSmall),
    const SizedBox(height: 8),
    SegmentedButton<ParticipantRole>(
      key: Key('role-${program.id}'),
      emptySelectionAllowed: true,
      showSelectedIcon: false,
      segments: [
        for (final role in ParticipantRole.values)
          ButtonSegment(
            value: role,
            label: Text(participantRoleLabel(role)),
            tooltip: participantRoleHint(role),
          ),
      ],
      selected: {?selected},
      onSelectionChanged: locked
          ? null
          : (roles) {
              if (roles.isNotEmpty) onSelect(roles.first);
            },
    ),
    const SizedBox(height: 4),
    Text(
      'O papel não pode ser alterado depois da inscrição.',
      style: Theme.of(context).textTheme.bodySmall,
    ),
    const SizedBox(height: 12),
    FilledButton(
      key: Key('enroll-${program.id}'),
      onPressed: locked || selected == null ? null : onEnroll,
      child: const Text('Inscrever-se'),
    ),
  ];

  List<Widget> _situation(
    BuildContext context,
    MentorshipParticipant current,
  ) => [
    Row(
      children: [
        Expanded(
          child: Text(
            'Sua inscrição',
            style: Theme.of(context).textTheme.titleSmall,
          ),
        ),
        Chip(label: Text(participantStatusLabel(current.status))),
      ],
    ),
    Text('Papel: ${participantRoleLabel(current.role)}'),
    Text('Entrada: ${participationDate(current.joinedAt)}'),
    if (current.leftAt case final leftAt?)
      Text('Saída: ${participationDate(leftAt)}'),
    const SizedBox(height: 12),
    if (current.isActive)
      OutlinedButton(
        key: Key('leave-${program.id}'),
        onPressed: locked ? null : onLeave,
        child: const Text('Sair do programa'),
      )
    else
      const Text(
        'Você não participa mais deste programa e não pode se inscrever '
        'de novo nele.',
      ),
  ];
}

/// Aviso em região viva para leitores de tela.
class _Notice extends StatelessWidget {
  const _Notice({super.key, required this.message, required this.color});

  final String message;
  final Color color;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: 8),
    child: Semantics(
      liveRegion: true,
      child: Text(message, style: TextStyle(color: color)),
    ),
  );
}
