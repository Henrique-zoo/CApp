/// Formulário pelo qual a comissão cria a eleição e define seu calendário.
library;

import 'package:flutter/material.dart';

import '../modules/elections/elections.dart';

class ElectionSetupPage extends StatefulWidget {
  const ElectionSetupPage({super.key, required this.save});

  final Future<void> Function(ElectionSetupDraft) save;

  @override
  State<ElectionSetupPage> createState() => _ElectionSetupPageState();
}

class _ElectionSetupPageState extends State<ElectionSetupPage> {
  DateTime? _takeover;
  bool _confidential = true;
  DateTime? _startsAt;
  DateTime? _endsAt;
  String? _error;
  bool _saving = false;

  Future<void> _pickTime(DateTime? value, ValueChanged<DateTime> update) async {
    final now = DateTime.now();
    final current = value ?? now;
    final today = DateUtils.dateOnly(now);
    final day = await showDatePicker(
      context: context,
      initialDate: current.isBefore(today) ? today : current,
      firstDate: today,
      lastDate: DateTime(now.year + 5, 12, 31),
    );
    if (!mounted || day == null) return;
    final time = await showTimePicker(
      context: context,
      initialTime: TimeOfDay.fromDateTime(current),
    );
    if (!mounted || time == null) return;
    final date = DateTime(day.year, day.month, day.day, time.hour, time.minute);
    setState(() => update(date));
  }

  Future<void> _submit() async {
    final startsAt = _startsAt;
    final endsAt = _endsAt;
    final takeover = _takeover;
    if (takeover == null ||
        startsAt == null ||
        endsAt == null ||
        !startsAt.isAfter(DateTime.now()) ||
        takeover.isBefore(DateUtils.dateOnly(endsAt)) ||
        !endsAt.isAfter(startsAt)) {
      setState(
        () => _error = 'Escolha um período futuro de votação e uma data de posse posterior.',
      );
      return;
    }
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await widget.save((
        startsAt: startsAt,
        endsAt: endsAt,
        takeoverDate: takeover,
        confidential: _confidential,
      ));
      if (mounted) Navigator.pop(context, true);
    } on Exception {
      if (mounted) {
        setState(
          () => _error = 'Não foi possível cadastrar a eleição. Confira os dados ou atualize o catálogo.',
        );
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final dates = MaterialLocalizations.of(context);
    String dateLabel(DateTime? value) => value == null
        ? 'Selecionar data e horário'
        : '${dates.formatCompactDate(value)} às ${dates.formatTimeOfDay(TimeOfDay.fromDateTime(value))}';

    return PopScope(
      canPop: !_saving,
      child: Scaffold(
        appBar: AppBar(title: const Text('Configurar eleição')),
        body: SafeArea(
          child: ListView(
            padding: const EdgeInsets.all(16),
            children: [
              SwitchListTile(
                title: const Text('Votação confidencial'),
                subtitle: Text(
                  _confidential
                      ? 'O voto é cifrado no aparelho.'
                      : 'Os votos serão identificados no quadro.',
                ),
                value: _confidential,
                onChanged: _saving
                    ? null
                    : (value) => setState(() => _confidential = value),
              ),
              const Text(
                'As chapas podem se inscrever até o início da votação.',
              ),
              ListTile(
                title: const Text('Início da votação'),
                subtitle: Text(dateLabel(_startsAt)),
                onTap: _saving
                    ? null
                    : () => _pickTime(_startsAt, (value) => _startsAt = value),
              ),
              ListTile(
                title: const Text('Encerramento'),
                subtitle: Text(dateLabel(_endsAt)),
                onTap: _saving
                    ? null
                    : () => _pickTime(_endsAt, (value) => _endsAt = value),
              ),
              ListTile(
                title: const Text('Data da posse'),
                subtitle: Text(
                  _takeover == null
                      ? 'Selecionar data'
                      : dates.formatCompactDate(_takeover!),
                ),
                onTap: _saving
                    ? null
                    : () async {
                        final first = DateUtils.dateOnly(
                          _endsAt ?? DateTime.now(),
                        );
                        final picked = await showDatePicker(
                          context: context,
                          initialDate: first,
                          firstDate: first,
                          lastDate: DateTime(first.year + 5, 12, 31),
                        );
                        if (mounted && picked != null) {
                          setState(() => _takeover = picked);
                        }
                      },
              ),
              if (_error case final message?) Text(message),
              FilledButton(
                onPressed: _saving ? null : _submit,
                child: Text(_saving ? 'Cadastrando…' : 'Criar eleição'),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
