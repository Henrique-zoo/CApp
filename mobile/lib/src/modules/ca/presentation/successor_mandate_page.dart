/// Prepara o período e a composição do próximo mandato de um CA.
library;

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../application/academic_center_creation.dart';
import '../application/mandate_management.dart';
import 'create_academic_center_page.dart' show MemberSearchPage;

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
  final _title = TextEditingController();
  final _members = <UuidValue, List<InitialMember>>{};
  DateTime? _start;
  DateTime? _end;
  String? _error;

  Future<void> _selectDate({required bool start}) async {
    final today = DateTime.now();
    final date = await showDatePicker(
      context: context,
      initialDate: (start ? _start : _end) ?? today,
      firstDate: DateTime(today.year - 10),
      lastDate: DateTime(today.year + 10),
    );
    if (!mounted || date == null) return;
    setState(() {
      if (start) {
        _start = date;
      } else {
        _end = date;
      }
    });
  }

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
    final start = _start;
    final end = _end;
    if (start == null || end == null || !start.isBefore(end)) {
      setState(
        () => _error = 'Informe as datas do mandato. O fim precisa ser posterior ao início.',
      );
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
      startDate: start.toIso8601String().split('T').first,
      endDate: end.toIso8601String().split('T').first,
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
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final dates = MaterialLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(title: const Text('Gestão sucessora')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          TextField(
            controller: _title,
            decoration: const InputDecoration(
              labelText: 'Nome da gestão (opcional)',
            ),
          ),
          ListTile(
            title: const Text('Início do mandato'),
            subtitle: _start == null
                ? null
                : Text(dates.formatShortDate(_start!)),
            onTap: () => _selectDate(start: true),
          ),
          ListTile(
            title: const Text('Fim do mandato'),
            subtitle: _end == null ? null : Text(dates.formatShortDate(_end!)),
            onTap: () => _selectDate(start: false),
          ),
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
    );
  }
}
