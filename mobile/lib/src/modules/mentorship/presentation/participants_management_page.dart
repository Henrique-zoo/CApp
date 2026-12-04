/// Tela do gestor para listar e remover participantes do apadrinhamento (§ 9.1).
library;

import 'dart:async';

import 'package:flutter/material.dart';

import '../application/models/mentorship_participant.dart';
import '../application/models/participant_role.dart';
import '../application/models/participant_status.dart';
import '../application/participation_failure.dart';
import '../application/participation_service.dart';
import 'participation_message.dart';

/// Participantes de um programa, com filtro por papel e situação.
///
/// A permissão "Gerenciar o apadrinhamento" é decidida pelo servidor: sem ela,
/// a listagem e a remoção são recusadas e a tela apresenta o motivo. Remover
/// apenas desativa a inscrição, com confirmação; vínculos vigentes do
/// participante não são encerrados aqui e pertencem ao pareamento (§ 9.2).
///
/// O widget é um corpo de página, sem `Scaffold`, para poder ocupar uma aba ou
/// uma rota. A sessão e a navegação pertencem à composição.
class ParticipantsManagementPage extends StatefulWidget {
  /// Cria a tela sobre [service] para os participantes de [programId].
  const ParticipantsManagementPage({
    super.key,
    required this.service,
    required this.programId,
  });

  /// Casos de uso do gerenciamento de participantes.
  final ParticipationService service;

  /// Programa cujos participantes são gerenciados.
  final String programId;

  @override
  State<ParticipantsManagementPage> createState() =>
      _ParticipantsManagementPageState();
}

class _ParticipantsManagementPageState
    extends State<ParticipantsManagementPage> {
  List<ParticipantSummary> _participants = const [];
  ParticipantRole? _role;
  ParticipantStatus? _status;

  bool _loading = true;
  String? _loadError;
  bool _busy = false;
  String? _error;
  String? _success;

  @override
  void initState() {
    super.initState();
    unawaited(_load());
  }

  @override
  void didUpdateWidget(ParticipantsManagementPage oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.programId != widget.programId) unawaited(_load());
  }

  Future<void> _load({bool keepMessages = false}) async {
    setState(() {
      _loading = true;
      _loadError = null;
      if (!keepMessages) {
        _error = null;
        _success = null;
      }
    });
    try {
      final participants = await widget.service.listParticipants(
        widget.programId,
        role: _role,
        status: _status,
      );
      if (!mounted) return;
      setState(() {
        _participants = participants;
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

  void _filter({ParticipantRole? role, ParticipantStatus? status}) {
    _role = role;
    _status = status;
    unawaited(_load());
  }

  Future<void> _remove(ParticipantSummary summary) async {
    if (_busy) return;
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Remover participante?'),
        content: Text(
          '${summary.displayName} deixa de participar do programa e não '
          'poderá se inscrever de novo nele. Vínculos vigentes não são '
          'encerrados por esta ação.',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: const Text('Cancelar'),
          ),
          FilledButton(
            key: const Key('confirm-remove'),
            onPressed: () => Navigator.pop(context, true),
            child: const Text('Remover'),
          ),
        ],
      ),
    );
    if (confirmed != true || !mounted) return;

    setState(() {
      _busy = true;
      _error = null;
      _success = null;
    });
    try {
      await widget.service.removeParticipant(
        widget.programId,
        summary.participant.id,
      );
      if (!mounted) return;
      _success = '${summary.displayName} foi removido do programa.';
      await _load(keepMessages: true);
    } on ParticipationFailure catch (failure) {
      if (!mounted) return;
      setState(() => _error = participationFailureMessage(failure));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return ListView(
      padding: const EdgeInsets.all(20),
      children: [
        Text('Participantes', style: theme.textTheme.headlineSmall),
        const SizedBox(height: 12),
        _filters(theme),
        const SizedBox(height: 12),
        if (_error case final message?)
          _Notice(
            key: const Key('participants-error'),
            message: message,
            color: theme.colorScheme.error,
          ),
        if (_success case final message?)
          _Notice(
            key: const Key('participants-success'),
            message: message,
            color: theme.colorScheme.primary,
          ),
        if (_loading)
          const Padding(
            padding: EdgeInsets.all(24),
            child: Center(
              child: CircularProgressIndicator(
                semanticsLabel: 'Carregando participantes',
              ),
            ),
          )
        else if (_loadError case final message?)
          Column(
            children: [
              Text(message, textAlign: TextAlign.center),
              const SizedBox(height: 12),
              FilledButton(
                onPressed: _load,
                child: const Text('Tentar novamente'),
              ),
            ],
          )
        else if (_participants.isEmpty)
          const Text('Nenhum participante encontrado.')
        else
          for (final summary in _participants) _row(summary),
      ],
    );
  }

  Widget _filters(ThemeData theme) => Column(
    crossAxisAlignment: CrossAxisAlignment.start,
    children: [
      Text('Papel', style: theme.textTheme.titleSmall),
      Wrap(
        spacing: 8,
        children: [
          ChoiceChip(
            key: const Key('filter-role-all'),
            label: const Text('Todos'),
            selected: _role == null,
            onSelected: (_) => _filter(role: null, status: _status),
          ),
          for (final role in ParticipantRole.values)
            ChoiceChip(
              key: Key('filter-role-${role.wireName}'),
              label: Text(participantRoleLabel(role)),
              selected: _role == role,
              onSelected: (_) => _filter(role: role, status: _status),
            ),
        ],
      ),
      const SizedBox(height: 8),
      Text('Situação', style: theme.textTheme.titleSmall),
      Wrap(
        spacing: 8,
        children: [
          ChoiceChip(
            key: const Key('filter-status-all'),
            label: const Text('Todas'),
            selected: _status == null,
            onSelected: (_) => _filter(role: _role, status: null),
          ),
          for (final status in ParticipantStatus.values)
            ChoiceChip(
              key: Key('filter-status-${status.wireName}'),
              label: Text(participantStatusLabel(status)),
              selected: _status == status,
              onSelected: (_) => _filter(role: _role, status: status),
            ),
        ],
      ),
    ],
  );

  Widget _row(ParticipantSummary summary) {
    final participant = summary.participant;
    final details = [
      participantRoleLabel(participant.role),
      participantStatusLabel(participant.status),
      summary.courseName,
      'Entrada em ${participationDate(participant.joinedAt)}',
      if (participant.leftAt case final leftAt?)
        'Saída em ${participationDate(leftAt)}',
    ].join(' · ');
    return Card(
      key: ValueKey(participant.id),
      child: ListTile(
        title: Text(summary.displayName),
        subtitle: Text(details),
        trailing: participant.isActive
            ? IconButton(
                key: Key('remove-${participant.id}'),
                tooltip: 'Remover ${summary.displayName}',
                icon: const Icon(Icons.person_remove_outlined),
                onPressed: _busy ? null : () => _remove(summary),
              )
            : null,
      ),
    );
  }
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
