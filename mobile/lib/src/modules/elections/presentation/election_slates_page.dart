/// Lista candidaturas e abre o formulário de quem pode inscrever uma chapa.
///
/// A interface usa os cargos e o prazo consultados na eleição. A confirmação
/// da candidatura permite ao representante acessar sua cerimônia de chaves.
library;

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../application/slate_registration.dart';

class ElectionSlatesPage extends StatefulWidget {
  const ElectionSlatesPage({
    super.key,
    required this.load,
    required this.register,
    required this.applicant,
    required this.pickCandidate,
    this.openAuthority,
  });

  final Future<SlateOptions> Function() load;
  final Future<void> Function(SlateDraft) register;
  final SlateCandidate? applicant;
  final Future<SlateCandidate?> Function(BuildContext, Set<UuidValue>)
  pickCandidate;
  final void Function(BuildContext)? openAuthority;

  @override
  State<ElectionSlatesPage> createState() => _ElectionSlatesPageState();
}

class _ElectionSlatesPageState extends State<ElectionSlatesPage> {
  late Future<SlateOptions> _options = widget.load();

  void _reload() {
    setState(() {
      _options = widget.load();
    });
  }

  Future<void> _register(SlateOptions options, SlateCandidate applicant) async {
    final registered = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (_) => _SlateForm(
          roles: options.roles,
          applicant: applicant,
          pickCandidate: widget.pickCandidate,
          register: widget.register,
        ),
      ),
    );
    if (mounted && registered == true) _reload();
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('Chapas')),
    body: FutureBuilder(
      future: _options,
      builder: (context, snapshot) {
        if (snapshot.connectionState != ConnectionState.done) {
          return const Center(child: CircularProgressIndicator());
        }
        if (snapshot.hasError) {
          return Center(
            child: TextButton(
              onPressed: _reload,
              child: const Text('Tentar carregar as chapas novamente'),
            ),
          );
        }

        final options = snapshot.requireData;
        final deadline = options.registrationEndsAt?.toLocal();
        final dates = MaterialLocalizations.of(context);
        final applicant = widget.applicant;

        return ListView(
          padding: const EdgeInsets.all(16),
          children: [
            if (deadline != null)
              Text(
                'Prazo de inscrição: ${dates.formatCompactDate(deadline)} às '
                '${dates.formatTimeOfDay(TimeOfDay.fromDateTime(deadline))}',
              ),
            if (options.slates.isEmpty)
              const ListTile(title: Text('Nenhuma chapa inscrita.')),
            for (final slate in options.slates)
              ListTile(
                title: Text(slate.name),
                subtitle: slate.representative ? const Text('Sua chapa') : null,
                trailing: slate.representative && widget.openAuthority != null
                    ? TextButton(
                        onPressed: () => widget.openAuthority?.call(context),
                        child: const Text('Chave da chapa'),
                      )
                    : null,
              ),
            if (options.canRegister && applicant != null)
              FilledButton.icon(
                onPressed: () => _register(options, applicant),
                icon: const Icon(Icons.add),
                label: const Text('Inscrever chapa'),
              ),
          ],
        );
      },
    ),
  );
}

class _SlateForm extends StatefulWidget {
  const _SlateForm({
    required this.roles,
    required this.applicant,
    required this.pickCandidate,
    required this.register,
  });

  final List<SlateRole> roles;
  final SlateCandidate applicant;
  final Future<SlateCandidate?> Function(BuildContext, Set<UuidValue>)
  pickCandidate;
  final Future<void> Function(SlateDraft) register;

  @override
  State<_SlateForm> createState() => _SlateFormState();
}

class _SlateFormState extends State<_SlateForm> {
  final _name = TextEditingController();
  final _members = <UuidValue, List<SlateCandidate>>{};
  bool _saving = false;
  String? _error;

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  Future<void> _add(SlateRole role) async {
    final selected = _members[role.id] ?? const [];
    final member = await widget.pickCandidate(context, {
      widget.applicant.id,
      for (final candidate in selected) candidate.id,
    });
    if (!mounted || member == null) return;
    setState(() => (_members[role.id] ??= []).add(member));
  }

  Future<void> _submit() async {
    final name = _name.text.trim();
    if (name.isEmpty) {
      setState(() => _error = 'Informe o nome da chapa.');
      return;
    }
    if (widget.roles.any(
      (role) => role.required && (_members[role.id]?.isEmpty ?? true),
    )) {
      setState(() => _error = 'Preencha os cargos obrigatórios.');
      return;
    }

    final members = [
      for (final entry in _members.entries)
        for (final member in entry.value) (role: entry.key, account: member.id),
    ];
    if (!members.any((member) => member.account == widget.applicant.id)) {
      setState(() => _error = 'Inclua sua conta em um dos cargos da chapa.');
      return;
    }

    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await widget.register((name: name, members: members));
      if (mounted) Navigator.pop(context, true);
    } on Exception catch (error) {
      if (!mounted) return;
      setState(() {
        _saving = false;
        _error = error is SlateRegistrationFailure
            ? error.message
            : 'Não foi possível inscrever a chapa. Tente novamente.';
      });
    }
  }

  Widget _role(SlateRole role) {
    final members = _members[role.id] ?? const [];
    final canAdd = !_saving && members.length < role.maxMembers;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          role.required ? '${role.name} (obrigatório)' : role.name,
          style: Theme.of(context).textTheme.titleMedium,
        ),
        for (final member in members)
          ListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(member.nickname),
            trailing: IconButton(
              tooltip: 'Remover ${member.nickname}',
              onPressed: _saving
                  ? null
                  : () => setState(() => members.remove(member)),
              icon: const Icon(Icons.close),
            ),
          ),
        if (canAdd)
          Wrap(
            spacing: 8,
            children: [
              TextButton(
                onPressed: () => _add(role),
                child: const Text('Buscar integrante'),
              ),
              if (!members.any((member) => member.id == widget.applicant.id))
                TextButton(
                  onPressed: () => setState(
                    () => (_members[role.id] ??= []).add(widget.applicant),
                  ),
                  child: const Text('Incluir minha conta'),
                ),
            ],
          ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) => PopScope(
    canPop: !_saving,
    child: Scaffold(
      appBar: AppBar(title: const Text('Inscrever chapa')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          TextField(
            controller: _name,
            enabled: !_saving,
            maxLength: 200,
            decoration: const InputDecoration(labelText: 'Nome da chapa'),
          ),
          for (final role in widget.roles)
            Padding(
              padding: const EdgeInsets.only(bottom: 12),
              child: _role(role),
            ),
          if (_error case final error?)
            Text(
              error,
              style: TextStyle(color: Theme.of(context).colorScheme.error),
            ),
          FilledButton(
            onPressed: _saving ? null : _submit,
            child: Text(_saving ? 'Inscrevendo…' : 'Confirmar inscrição'),
          ),
        ],
      ),
    ),
  );
}
