/// Tela do gestor para formar pares de padrinho e afilhado (§ 9.2).
library;

import 'dart:async';

import 'package:flutter/material.dart';

import '../application/models/mentorship_participant.dart';
import '../application/models/pairing_status.dart';
import '../application/models/participant_role.dart';
import '../application/models/participant_status.dart';
import '../application/models/mentorship_pairing.dart';
import '../application/pairing_failure.dart';
import '../application/pairing_service.dart';
import '../application/participation_failure.dart';
import '../application/participation_service.dart';
import 'pairing_message.dart';
import 'participation_message.dart';

/// Pareamento manual: a gestão escolhe um veterano e um calouro ativos,
/// confirma o par e vê os vínculos vigentes do programa.
///
/// A permissão "Gerenciar o apadrinhamento", os papéis, a situação dos
/// participantes, a janela do programa e o limite de padrinhos por calouro são
/// decididos pelo servidor; a tela apresenta o motivo da recusa. Confirmar
/// sem escolher os dois lados é recusado antes de chamar o servidor. Encerrar
/// vínculos e o pareamento automático ficam fora desta tela.
///
/// O widget é um corpo de página, sem `Scaffold`, para poder ocupar uma aba ou
/// uma rota. A sessão e a navegação pertencem à composição.
class ManualPairingPage extends StatefulWidget {
  /// Cria a tela para formar pares em [programId].
  ///
  /// [participation] fornece os participantes que podem ser escolhidos e
  /// [pairing] confirma e lista os vínculos.
  const ManualPairingPage({
    super.key,
    required this.pairing,
    required this.participation,
    required this.programId,
    this.mentorsPerMentee,
  });

  /// Casos de uso do pareamento manual.
  final PairingService pairing;

  /// Casos de uso da listagem de participantes.
  final ParticipationService participation;

  /// Programa cujos pares são formados.
  final String programId;
  final int? mentorsPerMentee;

  @override
  State<ManualPairingPage> createState() => _ManualPairingPageState();
}

class _ManualPairingPageState extends State<ManualPairingPage> {
  List<ParticipantSummary> _mentors = const [];
  List<ParticipantSummary> _mentees = const [];
  List<PairingSummary> _pairings = const [];
  String? _mentorId;
  String? _menteeId;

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
  void didUpdateWidget(ManualPairingPage oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.programId != widget.programId) {
      _mentorId = null;
      _menteeId = null;
      unawaited(_load());
    }
  }

  Future<List<ParticipantSummary>> _activeOf(ParticipantRole role) =>
      widget.participation.listParticipants(
        widget.programId,
        role: role,
        status: ParticipantStatus.active,
      );

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _loadError = null;
      _error = null;
      _success = null;
    });
    try {
      final mentors = await _activeOf(ParticipantRole.veterano);
      final mentees = await _activeOf(ParticipantRole.calouro);
      final pairings = await widget.pairing.listPairings(
        widget.programId,
        status: PairingStatus.active,
      );
      if (!mounted) return;
      setState(() {
        _mentors = mentors;
        _mentees = mentees;
        _pairings = pairings;
        _loading = false;
      });
    } on ParticipationFailure catch (failure) {
      _failLoading(participationFailureMessage(failure));
    } on PairingFailure catch (failure) {
      _failLoading(pairingFailureMessage(failure));
    }
  }

  void _failLoading(String message) {
    if (!mounted) return;
    setState(() {
      _loading = false;
      _loadError = message;
    });
  }

  /// Recarrega só os vínculos vigentes, depois de confirmar um par.
  Future<void> _reloadPairings() async {
    try {
      final pairings = await widget.pairing.listPairings(
        widget.programId,
        status: PairingStatus.active,
      );
      if (!mounted) return;
      setState(() => _pairings = pairings);
    } on PairingFailure catch (failure) {
      if (!mounted) return;
      setState(() => _error = pairingFailureMessage(failure));
    }
  }

  ParticipantSummary? _find(List<ParticipantSummary> list, String? id) {
    for (final summary in list) {
      if (summary.participant.id == id) return summary;
    }
    return null;
  }

  void _suggestMentor() {
    final mentee = _find(_mentees, _menteeId);
    if (mentee == null) return;
    final existing = <String>{};
    final load = <String, int>{};
    for (final row in _pairings) {
      final pair = row.pairing;
      if (pair.menteeId == _menteeId) existing.add(pair.mentorId);
      load.update(pair.mentorId, (count) => count + 1, ifAbsent: () => 1);
    }
    final limit = widget.mentorsPerMentee;
    if (limit != null && existing.length >= limit) {
      setState(() => _error = 'O afilhado já atingiu o limite de padrinhos.');
      return;
    }
    final course = mentee.courseName.trim().toLowerCase();
    final candidates = _mentors
        .where(
          (mentor) =>
              mentor.participant.userId != mentee.participant.userId &&
              !existing.contains(mentor.participant.id) &&
              course.isNotEmpty &&
              mentor.courseName.trim().toLowerCase() == course,
        )
        .toList();
    candidates.sort((a, b) {
      final byLoad = (load[a.participant.id] ?? 0).compareTo(
        load[b.participant.id] ?? 0,
      );
      return byLoad != 0
          ? byLoad
          : a.participant.id.compareTo(b.participant.id);
    });
    setState(() {
      _mentorId = candidates.firstOrNull?.participant.id;
      _error = candidates.isEmpty
          ? 'Nenhum padrinho disponível do mesmo curso.'
          : null;
      _success = candidates.isEmpty
          ? null
          : 'Sugestão: ${candidates.first.displayName}. Confira e confirme o par.';
    });
  }

  Future<void> _confirm() async {
    if (_busy) return;
    final mentor = _find(_mentors, _mentorId);
    final mentee = _find(_mentees, _menteeId);
    setState(() {
      _busy = true;
      _error = null;
      _success = null;
    });
    try {
      await widget.pairing.assign(
        widget.programId,
        mentorId: _mentorId,
        menteeId: _menteeId,
      );
      if (!mounted) return;
      setState(() {
        _success =
            'Par confirmado: ${mentor?.displayName ?? 'padrinho'} apadrinha '
            '${mentee?.displayName ?? 'afilhado'}.';
        _mentorId = null;
        _menteeId = null;
      });
      await _reloadPairings();
    } on PairingFailure catch (failure) {
      if (!mounted) return;
      setState(() => _error = pairingFailureMessage(failure));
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
        Text('Pareamento manual', style: theme.textTheme.headlineSmall),
        const SizedBox(height: 12),
        if (_loading)
          const Padding(
            padding: EdgeInsets.all(24),
            child: Center(
              child: CircularProgressIndicator(
                semanticsLabel: 'Carregando pareamentos',
              ),
            ),
          )
        else if (_loadError case final message?)
          Column(
            children: [
              Text(message, key: const Key('pairing-load-error')),
              const SizedBox(height: 12),
              FilledButton(
                onPressed: _load,
                child: const Text('Tentar novamente'),
              ),
            ],
          )
        else ...[
          _picker(
            theme,
            title: 'Padrinho (veterano)',
            keyPrefix: 'mentor',
            empty: 'Nenhum veterano ativo no programa.',
            participants: _mentors,
            selectedId: _mentorId,
            onSelected: (id) => setState(() => _mentorId = id),
          ),
          const SizedBox(height: 16),
          _picker(
            theme,
            title: 'Afilhado (calouro)',
            keyPrefix: 'mentee',
            empty: 'Nenhum calouro ativo no programa.',
            participants: _mentees,
            selectedId: _menteeId,
            onSelected: (id) => setState(() => _menteeId = id),
          ),
          const SizedBox(height: 16),
          if (_menteeId != null)
            OutlinedButton(
              onPressed: _busy ? null : _suggestMentor,
              child: const Text('Sugerir padrinho do mesmo curso'),
            ),
          if (_error case final message?)
            _Notice(
              key: const Key('pairing-error'),
              message: message,
              color: theme.colorScheme.error,
            ),
          if (_success case final message?)
            _Notice(
              key: const Key('pairing-success'),
              message: message,
              color: theme.colorScheme.primary,
            ),
          FilledButton(
            key: const Key('confirm-pairing'),
            onPressed: _busy ? null : _confirm,
            child: _busy
                ? const SizedBox(
                    height: 18,
                    width: 18,
                    child: CircularProgressIndicator(strokeWidth: 2),
                  )
                : const Text('Confirmar par'),
          ),
          const SizedBox(height: 24),
          Text('Pares vigentes', style: theme.textTheme.titleMedium),
          const SizedBox(height: 8),
          if (_pairings.isEmpty)
            const Text('Nenhum par vigente.', key: Key('pairings-empty'))
          else
            for (final summary in _pairings) _pairingRow(summary),
        ],
      ],
    );
  }

  Widget _picker(
    ThemeData theme, {
    required String title,
    required String keyPrefix,
    required String empty,
    required List<ParticipantSummary> participants,
    required String? selectedId,
    required ValueChanged<String> onSelected,
  }) => Column(
    crossAxisAlignment: CrossAxisAlignment.start,
    children: [
      Text(title, style: theme.textTheme.titleSmall),
      if (participants.isEmpty)
        Padding(
          padding: const EdgeInsets.symmetric(vertical: 8),
          child: Text(empty),
        )
      else
        for (final summary in participants)
          _option(
            summary,
            keyPrefix: keyPrefix,
            selected: summary.participant.id == selectedId,
            onSelected: onSelected,
          ),
    ],
  );

  Widget _option(
    ParticipantSummary summary, {
    required String keyPrefix,
    required bool selected,
    required ValueChanged<String> onSelected,
  }) {
    final id = summary.participant.id;
    return Card(
      key: ValueKey('$keyPrefix-card-$id'),
      child: Semantics(
        selected: selected,
        inMutuallyExclusiveGroup: true,
        child: ListTile(
          key: Key('$keyPrefix-option-$id'),
          selected: selected,
          leading: Icon(
            selected ? Icons.radio_button_checked : Icons.radio_button_off,
          ),
          title: Text(summary.displayName),
          subtitle: Text(summary.courseName),
          onTap: _busy ? null : () => onSelected(id),
        ),
      ),
    );
  }

  Widget _pairingRow(PairingSummary summary) {
    final pairing = summary.pairing;
    return Card(
      key: ValueKey(pairing.id),
      child: ListTile(
        title: Text(
          '${summary.mentorDisplayName} → ${summary.menteeDisplayName}',
        ),
        subtitle: Text(
          'Padrinho: ${summary.mentorCourseName} · '
          'Afilhado: ${summary.menteeCourseName} · '
          'Desde ${participationDate(pairing.startsAt)}',
        ),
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
