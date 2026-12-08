/// Atividades em andamento na aba Início do Centro Acadêmico selecionado.
///
/// As consultas são independentes. A composição fornece as operações de
/// cada módulo e as rotas que abrem a eleição ou a inscrição no programa.
library;

import 'package:flutter/material.dart';

import '../modules/elections/elections.dart';
import '../modules/mentorship/mentorship.dart';
import 'capp_mark.dart';
import 'theme.dart';

/// Reúne votações abertas e programas que aceitam inscrições no CA ativo.
class AcademicCenterHome extends StatefulWidget {
  const AcademicCenterHome({
    super.key,
    required this.loadElections,
    required this.openElection,
    this.centerName,
    this.loadPrograms,
    this.openMentorship,
  });

  final String? centerName;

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
        final cards = [
          for (final election in openElections)
            _ActivityCard(
              icon: Icons.how_to_vote_outlined,
              title: 'Votação em andamento',
              description:
                  'Até ${dates.formatCompactDate(election.endsAt.toLocal())}',
              onTap: () => widget.openElection(context, election),
            ),
          if (openPrograms.isNotEmpty)
            _ActivityCard(
              icon: Icons.groups_2_outlined,
              title: 'Inscrições de apadrinhamento abertas',
              description: openPrograms
                  .map((program) => program.name)
                  .join(', '),
              onTap: widget.openMentorship == null
                  ? null
                  : () => widget.openMentorship!(context),
              warm: true,
            ),
        ];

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
            padding: const EdgeInsets.fromLTRB(16, 12, 16, 24),
            children: [
              if (widget.centerName case final name?) _CenterHeader(name),
              const SizedBox(height: 20),
              Text(
                'Em andamento',
                style: Theme.of(context).textTheme.titleLarge
                    ?.copyWith(fontWeight: FontWeight.w700),
              ),
              const SizedBox(height: 12),
              if (loading) const LinearProgressIndicator(minHeight: 3),
              if (cards.isNotEmpty)
                LayoutBuilder(
                  builder: (context, constraints) {
                    final columns =
                        constraints.maxWidth >= 490 &&
                            MediaQuery.textScalerOf(context).scale(16) <= 20
                        ? 2
                        : 1;
                    return Wrap(
                      spacing: 12,
                      runSpacing: 12,
                      children: [
                        for (final card in cards)
                          SizedBox(
                            width:
                                (constraints.maxWidth - 12 * (columns - 1)) /
                                columns,
                            child: card,
                          ),
                      ],
                    );
                  },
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
                const _ActivityCard(
                  icon: Icons.inbox_outlined,
                  title: 'Nenhuma atividade em andamento neste CA.',
                ),
            ],
          ),
        );
      },
    ),
  );
}

class _CenterHeader extends StatelessWidget {
  const _CenterHeader(this.name);

  final String name;

  @override
  Widget build(BuildContext context) {
    return ClipRRect(
      borderRadius: BorderRadius.circular(26),
      child: Stack(
        children: [
          Positioned.fill(
            child: DecoratedBox(
              decoration: const BoxDecoration(
                gradient: LinearGradient(
                  colors: [Color(0xFF33164C), cappPurple],
                ),
              ),
            ),
          ),
          PositionedDirectional(
            end: -25,
            bottom: -28,
            child: Opacity(
              opacity: .23,
              child: CappMark(size: 138, ringColor: Colors.white),
            ),
          ),
          Padding(
            padding: const EdgeInsetsDirectional.fromSTEB(20, 28, 75, 28),
            child: Text(
              name,
              style: Theme.of(context).textTheme.headlineSmall
                  ?.copyWith(color: Colors.white, fontWeight: FontWeight.w800),
            ),
          ),
        ],
      ),
    );
  }
}

class _ActivityCard extends StatelessWidget {
  const _ActivityCard({
    required this.icon,
    required this.title,
    this.description,
    this.onTap,
    this.warm = false,
  });

  final IconData icon;
  final String title;
  final String? description;
  final VoidCallback? onTap;
  final bool warm;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    return Card(
      margin: EdgeInsets.zero,
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Row(
            children: [
              DecoratedBox(
                decoration: BoxDecoration(
                  borderRadius: BorderRadius.circular(14),
                  color: warm
                      ? colors.secondaryContainer
                      : colors.primaryContainer,
                ),
                child: Padding(
                  padding: const EdgeInsets.all(10),
                  child: Icon(
                    icon,
                    color: warm
                        ? colors.onSecondaryContainer
                        : colors.onPrimaryContainer,
                  ),
                ),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      title,
                      style: theme.textTheme.titleMedium?.copyWith(
                        fontWeight: FontWeight.w700,
                      ),
                    ),
                    if (description case final value?) ...[
                      const SizedBox(height: 4),
                      Text(
                        value,
                        style: theme.textTheme.bodyMedium?.copyWith(
                          color: colors.onSurfaceVariant,
                        ),
                      ),
                    ],
                  ],
                ),
              ),
              if (onTap != null) ...[
                const SizedBox(width: 8),
                Icon(
                  Icons.arrow_forward_rounded,
                  size: 18,
                  color: colors.primary,
                ),
              ],
            ],
          ),
        ),
      ),
    );
  }
}

class NoAcademicCenterHome extends StatelessWidget {
  const NoAcademicCenterHome({super.key});

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 16, 16, 24),
      children: [
        Card(
          margin: EdgeInsets.zero,
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: Column(
              children: [
                CircleAvatar(
                  radius: 42,
                  backgroundColor: theme.colorScheme.primaryContainer,
                  child: const CappMark(size: 55),
                ),
                const SizedBox(height: 20),
                Text(
                  'Seu Centro Acadêmico',
                  textAlign: TextAlign.center,
                  style: theme.textTheme.headlineSmall?.copyWith(
                    fontWeight: FontWeight.w800,
                  ),
                ),
                const SizedBox(height: 8),
                Text(
                  'Use Escolher CA para abrir o mural, a agenda e os serviços do seu centro.',
                  textAlign: TextAlign.center,
                  style: theme.textTheme.bodyLarge?.copyWith(
                    color: theme.colorScheme.onSurfaceVariant,
                  ),
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }
}
