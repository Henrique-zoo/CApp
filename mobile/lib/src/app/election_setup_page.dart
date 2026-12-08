/// Cadastro do período eleitoral e das contas participantes da cerimônia.
library;

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../modules/ca/application/academic_center_creation.dart';
import '../modules/ca/presentation/create_academic_center_page.dart'
    show MemberSearchPage;
import '../modules/elections/elections.dart';

class ElectionSetupPage extends StatefulWidget {
  const ElectionSetupPage({
    super.key,
    required this.findMembers,
    required this.save,
  });

  final Future<List<InitialMember>> Function(String) findMembers;
  final Future<void> Function(ElectionSetupDraft) save;

  @override
  State<ElectionSetupPage> createState() => _ElectionSetupPageState();
}

class _ElectionSetupPageState extends State<ElectionSetupPage> {
  final _id = const Uuid().v4obj();
  final _slates = <({String name, InitialMember member})>[];
  InitialMember? _commission;
  DateTime? _startsAt;
  DateTime? _endsAt;
  String? _error;
  bool _saving = false;

  Future<void> _pickTime({required bool start}) async {
    final now = DateTime.now();
    final current = (start ? _startsAt : _endsAt) ?? _startsAt ?? now;
    final day = await showDatePicker(
      context: context,
      initialDate: current,
      firstDate: DateUtils.dateOnly(now),
      lastDate: DateTime(now.year + 5, 12, 31),
    );
    if (!mounted || day == null) return;
    final time = await showTimePicker(
      context: context,
      initialTime: TimeOfDay.fromDateTime(current),
    );
    if (!mounted || time == null) return;
    final date = DateTime(day.year, day.month, day.day, time.hour, time.minute);
    setState(() {
      if (start) {
        _startsAt = date;
      } else {
        _endsAt = date;
      }
    });
  }

  Future<InitialMember?> _pickMember({required bool commission}) =>
      Navigator.of(context).push<InitialMember>(
        MaterialPageRoute(
          builder: (_) => MemberSearchPage(
            findMembers: widget.findMembers,
            excluded: {
              for (final slate in _slates) slate.member.id,
              if (!commission && _commission != null) _commission!.id,
            },
          ),
        ),
      );

  Future<void> _pickCommission() async {
    final member = await _pickMember(commission: true);
    if (mounted && member != null) setState(() => _commission = member);
  }

  Future<void> _addSlate() async {
    final member = await _pickMember(commission: false);
    if (!mounted || member == null) return;
    final name = await showDialog<String>(
      context: context,
      builder: (dialog) {
        var draft = '';
        return AlertDialog(
          title: Text('Chapa de ${member.nickname}'),
          content: TextField(
            autofocus: true,
            maxLength: 200,
            decoration: const InputDecoration(labelText: 'Nome da chapa'),
            onChanged: (value) => draft = value.trim(),
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(dialog),
              child: const Text('Cancelar'),
            ),
            FilledButton(
              onPressed: () => Navigator.pop(dialog, draft),
              child: const Text('Adicionar'),
            ),
          ],
        );
      },
    );
    if (!mounted || name == null) return;
    if (name.isEmpty ||
        _slates.any(
          (slate) => slate.name.toLowerCase() == name.toLowerCase(),
        )) {
      setState(() => _error = 'Informe um nome diferente para cada chapa.');
      return;
    }
    setState(() {
      _error = null;
      _slates.add((name: name, member: member));
    });
  }

  Future<void> _submit() async {
    final startsAt = _startsAt;
    final endsAt = _endsAt;
    final commission = _commission;
    if (startsAt == null ||
        endsAt == null ||
        !startsAt.isAfter(DateTime.now()) ||
        !endsAt.isAfter(startsAt)) {
      setState(
        () => _error = 'Escolha um início futuro e um encerramento posterior.',
      );
      return;
    }
    if (commission == null || _slates.isEmpty) {
      setState(() => _error = 'Selecione a comissão e pelo menos uma chapa.');
      return;
    }
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await widget.save((
        id: _id,
        startsAt: startsAt,
        endsAt: endsAt,
        commission: commission.id,
        slates: [
          for (final slate in _slates)
            (name: slate.name, account: slate.member.id),
        ],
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
        : '${dates.formatShortDate(value)} às ${dates.formatTimeOfDay(TimeOfDay.fromDateTime(value))}';

    return PopScope(
      canPop: !_saving,
      child: Scaffold(
        appBar: AppBar(title: const Text('Preparar eleição')),
        body: SafeArea(
          child: ListView(
            padding: const EdgeInsets.all(16),
            children: [
              ListTile(
                title: const Text('Início da votação'),
                subtitle: Text(dateLabel(_startsAt)),
                onTap: _saving ? null : () => _pickTime(start: true),
              ),
              ListTile(
                title: const Text('Encerramento'),
                subtitle: Text(dateLabel(_endsAt)),
                onTap: _saving ? null : () => _pickTime(start: false),
              ),
              ListTile(
                title: const Text('Representante da comissão'),
                subtitle: Text(_commission?.nickname ?? 'Selecionar conta'),
                onTap: _saving ? null : _pickCommission,
              ),
              for (final slate in _slates)
                ListTile(
                  title: Text(slate.name),
                  subtitle: Text(slate.member.nickname),
                  trailing: IconButton(
                    tooltip: 'Remover chapa ${slate.name}',
                    icon: const Icon(Icons.remove_circle_outline),
                    onPressed: _saving
                        ? null
                        : () => setState(() => _slates.remove(slate)),
                  ),
                ),
              OutlinedButton(
                onPressed: _saving || _slates.length >= 50 ? null : _addSlate,
                child: const Text('Adicionar chapa'),
              ),
              if (_error case final message?) Text(message),
              FilledButton(
                onPressed: _saving ? null : _submit,
                child: Text(_saving ? 'Cadastrando…' : 'Cadastrar eleição'),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
