/// Composição da navegação por eleições do Centro Acadêmico selecionado.
///
/// A lista envia o UUID do CA. Ao abrir uma eleição, a votação, a auditoria e
/// as ações de autoridade recebem o UUID específico encontrado no catálogo.
library;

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
    required this.account,
    this.designate,
  });

  final Future<List<ElectionSummary>> Function() loadElections;
  final Future<List<ElectionPreparation>> Function() loadPreparations;
  final Future<List<InitialMember>> Function(String) findMembers;
  final void Function(BuildContext, ElectionSummary) open;
  final Future<void> Function(UuidValue, ElectionSetupDraft) configure;
  final UuidValue? account;

  /// Ação fornecida quando a conta pode designar a comissão deste CA.
  final Future<void> Function(UuidValue election, UuidValue account)? designate;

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
          '${member.nickname} poderá definir o calendário e as chapas desta eleição.',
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
    final account = widget.account;
    if (account == null || !preparation.canConfigure) return;

    final saved = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (_) => ElectionSetupPage(
          commissionAccount: account,
          findMembers: widget.findMembers,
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
  late String _hash = widget.initialHash;

  Future<void> _enterHash() async {
    final hash = await showManifestReferenceDialog(context);
    if (!mounted || hash == null) return;
    if (!RegExp(r'^[0-9a-f]{64}$').hasMatch(hash)) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Informe 64 dígitos hexadecimais minúsculos.'),
        ),
      );
      return;
    }
    setState(() => _hash = hash);
  }

  void _openAuthority() => Navigator.of(context).push<void>(
    MaterialPageRoute(
      builder: (_) => ElectionAuthorityPage(
        session: widget.dependencies.secretVoting.authority(widget.election.id),
        manifestHash: _hash,
      ),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final dependencies = widget.dependencies;
    final election = widget.election.id;
    return Scaffold(
      appBar: AppBar(title: const Text('Eleição')),
      body: !RegExp(r'^[0-9a-f]{64}$').hasMatch(_hash)
          ? Center(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  if (widget.election.status != 'preparing')
                    FilledButton(
                      onPressed: _enterHash,
                      child: const Text('Informar hash do manifesto'),
                    ),
                  TextButton(
                    onPressed: _openAuthority,
                    child: const Text('Autoridades da eleição'),
                  ),
                ],
              ),
            )
          : ElectionHome(
              key: ValueKey(_hash),
              classifyFailure: dependencies.classifyVotingFailure,
              openAuthority: _openAuthority,
              audit: (download, {bundleJson, anchorJson}) =>
                  dependencies.secretVoting.audit(
                    election,
                    trustedManifestHash: _hash,
                    download: download,
                    bundleJson: bundleJson,
                    anchorJson: anchorJson,
                  ),
              inspect: () => dependencies.secretVoting.inspect(
                election,
                trustedManifestHash: _hash,
              ),
              register: () async {
                await dependencies.voterRegistration.register(election);
              },
            ),
    );
  }
}
