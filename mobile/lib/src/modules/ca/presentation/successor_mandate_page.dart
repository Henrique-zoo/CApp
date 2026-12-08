/// Prepara o período e a composição do próximo mandato de um CA.
library;

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../application/academic_center_creation.dart';
import '../application/mandate_management.dart';
import 'create_academic_center_page.dart' show MemberSearchPage;
import 'mandate_date_fields.dart';

class SuccessorMandatePage extends StatefulWidget {
  const SuccessorMandatePage({
    super.key,
    required this.roles,
    required this.findMembers,
  });
  final List<MandateRole> roles;
  final Future<List<InitialMember>> Function(String) findMembers;

  @override
  State<SuccessorMandatePage> createState() => _SuccessorMandatePageState();
}

class _SuccessorMandatePageState extends State<SuccessorMandatePage> {
  final _form = GlobalKey<FormState>();
  final _title = TextEditingController();
  final _start = TextEditingController();
  final _end = TextEditingController();
  final _members = <UuidValue, List<InitialMember>>{};
  String? _error;

  Future<void> _add(MandateRole role) async {
    final members = _members.putIfAbsent(role.id, () => []);
    final selected = await Navigator.of(context).push<InitialMember>(
      MaterialPageRoute(
        builder: (_) => MemberSearchPage(
          findMembers: widget.findMembers,
          excluded: {for (final member in members) member.id},
        ),
      ),
    );
    if (mounted && selected != null) setState(() => members.add(selected));
  }

  void _submit() {
    if (!_form.currentState!.validate()) return;

    final period = parseMandatePeriod(_start.text, _end.text);
    if (period == null) {
      setState(() => _error = 'Informe um período válido para o mandato.');
      return;
    }

    if (widget.roles.any(
      (role) => role.required && (_members[role.id]?.isEmpty ?? true),
    )) {
      setState(() => _error = 'Preencha os cargos obrigatórios.');
      return;
    }
    final title = _title.text.trim();

    Navigator.pop<SuccessorMandate>(context, (
      title: title.isEmpty ? null : title,
      startDate: period.start.toIso8601String().split('T').first,
      endDate: period.end.toIso8601String().split('T').first,
      assignments: [
        for (final role in widget.roles)
          for (final member in _members[role.id] ?? <InitialMember>[])
            (userId: member.id, roleId: role.id),
      ],
    ));
  }

  @override
  void dispose() {
    _title.dispose();
    _start.dispose();
    _end.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Gestão sucessora')),
      body: Form(
        key: _form,
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            TextField(
              controller: _title,
              decoration: const InputDecoration(
                labelText: 'Nome da gestão (opcional)',
              ),
            ),
            const SizedBox(height: 12),
            MandateDateFields(start: _start, end: _end, showCalendar: true),
            for (final role in widget.roles) ...[
              ListTile(
                title: Text(role.name),
                subtitle: role.required ? const Text('Obrigatório') : null,
                trailing: IconButton(
                  icon: const Icon(Icons.person_add_outlined),
                  tooltip: 'Adicionar integrante em ${role.name}',
                  onPressed: (_members[role.id]?.length ?? 0) < role.maxMembers
                      ? () => _add(role)
                      : null,
                ),
              ),
              for (final member in _members[role.id] ?? <InitialMember>[])
                ListTile(
                  title: Text(member.nickname),
                  trailing: IconButton(
                    icon: const Icon(Icons.remove_circle_outline),
                    tooltip: 'Remover ${member.nickname}',
                    onPressed: () =>
                        setState(() => _members[role.id]!.remove(member)),
                  ),
                ),
            ],
            if (_error case final error?)
              Text(
                error,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            FilledButton(
              onPressed: _submit,
              child: const Text('Revisar nova gestão'),
            ),
          ],
        ),
      ),
    );
  }
}
