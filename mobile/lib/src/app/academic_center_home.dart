/// Atividades em andamento na aba Início do Centro Acadêmico selecionado.
///
/// As consultas são independentes. A composição fornece as operações de
/// cada módulo e as rotas que abrem a eleição ou a inscrição no programa.
library;

import 'package:flutter/material.dart';

import '../modules/elections/elections.dart';
import '../modules/mentorship/mentorship.dart';

/// Reúne votações abertas e programas que aceitam inscrições no CA ativo.
class AcademicCenterHome extends StatefulWidget {
  const AcademicCenterHome({
    super.key,
    required this.loadElections,
    required this.openElection,
    this.loadPrograms,
    this.openMentorship,
  });

  /// Recupera as eleições associadas ao CA. As encerradas ficam no catálogo.
  final Future<List<ElectionSummary>> Function() loadElections;

  /// Abre a eleição selecionada com a navegação da sessão atual.
  final void Function(BuildContext, ElectionSummary) openElection;

  /// Consulta os programas abertos para a conta estudantil, quando disponível.
  final Future<List<OpenProgram>> Function()? loadPrograms;

  /// Abre a inscrição nos programas do CA ativo.
  final void Function(BuildContext)? openMentorship;

  @override
  State<AcademicCenterHome> createState() => _AcademicCenterHomeState();
}

class _AcademicCenterHomeState extends State<AcademicCenterHome> {
  late Future<List<ElectionSummary>> _elections = widget.loadElections();
  late Future<List<OpenProgram>>? _programs = widget.loadPrograms?.call();

  @override
  Widget build(BuildContext context) => FutureBuilder(
    future: _elections,
    builder: (context, elections) => FutureBuilder(
      future: _programs,
      builder: (context, programs) {
        final now = DateTime.now();
        final openElections = (elections.data ?? []).where(
          (election) =>
              election.status == 'published' &&
              !now.isBefore(election.startsAt) &&
              now.isBefore(election.endsAt),
        );
        final openPrograms = programs.data ?? [];
        final dates = MaterialLocalizations.of(context);
        final loading =
            elections.connectionState == ConnectionState.waiting ||
            programs.connectionState == ConnectionState.waiting;

        return RefreshIndicator(
          onRefresh: () async {
            final elections = widget.loadElections();
            final programs = widget.loadPrograms?.call();
            setState(() {
              _elections = elections;
              _programs = programs;
            });
            await Future.wait([
              elections.then<void>((_) {}, onError: (Object _) {}),
              if (programs != null)
                programs.then<void>((_) {}, onError: (Object _) {}),
            ]);
          },
          child: ListView(
            physics: const AlwaysScrollableScrollPhysics(),
            padding: const EdgeInsets.all(16),
            children: [
              if (loading) const LinearProgressIndicator(),
              for (final election in openElections)
                ListTile(
                  leading: const Icon(Icons.how_to_vote_outlined),
                  title: const Text('Votação em andamento'),
                  subtitle: Text(
                    'Até ${dates.formatShortDate(election.endsAt.toLocal())}',
                  ),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: () => widget.openElection(context, election),
                ),
              if (openPrograms.isNotEmpty)
                ListTile(
                  leading: const Icon(Icons.group_outlined),
                  title: const Text('Inscrições de apadrinhamento abertas'),
                  subtitle: Text(
                    openPrograms.map((program) => program.name).join(', '),
                  ),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: () => widget.openMentorship?.call(context),
                ),
              if (elections.hasError)
                TextButton(
                  onPressed: () => setState(() {
                    _elections = widget.loadElections();
                  }),
                  child: const Text('Tentar carregar eleições novamente'),
                ),
              if (programs.hasError)
                TextButton(
                  onPressed: () => setState(() {
                    _programs = widget.loadPrograms?.call();
                  }),
                  child: const Text('Tentar carregar apadrinhamento novamente'),
                ),
              if (!loading &&
                  !elections.hasError &&
                  !programs.hasError &&
                  openElections.isEmpty &&
                  openPrograms.isEmpty)
                const ListTile(
                  title: Text('Nenhuma atividade em andamento neste CA.'),
                ),
            ],
          ),
        );
      },
    ),
  );
}
