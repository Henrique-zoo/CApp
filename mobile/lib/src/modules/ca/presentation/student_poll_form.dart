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
        options: _options,
        startsAt: _start,
        endsAt: end == null ? null : DateTime(end.year, end.month, end.day + 1),
        representedCoursesOnly: _representedCoursesOnly,
        secret: _secret,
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
            TextFormField(
              controller: _description,
              enabled: !_saving,
              decoration: const InputDecoration(labelText: 'Proposta'),
              maxLines: 4,
            ),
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
            ListTile(
              title: const Text('Início da votação'),
              subtitle: Text(
                _start == null
                    ? 'Ao cadastrar'
                    : dates.formatShortDate(_start!),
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
            SwitchListTile(
              title: const Text('Somente cursos representados pelo CA'),
              subtitle: const Text(
                'Desativado permite votar a estudantes da instituição.',
              ),
              value: _representedCoursesOnly,
              onChanged: _saving
                  ? null
                  : (value) => setState(() => _representedCoursesOnly = value),
            ),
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
              title: const Text('Último dia para votar'),
              subtitle: Text(
                _end == null ? 'Sem prazo' : dates.formatShortDate(_end!),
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
}
