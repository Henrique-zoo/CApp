/// Composição da navegação por eleições do Centro Acadêmico selecionado.
///
/// A lista envia o UUID do CA. Ao abrir uma eleição, a votação, a auditoria e
/// as ações de autoridade recebem o UUID específico encontrado no catálogo.
library;

import 'dart:async';
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../modules/ca/ca.dart' show InitialMember;
import '../modules/ca/ca_widgets.dart' show MemberSearchPage;
import '../modules/elections/elections.dart';
import '../modules/elections/elections_widgets.dart';
import 'app_dependencies.dart';
import 'election_setup_page.dart';

/// Abre a mesma eleição a partir do catálogo ou de um destaque do Início.
///
/// O hash configurado para a demonstração é usado só quando [election] tem
/// exatamente o UUID informado na configuração.
void openElection(
  BuildContext context, {
  required AppDependencies dependencies,
  required ElectionSummary election,
  required String configuredElectionId,
  required String configuredManifestHash,
}) {
  Navigator.of(context).push<void>(
    MaterialPageRoute(
      builder: (_) => _ElectionDetails(
        dependencies: dependencies,
        election: election,
        initialHash: election.id.uuid == configuredElectionId.toLowerCase()
            ? configuredManifestHash
            : '',
      ),
    ),
  );
}

/// Mostra o histórico eleitoral e as preparações visíveis à conta no CA ativo.
class ElectionWorkspace extends StatefulWidget {
  const ElectionWorkspace({
    super.key,
    required this.loadElections,
    required this.loadPreparations,
    required this.findMembers,
    required this.open,
    required this.configure,
    this.designate,
    this.loadMandateDuration,
    this.saveMandateDuration,
  });

  final Future<List<ElectionSummary>> Function() loadElections;
  final Future<List<ElectionPreparation>> Function() loadPreparations;
  final Future<List<InitialMember>> Function(String) findMembers;
  final void Function(BuildContext, ElectionSummary) open;
  final Future<void> Function(UuidValue, ElectionSetupDraft) configure;

  /// Ação fornecida quando a conta pode designar a comissão deste CA.
  final Future<void> Function(UuidValue election, UuidValue account)? designate;
  final Future<int?> Function()? loadMandateDuration;
  final Future<void> Function(int)? saveMandateDuration;

  @override
  State<ElectionWorkspace> createState() => _ElectionWorkspaceState();
}

class _ElectionWorkspaceState extends State<ElectionWorkspace> {
  late var _elections = widget.loadElections();
  late var _preparations = widget.loadPreparations();
  bool _designating = false;

  Future<void> _reload() async {
    final elections = widget.loadElections();
    final preparations = widget.loadPreparations();
    setState(() {
      _elections = elections;
      _preparations = preparations;
    });
    await (
      elections.then<void>((_) {}, onError: (Object _) {}),
      preparations.then<void>((_) {}, onError: (Object _) {}),
    ).wait;
  }

  Future<void> _editDuration() async {
    final save = widget.saveMandateDuration;
    if (save == null) return;
    try {
      final previous = await widget.loadMandateDuration?.call();
      if (!mounted) return;
      var months = previous;
      final selected = await showDialog<int>(
        context: context,
        builder: (context) => AlertDialog(
          title: const Text('Duração do mandato'),
          content: TextFormField(
            initialValue: previous?.toString(),
            keyboardType: TextInputType.number,
            decoration: const InputDecoration(labelText: 'Meses (1 a 120)'),
            onChanged: (value) => months = int.tryParse(value),
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context),
              child: const Text('Cancelar'),
            ),
            FilledButton(
              onPressed: () {
                final value = months;
                if (value != null && value >= 1 && value <= 120) {
                  Navigator.pop(context, value);
                }
              },
              child: const Text('Salvar'),
            ),
          ],
        ),
      );
      if (selected == null) return;
      await save(selected);
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Duração do mandato atualizada.')),
        );
      }
    } on Exception {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
            content: Text('Não foi possível salvar a duração do mandato.'),
          ),
        );
      }
    }
  }

  Future<void> _designate() async {
    final designate = widget.designate;
    if (designate == null || _designating) return;

    final member = await Navigator.of(context).push<InitialMember>(
      MaterialPageRoute(
        builder: (_) => MemberSearchPage(
          findMembers: widget.findMembers,
          excluded: const {},
        ),
      ),
    );
    if (!mounted || member == null) return;

    final confirmed = await showDialog<bool>(
      context: context,
      builder: (dialog) => AlertDialog(
        title: const Text('Indicar comissão eleitoral'),
        content: Text(
          '${member.nickname} poderá criar a eleição e definir seus prazos.',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(dialog, false),
            child: const Text('Cancelar'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(dialog, true),
            child: const Text('Confirmar indicação'),
          ),
        ],
      ),
    );
    if (!mounted || confirmed != true) return;

    setState(() => _designating = true);
    try {
      await designate(const Uuid().v4obj(), member.id);
      if (mounted) await _reload();
    } catch (_) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Não foi possível indicar a comissão.')),
      );
    } finally {
      if (mounted) setState(() => _designating = false);
    }
  }

  Future<void> _configure(ElectionPreparation preparation) async {
    if (!preparation.canConfigure) return;

    final saved = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (_) => ElectionSetupPage(
          save: (draft) => widget.configure(preparation.id, draft),
        ),
      ),
    );
    if (mounted && saved == true) await _reload();
  }

  @override
  Widget build(BuildContext context) {
    final dates = MaterialLocalizations.of(context);
    return RefreshIndicator(
      onRefresh: _reload,
      child: ListView(
        key: const PageStorageKey('election-catalog'),
        physics: const AlwaysScrollableScrollPhysics(),
        padding: const EdgeInsets.all(16),
        children: [
          if (widget.saveMandateDuration != null)
            OutlinedButton(
              onPressed: _editDuration,
              child: const Text('Definir duração do mandato'),
            ),
          if (widget.designate != null)
            FilledButton.icon(
              onPressed: _designating ? null : _designate,
              icon: const Icon(Icons.person_add_outlined),
              label: Text(
                _designating ? 'Indicando…' : 'Indicar comissão eleitoral',
              ),
            ),
          FutureBuilder(
            future: _preparations,
            builder: (context, snapshot) {
              if (snapshot.hasError) {
                return TextButton(
                  onPressed: _reload,
                  child: const Text('Tentar carregar as indicações novamente'),
                );
              }
              return Column(
                children: [
                  for (final preparation
                      in snapshot.data ?? <ElectionPreparation>[])
                    ListTile(
                      title: Text(
                        preparation.canConfigure
                            ? 'Configurar eleição'
                            : 'Aguardando configuração',
                      ),
                      subtitle: Text(
                        'Comissão · ${preparation.representative}',
                      ),
                      trailing: preparation.canConfigure
                          ? const Icon(Icons.chevron_right)
                          : null,
                      onTap: preparation.canConfigure
                          ? () => _configure(preparation)
                          : null,
                    ),
                ],
              );
            },
          ),
          FutureBuilder(
            future: _elections,
            builder: (context, snapshot) {
              if (snapshot.connectionState != ConnectionState.done) {
                return const LinearProgressIndicator();
              }
              if (snapshot.hasError) {
                return TextButton(
                  onPressed: _reload,
                  child: const Text('Tentar carregar as eleições novamente'),
                );
              }
              final elections = snapshot.requireData;
              return Column(
                children: [
                  if (elections.isEmpty)
                    const ListTile(
                      title: Text('Nenhuma eleição disponível neste CA.'),
                    ),
                  for (final election in elections)
                    ListTile(
                      title: Text(switch (election.status) {
                        'preparing' => 'Eleição em preparação',
                        'closed' => 'Eleição encerrada',
                        'cancelled' => 'Eleição cancelada',
                        _ => 'Eleição',
                      }),
                      subtitle: Text(
                        '${dates.formatCompactDate(election.startsAt.toLocal())} – '
                        '${dates.formatCompactDate(election.endsAt.toLocal())}',
                      ),
                      trailing: const Icon(Icons.chevron_right),
                      onTap: () => widget.open(context, election),
                    ),
                ],
              );
            },
          ),
        ],
      ),
    );
  }
}

class _ElectionDetails extends StatefulWidget {
  const _ElectionDetails({
    required this.dependencies,
    required this.election,
    required this.initialHash,
  });

  final AppDependencies dependencies;
  final ElectionSummary election;
  final String initialHash;

  @override
  State<_ElectionDetails> createState() => _ElectionDetailsState();
}

class _ElectionDetailsState extends State<_ElectionDetails> {
  late Future<Map<String, dynamic>> _details;
  Map<String, dynamic>? _latest;
  late String _hash = widget.initialHash;
  Timer? _refreshTimer;
  bool _loading = false;
  bool _voting = false;

  AppDependencies get _dependencies => widget.dependencies;
  UuidValue get _id => widget.election.id;

  @override
  void initState() {
    super.initState();
    _details = _load();
    _refreshTimer = Timer.periodic(
      const Duration(seconds: 5),
      (_) => _refresh(),
    );
  }

  @override
  void dispose() {
    _refreshTimer?.cancel();
    super.dispose();
  }

  Future<Map<String, dynamic>> _load() async {
    _loading = true;
    try {
      final data = await _dependencies.electionDetails(_id);
      _latest = data;
      return data;
    } finally {
      _loading = false;
    }
  }

  void _refresh() {
    if (_loading || !mounted) return;
    setState(() {
      _details = _load();
    });
  }

  void _openSlates(Map<String, dynamic> cycle) {
    Navigator.of(context)
        .push<void>(
          MaterialPageRoute(
            builder: (_) => ElectionSlatesPage(
              load: () => _dependencies.electionSlates.options(_id),
              register: (draft) => _dependencies.enrollSlate(
                widget.election,
                draft,
                useCredential:
                    cycle['automated'] == true &&
                    cycle['modality'] == 'confidential',
              ),
              applicant: _dependencies.slateApplicant,
              pickCandidate: (context, excluded) =>
                  Navigator.of(context).push<InitialMember>(
                    MaterialPageRoute(
                      builder: (_) => MemberSearchPage(
                        findMembers:
                            _dependencies.academicCenterCreation.findMembers,
                        excluded: excluded,
                      ),
                    ),
                  ),
              openAuthority:
                  cycle['modality'] == 'confidential' &&
                      cycle['automated'] != true
                  ? _showAuthority
                  : null,
            ),
          ),
        )
        .then((_) => _refresh());
  }

  void _showAuthority(BuildContext context) => Navigator.of(context).push<void>(
    MaterialPageRoute(
      builder: (_) => ElectionAuthorityPage(
        session: _dependencies.secretVoting.authority(_id),
        manifestHash: _hash,
        automatic: _latest?['automated'] == true,
      ),
    ),
  );

  Future<void> _vote(UuidValue? slate, String label) async {
    if (_voting) return;
    final confirm = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Confirmar voto identificado'),
        content: Text(
          'Seu voto em $label aparecerá no quadro com o identificador da sua conta.',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: const Text('Voltar'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, true),
            child: const Text('Confirmar voto'),
          ),
        ],
      ),
    );
    if (confirm != true || !mounted || _voting) return;
    setState(() {
      _voting = true;
    });
    try {
      await _dependencies.voteIdentified(_id, slate);
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(const SnackBar(content: Text('Voto registrado.')));
      }
      _refresh();
    } on Exception {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
            content: Text(
              'Não foi possível registrar o voto. Confira sua elegibilidade e o prazo.',
            ),
          ),
        );
      }
    } finally {
      if (mounted) setState(() => _voting = false);
    }
  }

  Widget _identifiedBallot(Map<String, dynamic> data) {
    if (data['participated'] == true) {
      return const Text('Seu voto está registrado.');
    }
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        for (final slate in data['slates'] as List)
          ListTile(
            title: Text(slate['name'] as String),
            onTap: _voting
                ? null
                : () => _vote(
                    UuidValue.withFormatValidation(slate['id'] as String),
                    slate['name'] as String,
                  ),
          ),
        ListTile(
          title: const Text('Nulo'),
          onTap: _voting ? null : () => _vote(null, 'Nulo'),
        ),
      ],
    );
  }

  void _openBoard() {
    Navigator.of(context).push<void>(
      MaterialPageRoute(
        builder: (_) => _VoteBoardPage(
          load: (offset) => _dependencies.electionDetails(_id, after: offset),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) => FutureBuilder(
    future: _details,
    builder: (context, snapshot) {
      final data = snapshot.data ?? _latest;
      if (data == null) {
        return Scaffold(
          appBar: AppBar(title: const Text('Eleição')),
          body: Center(
            child: snapshot.hasError
                ? TextButton(
                    onPressed: _refresh,
                    child: const Text('Tentar novamente'),
                  )
                : const CircularProgressIndicator(),
          ),
        );
      }
      _hash = (data['manifestHash'] as String?) ?? widget.initialHash;
      final open = data['opened'] == true;
      final ended = data['ended'] == true;
      final confidential = data['modality'] == 'confidential';
      final hasManifest =
          confidential && _hash.isNotEmpty && data['manifestHash'] != null;

      return Scaffold(
        appBar: AppBar(
          title: const Text('Eleição'),
          actions: [
            if (ended)
              TextButton(
                onPressed: _openBoard,
                child: const Text('Quadro de votos'),
              ),
            TextButton(
              onPressed: () => _openSlates(data),
              child: const Text('Chapas'),
            ),
          ],
        ),
        body: hasManifest
            ? ElectionHome(
                key: ValueKey(_hash),
                classifyFailure: _dependencies.classifyVotingFailure,
                openAuthority: data['authority'] == true
                    ? () => _showAuthority(context)
                    : null,
                audit: (download, {bundleJson, anchorJson}) =>
                    _dependencies.secretVoting.audit(
                      _id,
                      trustedManifestHash: _hash,
                      download: download,
                      bundleJson: bundleJson,
                      anchorJson: anchorJson,
                    ),
                inspect: () => _dependencies.secretVoting.inspect(
                  _id,
                  trustedManifestHash: _hash,
                ),
                register: () async {
                  await _dependencies.voterRegistration.register(_id);
                },
              )
            : open && !confidential
            ? _identifiedBallot(data)
            : Center(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      data['status'] == 'cancelled'
                          ? 'Eleição cancelada'
                          : ended
                          ? 'Votação encerrada'
                          : 'Eleição em preparação',
                    ),
                    if (data['status'] == 'preparing')
                      FilledButton(
                        onPressed: () => _openSlates(data),
                        child: const Text('Chapas e inscrições'),
                      ),
                    if (confidential && data['authority'] == true)
                      TextButton(
                        onPressed: () => _showAuthority(context),
                        child: const Text('Autoridade eleitoral'),
                      ),
                  ],
                ),
              ),
      );
    },
  );
}

/// Quadro paginado com totais e cédulas depois do fim do prazo.
class _VoteBoardPage extends StatefulWidget {
  const _VoteBoardPage({required this.load});
  final Future<Map<String, dynamic>> Function(int offset) load;

  @override
  State<_VoteBoardPage> createState() => _VoteBoardPageState();
}

class _VoteBoardPageState extends State<_VoteBoardPage> {
  int _offset = 0;
  late Future<Map<String, dynamic>> _page = widget.load(0);

  void _open(int offset) {
    setState(() {
      _offset = offset;
      _page = widget.load(offset);
    });
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(
      title: const Text('Quadro de votos'),
      actions: [
        IconButton(
          onPressed: () => _open(_offset),
          icon: const Icon(Icons.refresh),
          tooltip: 'Atualizar quadro',
        ),
      ],
    ),
    body: FutureBuilder(
      future: _page,
      builder: (context, snapshot) {
        if (snapshot.connectionState != ConnectionState.done) {
          return const Center(child: CircularProgressIndicator());
        }
        if (snapshot.hasError) {
          return Center(
            child: TextButton(
              onPressed: () => _open(_offset),
              child: const Text('Tentar novamente'),
            ),
          );
        }
        final data = snapshot.requireData;
        final outcome = data['outcome'] as Map?;
        final confidential = data['modality'] == 'confidential';
        final votes = data['rows'] as List;
        final names = {
          for (final slate in data['slates'] as List)
            slate['id']: slate['name'],
          '00000000-0000-0000-0000-000000000000': 'Nulo',
          null: 'Nulo',
        };
        final totals = data['totals'] as List? ?? const [];
        final counts = {
          for (final total in totals) total['slateId']: total['count'],
        };
        return ListView(
          padding: const EdgeInsets.all(16),
          children: [
            Text(switch (outcome?['decision']) {
              'elected' => 'Chapa eleita: ${names[outcome?['slateId']]}',
              'tie' => 'Sem chapa eleita · empate',
              'no_valid_votes' => 'Sem chapa eleita · nenhum voto válido',
              _ =>
                data['status'] == 'cancelled'
                    ? 'Eleição cancelada'
                    : data['tallyStatus'] == 'annulled'
                    ? 'Apuração anulada'
                    : 'Aguardando apuração',
            }),
            if (data['nextElectionId'] != null)
              const Text('Uma nova eleição está aberta no catálogo.'),
            if (outcome?['mandateId'] != null) const Text('Gestão empossada.'),
            if (data['totals'] != null)
              for (final option in names.entries.where(
                (entry) => entry.key != null,
              ))
                ListTile(
                  title: Text(option.value as String),
                  trailing: Text('${counts[option.key] ?? 0}'),
                ),
            if (votes.isEmpty)
              const ListTile(title: Text('Nenhuma cédula nesta página.')),
            for (final (index, vote) in votes.indexed)
              ExpansionTile(
                title: Text('Cédula ${_offset + index + 1}'),
                subtitle: Text(
                  confidential ? 'Voto cifrado' : '${names[vote['slateId']]}',
                ),
                children: [
                  Padding(
                    padding: const EdgeInsets.all(12),
                    child: SelectableText(
                      confidential
                          ? const JsonEncoder.withIndent('  ').convert(vote)
                          : 'Conta ${vote['accountId']}\n${vote['castAt']}',
                    ),
                  ),
                ],
              ),
            if (_offset > 0)
              TextButton(
                onPressed: () => _open(_offset - 50),
                child: const Text('Página anterior'),
              ),
            if (votes.length == 50)
              TextButton(
                onPressed: () => _open(_offset + 50),
                child: const Text('Próxima página'),
              ),
          ],
        );
      },
    ),
  );
}
