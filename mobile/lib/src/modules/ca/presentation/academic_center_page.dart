/// Página que reúne a gestão e os serviços do Centro Acadêmico selecionado.
///
/// A composição fornece a consulta de mandato e as entradas de cada serviço.
/// A página abre essas entradas na navegação da sessão atual.
library;

import 'package:flutter/material.dart';

import '../application/current_mandate.dart';

/// Apresenta o CA, sua gestão atual e os serviços acessíveis à conta.
class AcademicCenterPage extends StatefulWidget {
  const AcademicCenterPage({
    super.key,
    this.name,
    this.acronym,
    this.loadMandate,
    this.mandateHistory,
    this.mandateManagement,
    this.studentPolls,
    this.finances,
    this.materials,
    this.faq,
    this.demands,
    this.elections,
    this.mentorship,
    this.mentorshipConfiguration,
  });

  /// Nome oficial e sigla do CA já selecionado no cabeçalho.
  final String? name;
  final String? acronym;

  /// Consulta a gestão vigente deste CA. Ausência de mandato retorna `null`.
  final Future<CurrentMandate?> Function()? loadMandate;
  final WidgetBuilder? mandateHistory;
  final WidgetBuilder? mandateManagement;
  final WidgetBuilder? studentPolls;
  final WidgetBuilder? finances;

  /// Entradas fornecidas pela composição segundo o CA e a sessão atuais.
  final WidgetBuilder? materials;
  final WidgetBuilder? faq;
  final WidgetBuilder? demands;
  final WidgetBuilder? elections;
  final WidgetBuilder? mentorship;
  final WidgetBuilder? mentorshipConfiguration;

  @override
  State<AcademicCenterPage> createState() => _AcademicCenterPageState();
}

class _AcademicCenterPageState extends State<AcademicCenterPage> {
  late Future<CurrentMandate?>? _mandate = widget.loadMandate?.call();

  Widget _link(
    String title,
    IconData icon,
    WidgetBuilder buildPage, {
    bool reloadMandate = false,
  }) => ListTile(
    leading: Icon(icon),
    title: Text(title),
    trailing: const Icon(Icons.chevron_right),
    onTap: () async {
      // A sessão preserva as preferências de tela ao reabrir cada serviço.
      final storage = PageStorage.of(context);
      await Navigator.of(context).push<void>(
        MaterialPageRoute(
          builder: (context) => Scaffold(
            appBar: AppBar(title: Text(title)),
            body: PageStorage(
              bucket: storage,
              child: Builder(builder: buildPage),
            ),
          ),
        ),
      );
      if (mounted && reloadMandate) {
        setState(() {
          _mandate = widget.loadMandate?.call();
        });
      }
    },
  );

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final mandate = _mandate;

    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 20),
      children: [
        if (widget.name case final name?) ...[
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 12),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                if (widget.acronym case final acronym?)
                  Text(
                    acronym,
                    style: theme.textTheme.labelLarge?.copyWith(
                      color: theme.colorScheme.primary,
                    ),
                  ),
                Text(name, style: theme.textTheme.headlineSmall),
              ],
            ),
          ),
          const SizedBox(height: 20),
        ],
        if (mandate != null) ...[
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 12),
            child: Text('Gestão atual', style: theme.textTheme.titleMedium),
          ),
          FutureBuilder(
            future: mandate,
            builder: (context, snapshot) {
              if (snapshot.connectionState != ConnectionState.done) {
                return const Padding(
                  padding: EdgeInsets.all(12),
                  child: LinearProgressIndicator(),
                );
              }
              if (snapshot.hasError) {
                return ListTile(
                  title: const Text('Não foi possível carregar a gestão.'),
                  trailing: IconButton(
                    onPressed: () => setState(() {
                      _mandate = widget.loadMandate?.call();
                    }),
                    tooltip: 'Tentar novamente',
                    icon: const Icon(Icons.refresh),
                  ),
                );
              }
              final current = snapshot.data;
              if (current == null) {
                return const ListTile(
                  title: Text('Nenhum mandato vigente registrado.'),
                );
              }

              final dates = MaterialLocalizations.of(context);
              final start = dates.formatShortDate(current.startDate);
              final end = dates.formatShortDate(current.endDate);
              return Column(
                children: [
                  ListTile(
                    title: Text(current.title ?? 'Mandato vigente'),
                    subtitle: Text('$start – $end'),
                  ),
                  for (final member in current.members)
                    ListTile(
                      leading: const Icon(Icons.person_outline),
                      title: Text(member.name),
                      subtitle: Text(member.role),
                    ),
                ],
              );
            },
          ),
          const Divider(),
        ],
        if (widget.mandateHistory case final history?)
          _link('Histórico de gestões', Icons.history, history),
        if (widget.mandateManagement case final management?)
          _link(
            'Gestão e integrantes',
            Icons.groups_outlined,
            management,
            reloadMandate: true,
          ),
        if (widget.studentPolls case final polls?)
          _link('Consultas estudantis', Icons.poll_outlined, polls),
        if (widget.finances case final finances?)
          _link('Prestação de contas', Icons.receipt_long_outlined, finances),
        if (widget.materials case final materials?)
          _link('Materiais', Icons.school_outlined, materials),
        if (widget.faq case final faq?) _link('FAQ', Icons.help_outline, faq),
        if (widget.demands case final demands?)
          _link('Demandas', Icons.forum_outlined, demands),
        if (widget.elections case final elections?)
          _link('Eleições', Icons.how_to_vote_outlined, elections),
        if (widget.mentorship case final mentorship?)
          _link('Apadrinhamento', Icons.group_outlined, mentorship),
        if (widget.mentorshipConfiguration case final configuration?)
          _link(
            'Configurar apadrinhamento',
            Icons.settings_outlined,
            configuration,
          ),
      ],
    );
  }
}
