/// Tela de configuração do programa de apadrinhamento para o gestor (§ 9.4).
library;

import 'dart:async';

import 'package:flutter/material.dart';

import '../application/models/matching_strategy.dart';
import '../application/models/mentorship_program.dart';
import '../application/models/program_configuration.dart';
import '../application/models/reconfiguration_effect.dart';
import '../application/program_configuration_failure.dart';
import '../application/program_configuration_service.dart';
import 'program_configuration_message.dart';

/// Formulário de configuração e ações de ciclo de vida de um programa.
///
/// Com [programId], carrega o programa e permite reconfigurá-lo, abri-lo e
/// encerrá-lo. Sem [programId] e com [caId], apresenta o formulário de criação
/// de um rascunho. Sem nenhum dos dois, informa que não há programa.
///
/// A permissão "Gerenciar o apadrinhamento" e as estratégias habilitadas são
/// decididas pelo servidor; a tela só desativa as estratégias que
/// `MentorshipProgram.enabledStrategies` não lista e apresenta as recusas.
/// Mudanças não retroagem sobre participantes e vínculos existentes (§ 9.6).
///
/// O widget é um corpo de página, sem `Scaffold`, para poder ocupar uma aba ou
/// uma rota. A sessão e a navegação pertencem à composição.
class ProgramConfigurationPage extends StatefulWidget {
  /// Cria a tela sobre [service].
  const ProgramConfigurationPage({
    super.key,
    required this.service,
    this.programId,
    this.caId,
    this.now = DateTime.now,
  });

  /// Casos de uso da configuração.
  final ProgramConfigurationService service;

  /// Programa a configurar; `null` quando ainda não existe.
  final String? programId;

  /// Centro acadêmico ativo. Também delimita a leitura de [programId] quando
  /// ambos são fornecidos.
  final String? caId;

  /// Relógio usado para a vigência inicial sugerida.
  final DateTime Function() now;

  @override
  State<ProgramConfigurationPage> createState() =>
      _ProgramConfigurationPageState();
}

class _ProgramConfigurationPageState extends State<ProgramConfigurationPage> {
  final _formKey = GlobalKey<FormState>();
  final _name = TextEditingController();
  final _mentors = TextEditingController(text: '1');

  MentorshipProgram? _program;
  MatchingStrategy _strategy = MatchingStrategy.manual;
  bool _allowOtherCourses = false;
  late DateTime _startsAt;
  DateTime? _endsAt;

  bool _loading = false;
  bool _busy = false;
  String? _loadError;
  String? _error;
  List<String> _notes = const [];
  String? _success;
  bool _datesInvalid = false;

  bool get _creating => widget.programId == null && _program == null;

  bool get _editable => _program?.canReconfigure ?? true;

  /// Estratégias selecionáveis: só `manual` até o servidor informar outras.
  bool _strategyEnabled(MatchingStrategy strategy) =>
      _program?.isStrategyEnabled(strategy) ??
      strategy == MatchingStrategy.manual;

  @override
  void initState() {
    super.initState();
    final now = widget.now();
    _startsAt = DateTime(now.year, now.month, now.day);
    if (widget.programId != null) unawaited(_load());
  }

  @override
  void dispose() {
    _name.dispose();
    _mentors.dispose();
    super.dispose();
  }

  void _adopt(MentorshipProgram program) {
    final config = program.configuration;
    _program = program;
    _name.text = config.name;
    _mentors.text = '${config.mentorsPerMentee}';
    _strategy = config.matchingStrategy;
    _allowOtherCourses = config.allowOtherCourses;
    _startsAt = config.startsAt.toLocal();
    _endsAt = config.endsAt?.toLocal();
    _datesInvalid = false;
  }

  Future<void> _load() async {
    final id = widget.programId;
    if (id == null) return;
    setState(() {
      _loading = true;
      _loadError = null;
    });
    try {
      final program = await widget.service.read(id);
      if (!mounted) return;

      final center = widget.caId;
      if (center != null &&
          center.toLowerCase() != program.caId.toLowerCase()) {
        setState(() {
          _loading = false;
          _loadError = 'Este programa pertence a outro Centro Acadêmico.';
        });
        return;
      }

      setState(() {
        _adopt(program);
        _loading = false;
      });
    } on ProgramConfigurationFailure catch (failure) {
      if (!mounted) return;
      setState(() {
        _loading = false;
        _loadError = programConfigurationFailureMessage(failure);
      });
    }
  }

  ProgramConfiguration? _readForm() {
    final mentors = int.tryParse(_mentors.text.trim());
    if (mentors == null) return null;
    return ProgramConfiguration(
      name: _name.text,
      matchingStrategy: _strategy,
      mentorsPerMentee: mentors,
      allowOtherCourses: _allowOtherCourses,
      startsAt: _startsAt,
      endsAt: _endsAt,
    );
  }

  Future<void> _run(Future<void> Function() action) async {
    if (_busy) return;
    setState(() {
      _busy = true;
      _error = null;
      _success = null;
    });
    try {
      await action();
    } on ProgramConfigurationFailure catch (failure) {
      if (!mounted) return;
      setState(() => _error = programConfigurationFailureMessage(failure));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _save() async {
    final datesInvalid = _endsAt != null && !_endsAt!.isAfter(_startsAt);
    final fieldsValid = _formKey.currentState?.validate() ?? false;
    setState(() => _datesInvalid = datesInvalid);
    final config = _readForm();
    if (!fieldsValid || datesInvalid || config == null || !config.isValid) {
      return;
    }
    await _run(() async {
      final MentorshipProgram program;
      var notes = <String>[];
      final current = _program;
      if (current == null) {
        final caId = widget.caId;
        if (caId == null) return;
        program = await widget.service.create(caId, config);
      } else {
        final ConfiguredProgram result = await widget.service.configure(
          current.id,
          config,
        );
        program = result.program;
        notes = reconfigurationNotes(result.effect);
      }
      if (!mounted) return;
      setState(() {
        final created = current == null;
        _adopt(program);
        _notes = notes;
        _success = created
            ? 'Programa criado em rascunho.'
            : 'Configuração salva.';
      });
    });
  }

  Future<void> _open() => _run(() async {
    final program = await widget.service.open(_program!.id);
    if (!mounted) return;
    setState(() {
      _adopt(program);
      _notes = const [];
      _success = 'Programa aberto.';
    });
  });

  Future<void> _close() async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Encerrar programa?'),
        content: const Text(
          'O programa deixa de aceitar inscrições e pareamentos. '
          'Vínculos vigentes não são encerrados.',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: const Text('Cancelar'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, true),
            child: const Text('Encerrar'),
          ),
        ],
      ),
    );
    if (confirmed != true || !mounted) return;
    await _run(() async {
      final program = await widget.service.close(_program!.id);
      if (!mounted) return;
      setState(() {
        _adopt(program);
        _notes = const [];
        _success = 'Programa encerrado.';
      });
    });
  }

  Future<void> _pickDate({required bool start}) async {
    final initial = (start ? _startsAt : _endsAt) ?? _startsAt;
    final picked = await showDatePicker(
      context: context,
      initialDate: initial,
      firstDate: DateTime(2000),
      lastDate: DateTime(2100),
    );
    if (picked == null || !mounted) return;
    setState(() {
      if (start) {
        _startsAt = picked;
      } else {
        _endsAt = picked;
      }
      _datesInvalid = false;
    });
  }

  static String _date(DateTime date) {
    final day = date.day.toString().padLeft(2, '0');
    final month = date.month.toString().padLeft(2, '0');
    return '$day/$month/${date.year}';
  }

  @override
  Widget build(BuildContext context) {
    if (_loading) {
      return const Center(
        child: CircularProgressIndicator(
          semanticsLabel: 'Carregando programa de apadrinhamento',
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
    if (widget.programId == null && widget.caId == null && _program == null) {
      return const Center(child: Text('Nenhum programa de apadrinhamento.'));
    }

    final theme = Theme.of(context);
    final program = _program;
    final locked = _busy || !_editable;
    return ListView(
      padding: const EdgeInsets.all(20),
      children: [
        Row(
          children: [
            Expanded(
              child: Text(
                'Apadrinhamento',
                style: theme.textTheme.headlineSmall,
              ),
            ),
            if (program != null)
              Chip(label: Text(programStatusLabel(program.status))),
          ],
        ),
        const SizedBox(height: 12),
        if (_error case final message?)
          _Notice(message: message, color: theme.colorScheme.error),
        if (_success case final message?)
          _Notice(message: message, color: theme.colorScheme.primary),
        for (final note in _notes)
          _Notice(message: note, color: theme.colorScheme.tertiary),
        if (!_editable)
          const Padding(
            padding: EdgeInsets.only(bottom: 12),
            child: Text('Programa encerrado: a configuração não pode mudar.'),
          ),
        Form(
          key: _formKey,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              TextFormField(
                controller: _name,
                enabled: !locked,
                decoration: const InputDecoration(
                  labelText: 'Nome do programa',
                ),
                validator: (value) => (value ?? '').trim().isEmpty
                    ? 'Informe o nome do programa.'
                    : null,
              ),
              const SizedBox(height: 20),
              Text(
                'Estratégia de pareamento',
                style: theme.textTheme.titleSmall,
              ),
              RadioGroup<MatchingStrategy>(
                groupValue: _strategy,
                onChanged: (value) {
                  if (value != null && !locked) {
                    setState(() => _strategy = value);
                  }
                },
                child: Column(
                  children: [
                    for (final strategy in MatchingStrategy.values)
                      RadioListTile<MatchingStrategy>(
                        value: strategy,
                        enabled: !locked && _strategyEnabled(strategy),
                        title: Text(matchingStrategyLabel(strategy)),
                        subtitle: _strategyEnabled(strategy)
                            ? null
                            : const Text('Indisponível no momento'),
                      ),
                  ],
                ),
              ),
              const SizedBox(height: 12),
              TextFormField(
                controller: _mentors,
                enabled: !locked,
                keyboardType: TextInputType.number,
                decoration: const InputDecoration(
                  labelText: 'Padrinhos por calouro',
                ),
                validator: (value) {
                  final parsed = int.tryParse((value ?? '').trim());
                  if (parsed == null ||
                      parsed < 1 ||
                      parsed > ProgramConfiguration.maxMentorsPerMentee) {
                    return 'Informe um número inteiro maior ou igual a 1.';
                  }
                  return null;
                },
              ),
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: const Text('Aceitar veteranos de outros cursos'),
                value: _allowOtherCourses,
                onChanged: locked
                    ? null
                    : (value) => setState(() => _allowOtherCourses = value),
              ),
              const SizedBox(height: 8),
              Text('Vigência', style: theme.textTheme.titleSmall),
              ListTile(
                contentPadding: EdgeInsets.zero,
                title: const Text('Início'),
                subtitle: Text(_date(_startsAt)),
                trailing: const Icon(Icons.calendar_today_outlined),
                enabled: !locked,
                onTap: () => _pickDate(start: true),
              ),
              ListTile(
                contentPadding: EdgeInsets.zero,
                title: const Text('Término'),
                subtitle: Text(
                  _endsAt == null ? 'Sem término' : _date(_endsAt!),
                ),
                trailing: _endsAt == null
                    ? const Icon(Icons.calendar_today_outlined)
                    : IconButton(
                        tooltip: 'Remover término',
                        icon: const Icon(Icons.clear),
                        onPressed: locked
                            ? null
                            : () => setState(() {
                                _endsAt = null;
                                _datesInvalid = false;
                              }),
                      ),
                enabled: !locked,
                onTap: () => _pickDate(start: false),
              ),
              if (_datesInvalid)
                Padding(
                  padding: const EdgeInsets.only(bottom: 8),
                  child: Text(
                    'O término deve ser posterior ao início.',
                    style: TextStyle(color: theme.colorScheme.error),
                  ),
                ),
            ],
          ),
        ),
        const SizedBox(height: 12),
        FilledButton(
          onPressed: locked ? null : _save,
          child: Text(_creating ? 'Criar programa' : 'Salvar configuração'),
        ),
        if (program != null && program.canOpen)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: OutlinedButton(
              onPressed: _busy ? null : _open,
              child: const Text('Abrir programa'),
            ),
          ),
        if (program != null && program.canClose)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: OutlinedButton(
              onPressed: _busy ? null : _close,
              child: const Text('Encerrar programa'),
            ),
          ),
        if (_busy)
          const Padding(
            padding: EdgeInsets.only(top: 16),
            child: LinearProgressIndicator(),
          ),
      ],
    );
  }
}

/// Aviso em região viva para leitores de tela.
class _Notice extends StatelessWidget {
  const _Notice({required this.message, required this.color});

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
