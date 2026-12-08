/// Composição da gestão vigente e registro da gestão sucessora.
library;

import 'dart:async';

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../application/academic_center_creation.dart';
import '../application/mandate_management.dart';
import 'create_academic_center_page.dart' show CustomRolePage, MemberSearchPage;
import 'successor_mandate_page.dart';

class MandateManagementPage extends StatefulWidget {
  const MandateManagementPage({
    super.key,
    required this.center,
    required this.gateway,
    required this.findMembers,
    required this.onChanged,
  });

  final UuidValue center;
  final MandateManagementGateway gateway;
  final Future<List<InitialMember>> Function(String) findMembers;
  final Future<void> Function() onChanged;

  @override
  State<MandateManagementPage> createState() => _MandateManagementPageState();
}

class _MandateManagementPageState extends State<MandateManagementPage> {
  late Future<(MandateManagementOptions, ManagedMandate?)> _management =
      _load();
  bool _busy = false;

  Future<(MandateManagementOptions, ManagedMandate?)> _load() => (
    widget.gateway.options(widget.center),
    widget.gateway.current(widget.center),
  ).wait;

  Future<void> _save(Future<void> Function() action) async {
    if (_busy) return;
    setState(() => _busy = true);
    try {
      await action();
      if (!mounted) return;
      setState(() {
        _management = _load();
      });
      await widget.onChanged();
    } on MandateManagementFailure catch (failure) {
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(failure.message)));
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _add(ManagedMandate mandate, List<MandateRole> roles) async {
    final role = await showModalBottomSheet<MandateRole>(
      context: context,
      builder: (context) => SafeArea(
        child: ListView(
          shrinkWrap: true,
          children: [
            for (final role in roles)
              ListTile(
                title: Text(role.name),
                onTap: () => Navigator.pop(context, role),
              ),
          ],
        ),
      ),
    );
    if (!mounted || role == null) return;
    final member = await Navigator.of(context).push<InitialMember>(
      MaterialPageRoute(
        builder: (_) => MemberSearchPage(
          findMembers: widget.findMembers,
          excluded: {
            for (final member in mandate.members)
              if (member.role == role.name && member.userId != null)
                member.userId!,
          },
        ),
      ),
    );
    if (!mounted || member == null) return;
    await _save(
      () => widget.gateway.link(widget.center, mandate.id, member, role),
    );
  }

  Future<void> _confirm(
    String message,
    String label,
    Future<void> Function() action,
  ) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(message),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('Cancelar'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, true),
            child: Text(label),
          ),
        ],
      ),
    );
    if (mounted && confirmed == true) await _save(action);
  }

  Future<void> _successor(List<MandateRole> roles) async {
    final successor = await Navigator.of(context).push<SuccessorMandate>(
      MaterialPageRoute(
        builder: (_) =>
            SuccessorMandatePage(roles: roles, findMembers: widget.findMembers),
      ),
    );
    if (!mounted || successor == null) return;
    await _confirm(
      'Registrar a nova gestão? O mandato anterior será preservado no histórico.',
      'Registrar',
      () => widget.gateway.transition(widget.center, successor),
    );
  }

  Future<void> _createRole(List<RolePermission> permissions) async {
    final role = await Navigator.of(context).push<CustomRole>(
      MaterialPageRoute(
        builder: (_) => CustomRolePage(permissions: permissions),
      ),
    );
    if (mounted && role != null) {
      await _save(() => widget.gateway.createRole(widget.center, role));
    }
  }

  Future<void> _editCapacity(MandateRole role) async {
    int? draft = role.maxMembers;
    final capacity = await showDialog<int>(
      context: context,
      builder: (dialog) => StatefulBuilder(
        builder: (context, update) => AlertDialog(
          title: Text('Editar limite de ${role.name}'),
          content: TextFormField(
            initialValue: role.maxMembers.toString(),
            keyboardType: TextInputType.number,
            decoration: const InputDecoration(
              labelText: 'Limite de integrantes',
            ),
            onChanged: (value) =>
                update(() => draft = int.tryParse(value.trim())),
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(dialog),
              child: const Text('Cancelar'),
            ),
            FilledButton(
              onPressed: draft == null || draft! < 1 || draft! > 2147483647
                  ? null
                  : () => Navigator.pop(dialog, draft),
              child: const Text('Salvar limite'),
            ),
          ],
        ),
      ),
    );
    if (mounted && capacity != null && capacity != role.maxMembers) {
      await _save(
        () =>
            widget.gateway.updateRoleCapacity(widget.center, role.id, capacity),
      );
    }
  }

  @override
  Widget build(BuildContext context) => FutureBuilder(
    future: _management,
    builder: (context, snapshot) {
      if (snapshot.connectionState != ConnectionState.done) {
        return const Center(child: CircularProgressIndicator());
      }
      if (snapshot.hasError) {
        return Center(
          child: TextButton(
            onPressed: () => setState(() {
              _management = _load();
            }),
            child: const Text('Tentar carregar a gestão novamente'),
          ),
        );
      }
      final (options, mandate) = snapshot.requireData;
      final available = [
        for (final role in options.roles)
          if (mandate == null ||
              mandate.members
                      .where((member) => member.role == role.name)
                      .length <
                  role.maxMembers)
            role,
      ];
      return ListView(
        padding: const EdgeInsets.all(16),
        children: [
          if (_busy) const LinearProgressIndicator(),
          if (mandate == null)
            const ListTile(title: Text('Nenhum mandato vigente registrado.'))
          else ...[
            ListTile(title: Text(mandate.title ?? 'Gestão vigente')),
            for (final member in mandate.members)
              ListTile(
                title: Text(member.name),
                subtitle: Text(member.role),
                trailing: !options.canManage
                    ? null
                    : IconButton(
                        icon: const Icon(Icons.person_remove_outlined),
                        tooltip: 'Desvincular ${member.name}',
                        onPressed: _busy
                            ? null
                            : () => _confirm(
                                'Desvincular ${member.name} da gestão?',
                                'Desvincular',
                                () => widget.gateway.unlink(
                                  widget.center,
                                  mandate.id,
                                  member.id,
                                ),
                              ),
                      ),
              ),
            if (options.canManage) ...[
              FilledButton(
                onPressed: _busy || available.isEmpty
                    ? null
                    : () => _add(mandate, available),
                child: const Text('Vincular integrante'),
              ),
              OutlinedButton(
                onPressed: _busy
                    ? null
                    : () => _confirm(
                        'Encerrar o mandato vigente?',
                        'Encerrar',
                        () => widget.gateway.conclude(widget.center),
                      ),
                child: const Text('Encerrar mandato'),
              ),
            ],
          ],
          if (options.canTransition)
            OutlinedButton(
              onPressed: _busy ? null : () => _successor(options.roles),
              child: const Text('Registrar gestão sucessora'),
            ),
          if (options.canManage)
            ExpansionTile(
              title: const Text('Cargos da gestão'),
              children: [
                for (final role in options.roles)
                  ListTile(
                    title: Text(role.name),
                    subtitle: Text('Limite de integrantes: ${role.maxMembers}'),
                    onTap: role.custom && !_busy
                        ? () => _editCapacity(role)
                        : null,
                    trailing: role.custom
                        ? IconButton(
                            tooltip: 'Arquivar ${role.name}',
                            icon: const Icon(Icons.archive_outlined),
                            onPressed: _busy
                                ? null
                                : () => _confirm(
                                    'Arquivar o cargo ${role.name}?',
                                    'Arquivar',
                                    () => widget.gateway.archiveRole(
                                      widget.center,
                                      role.id,
                                    ),
                                  ),
                          )
                        : null,
                  ),
                OutlinedButton(
                  onPressed: _busy
                      ? null
                      : () => _createRole(options.rolePermissions),
                  child: const Text('Criar cargo'),
                ),
              ],
            ),
        ],
      );
    },
  );
}
