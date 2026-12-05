/// Composição da navegação por eleições do Centro Acadêmico selecionado.
///
/// A lista envia o UUID do CA. Ao abrir uma eleição, a votação, a auditoria e
/// as ações de autoridade recebem o UUID específico encontrado no catálogo.
library;

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../modules/elections/elections.dart';
import '../modules/elections/elections_widgets.dart';
import 'app_dependencies.dart';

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

/// Lista as eleições do contexto acadêmico atual.
class ElectionWorkspace extends StatefulWidget {
  const ElectionWorkspace({
    super.key,
    required this.dependencies,
    required this.academicCenterId,
    required this.configuredElectionId,
    required this.configuredManifestHash,
  });

  final AppDependencies dependencies;
  final UuidValue academicCenterId;
  final String configuredElectionId;
  final String configuredManifestHash;

  @override
  State<ElectionWorkspace> createState() => _ElectionWorkspaceState();
}

class _ElectionWorkspaceState extends State<ElectionWorkspace> {
  late Future<List<ElectionSummary>> _elections = widget.dependencies
      .electionsFor(widget.academicCenterId);

  void _reload() => setState(() {
    _elections = widget.dependencies.electionsFor(widget.academicCenterId);
  });

  @override
  Widget build(BuildContext context) => FutureBuilder<List<ElectionSummary>>(
    future: _elections,
    builder: (context, snapshot) {
      if (snapshot.connectionState != ConnectionState.done) {
        return const Center(child: CircularProgressIndicator());
      }
      if (snapshot.hasError) {
        return Center(
          child: TextButton(
            onPressed: _reload,
            child: const Text('Tentar carregar eleições novamente'),
          ),
        );
      }
      final elections = snapshot.requireData;
      if (elections.isEmpty) {
        return const Center(
          child: Text('Nenhuma eleição disponível neste CA.'),
        );
      }

      final dates = MaterialLocalizations.of(context);
      return ListView(
        padding: const EdgeInsets.all(16),
        children: [
          for (final election in elections)
            ListTile(
              title: Text(switch (election.status) {
                'preparing' => 'Eleição em preparação',
                'closed' => 'Eleição encerrada',
                'cancelled' => 'Eleição cancelada',
                _ => 'Eleição',
              }),
              subtitle: Text(
                '${dates.formatShortDate(election.startsAt.toLocal())} – '
                '${dates.formatShortDate(election.endsAt.toLocal())}',
              ),
              trailing: const Icon(Icons.chevron_right),
              onTap: () => openElection(
                context,
                dependencies: widget.dependencies,
                election: election,
                configuredElectionId: widget.configuredElectionId,
                configuredManifestHash: widget.configuredManifestHash,
              ),
            ),
        ],
      );
    },
  );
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
