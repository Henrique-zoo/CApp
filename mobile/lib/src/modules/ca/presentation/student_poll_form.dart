/// Formulário para cadastrar uma enquete.
library;

import 'package:flutter/material.dart';

import '../application/student_polls.dart';

/// Valida os dados básicos antes de enviar a criação ao servidor.
class StudentPollForm extends StatefulWidget {
  const StudentPollForm({super.key, required this.save});

  final Future<void> Function(StudentPollDraft) save;

  @override
  State<StudentPollForm> createState() => _StudentPollFormState();
}

class _StudentPollFormState extends State<StudentPollForm> {
  final _form = GlobalKey<FormState>();
  final _title = TextEditingController();
  final _description = TextEditingController();
  final _choices = TextEditingController();
  DateTime? _start;
  DateTime? _end;
  bool _saving = false;
  bool _representedCoursesOnly = false;
  bool _secret = false;
  bool _voting = true;
  bool _restrictedAccess = false;
  bool _restrictedResults = false;
  String _discussion = 'disabled';
  String? _error;

  List<String> get _options => _choices.text
      .split('\n')
      .map((line) => line.trim())
      .where((line) => line.isNotEmpty)
      .toList();

  Future<void> _chooseDate({required bool start}) async {
    final today = DateUtils.dateOnly(DateTime.now());
    final previous = start ? _start : _end;
    final selected = await showDatePicker(
      context: context,
      initialDate: previous == null || previous.isBefore(today)
          ? today
          : previous,
      firstDate: today,
      lastDate: DateTime(today.year + 10, 12, 31),
    );
    if (!mounted || selected == null) return;
    setState(() {
      if (start) {
        _start = selected;
      } else {
        _end = selected;
      }
    });
  }

  Future<void> _submit() async {
    if (_saving || !_form.currentState!.validate()) return;
    if (!_voting && _discussion == 'disabled') {
      setState(() => _error = 'Habilite a votação ou a discussão.');
      return;
    }
    final end = _end;
    if (end != null && _start != null && end.isBefore(_start!)) {
      setState(
        () => _error = 'A data final precisa ser igual ou posterior ao início.',
      );
      return;
    }
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await widget.save((
        title: _title.text.trim(),
        description: _description.text.trim(),
        options: _voting ? _options : const [],
        startsAt: _start,
        endsAt: end == null ? null : DateTime(end.year, end.month, end.day + 1),
        representedCoursesOnly: _representedCoursesOnly,
        secret: _secret,
        discussionAudience: _discussion == 'disabled' ? null : _discussion,
        restrictedAccess: _restrictedAccess,
        restrictedResults: _restrictedResults,
      ));
      if (mounted) Navigator.pop(context, true);
    } on StudentPollFailure catch (failure) {
      if (!mounted) return;
      setState(() {
        _saving = false;
        _error = failure.message;
      });
    }
  }

  @override
  void dispose() {
    _title.dispose();
    _description.dispose();
    _choices.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final dates = MaterialLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(title: const Text('Nova consulta')),
      body: Form(
        key: _form,
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            TextFormField(
              controller: _title,
              enabled: !_saving,
              decoration: const InputDecoration(labelText: 'Título'),
              validator: (value) => value == null || value.trim().isEmpty
                  ? 'Informe um título.'
                  : null,
            ),
            const SizedBox(height: 12),
            TextFormField(
              controller: _description,
              enabled: !_saving,
              decoration: const InputDecoration(labelText: 'Proposta'),
              maxLines: 4,
            ),
            SwitchListTile(
              title: const Text('Incluir votação'),
              value: _voting,
              onChanged: _saving
                  ? null
                  : (value) => setState(() => _voting = value),
            ),
            if (_voting)
              TextFormField(
                controller: _choices,
                enabled: !_saving,
                decoration: const InputDecoration(
                  labelText: 'Opções de voto',
                  helperText: 'Digite uma opção por linha.',
                ),
                minLines: 2,
                maxLines: 6,
                validator: (_) {
                  final options = _options;
                  return options.length < 2 ||
                          options
                                  .map((option) => option.toLowerCase())
                                  .toSet()
                                  .length !=
                              options.length
                      ? 'Informe pelo menos duas opções diferentes.'
                      : null;
                },
              ),
            const SizedBox(height: 12),
            DropdownButtonFormField<String>(
              initialValue: _discussion,
              decoration: const InputDecoration(
                labelText: 'Público da discussão',
              ),
              items: const [
                DropdownMenuItem(
                  value: 'disabled',
                  child: Text('Sem discussão'),
                ),
                DropdownMenuItem(
                  value: 'all_students',
                  child: Text('Estudantes da instituição'),
                ),
                DropdownMenuItem(
                  value: 'represented_courses',
                  child: Text('Cursos representados'),
                ),
              ],
              onChanged: _saving
                  ? null
                  : (value) => setState(() => _discussion = value!),
            ),
            const SizedBox(height: 12),
            _viewAudience(
              'Público de acesso',
              _restrictedAccess,
              (value) => setState(() => _restrictedAccess = value),
            ),
            const SizedBox(height: 12),
            if (_voting)
              _viewAudience(
                'Público dos resultados',
                _restrictedResults,
                (value) => setState(() => _restrictedResults = value),
              ),
            ListTile(
              title: Text(_voting ? 'Início da votação' : 'Início da consulta'),
              subtitle: Text(
                _start == null
                    ? 'Ao cadastrar'
                    : dates.formatCompactDate(_start!),
              ),
              trailing: _start == null
                  ? null
                  : IconButton(
                      tooltip: 'Usar início imediato',
                      onPressed: _saving
                          ? null
                          : () => setState(() => _start = null),
                      icon: const Icon(Icons.clear),
                    ),
              onTap: _saving ? null : () => _chooseDate(start: true),
            ),
            if (_voting)
              SwitchListTile(
                title: const Text('Somente cursos representados pelo CA'),
                subtitle: const Text(
                  'Desativado permite votar a estudantes da instituição.',
                ),
                value: _representedCoursesOnly,
                onChanged: _saving
                    ? null
                    : (value) =>
                          setState(() => _representedCoursesOnly = value),
              ),
            if (_voting)
              SwitchListTile(
                title: const Text('Voto secreto'),
                subtitle: const Text(
                  'A escolha entra apenas na contagem da opção.',
                ),
                value: _secret,
                onChanged: _saving
                    ? null
                    : (value) => setState(() => _secret = value),
              ),
            ListTile(
              title: Text(
                _voting ? 'Último dia para votar' : 'Prazo da consulta',
              ),
              subtitle: Text(
                _end == null ? 'Sem prazo' : dates.formatCompactDate(_end!),
              ),
              trailing: _end == null
                  ? null
                  : IconButton(
                      tooltip: 'Remover prazo',
                      onPressed: _saving
                          ? null
                          : () => setState(() => _end = null),
                      icon: const Icon(Icons.clear),
                    ),
              onTap: _saving ? null : () => _chooseDate(start: false),
            ),
            if (_error case final error?)
              Text(
                error,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            FilledButton(
              onPressed: _saving ? null : _submit,
              child: const Text('Cadastrar consulta'),
            ),
          ],
        ),
      ),
    );
  }

  Widget _viewAudience(
    String label,
    bool restricted,
    ValueChanged<bool> change,
  ) => DropdownButtonFormField<bool>(
    initialValue: restricted,
    decoration: InputDecoration(labelText: label),
    items: const [
      DropdownMenuItem(value: false, child: Text('Toda a instituição')),
      DropdownMenuItem(value: true, child: Text('Cursos representados')),
    ],
    onChanged: _saving ? null : (value) => change(value!),
  );
}
