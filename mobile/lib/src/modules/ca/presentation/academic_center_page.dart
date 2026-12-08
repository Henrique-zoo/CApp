/// Página que reúne a gestão e os serviços do Centro Acadêmico selecionado.
///
/// A composição fornece a consulta de mandato e as entradas de cada serviço.
/// As abas exibem os serviços no contexto do CA e da sessão atual.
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
    this.courses = const [],
    this.mandateHistory,
    this.mandateManagement,
    this.studentPolls,
    this.finances,
    this.materials,
    this.faq,
    this.demands,
    this.elections,
    this.mentorship,
  });

  /// Nome oficial e sigla do CA já selecionado no cabeçalho.
  final String? name;
  final String? acronym;

  /// Cursos representados pelo CA, conforme o catálogo da instituição.
  final List<String> courses;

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

  Widget _identity(BuildContext context) {
    final theme = Theme.of(context);
    final mandate = _mandate;
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 16, 20, 12),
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
          if (widget.name case final name?)
            Text(name, style: theme.textTheme.headlineSmall),
          if (widget.courses.isNotEmpty)
            Text(widget.courses.join(' · '), style: theme.textTheme.bodyMedium),
          if (mandate != null)
            FutureBuilder(
              future: mandate,
              builder: (context, snapshot) {
                if (snapshot.connectionState != ConnectionState.done) {
                  return const Padding(
                    padding: EdgeInsets.symmetric(vertical: 8),
                    child: LinearProgressIndicator(),
                  );
                }
                if (snapshot.hasError) {
                  return TextButton.icon(
                    onPressed: () =>
                        setState(() => _mandate = widget.loadMandate?.call()),
                    icon: const Icon(Icons.refresh),
                    label: const Text('Tentar carregar a gestão novamente'),
                  );
                }
                final current = snapshot.data;
                if (current == null) {
                  return const Text('Nenhum mandato vigente registrado.');
                }

                final dates = MaterialLocalizations.of(context);
                final start = dates.formatCompactDate(current.startDate);
                final end = dates.formatCompactDate(current.endDate);
                return Padding(
                  padding: const EdgeInsets.only(top: 8),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        current.title ?? 'Gestão atual',
                        style: theme.textTheme.titleSmall,
                      ),
                      Text('$start – $end'),
                    ],
                  ),
                );
              },
            ),
        ],
      ),
    );
  }

  Widget _management(BuildContext context) => ListView(
    key: const PageStorageKey('academic-center-management'),
    children: [
      if (_mandate case final mandate?)
        FutureBuilder(
          future: mandate,
          builder: (context, snapshot) => Column(
            children: [
              for (final member in snapshot.data?.members ?? [])
                ListTile(
                  leading: const Icon(Icons.person_outline),
                  title: Text(member.name),
                  subtitle: Text(member.role),
                ),
            ],
          ),
        ),
      if (widget.mandateHistory case final history?)
        _link('Histórico de gestões', Icons.history, history),
      if (widget.mandateManagement case final management?)
        _link(
          'Gestão e integrantes',
          Icons.groups_outlined,
          management,
          reloadMandate: true,
        ),
    ],
  );

  @override
  Widget build(BuildContext context) {
    final tabs = <({String label, IconData icon, WidgetBuilder build})>[
      (label: 'Gestão', icon: Icons.groups_outlined, build: _management),
      if (widget.elections case final elections?)
        (label: 'Eleições', icon: Icons.how_to_vote_outlined, build: elections),
      if (widget.mentorship case final mentorship?)
        (
          label: 'Apadrinhamento',
          icon: Icons.group_outlined,
          build: mentorship,
        ),
      if (widget.studentPolls case final polls?)
        (label: 'Consultas', icon: Icons.poll_outlined, build: polls),
      if (widget.finances case final finances?)
        (
          label: 'Prestação de contas',
          icon: Icons.receipt_long_outlined,
          build: finances,
        ),
      if (widget.materials case final materials?)
        (label: 'Materiais', icon: Icons.school_outlined, build: materials),
      if (widget.faq case final faq?)
        (label: 'FAQ', icon: Icons.help_outline, build: faq),
      if (widget.demands case final demands?)
        (label: 'Demandas', icon: Icons.forum_outlined, build: demands),
    ];

    return DefaultTabController(
      key: ValueKey(tabs.map((tab) => tab.label).join('/')),
      length: tabs.length,
      child: NestedScrollView(
        headerSliverBuilder: (context, _) => [
          SliverToBoxAdapter(child: _identity(context)),
          SliverAppBar(
            primary: false,
            pinned: true,
            toolbarHeight: 0,
            bottom: TabBar(
              isScrollable: true,
              tabAlignment: TabAlignment.start,
              tabs: [
                for (final tab in tabs)
                  Tab(
                    child: Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Icon(tab.icon, size: 18),
                        const SizedBox(width: 6),
                        Text(tab.label),
                      ],
                    ),
                  ),
              ],
            ),
          ),
        ],
        body: TabBarView(
          children: [
            for (final tab in tabs)
              Builder(key: ValueKey(tab.label), builder: tab.build),
          ],
        ),
      ),
    );
  }
}
