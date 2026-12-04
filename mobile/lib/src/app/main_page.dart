/// Navegação da área autenticada com e sem um Centro Acadêmico ativo.
///
/// Com contexto, as abas recebem o conteúdo do CA da sessão. Antes da seleção,
/// o rodapé reúne Início, Conta e as ações de criação fornecidas pela composição.
library;

import 'package:flutter/material.dart';

import '../modules/identity/identity.dart';
import '../modules/identity/identity_widgets.dart';

/// Compõe o rodapé global e as áreas disponíveis para a conta autenticada.
class MainPage extends StatefulWidget {
  const MainPage({
    super.key,
    required this.state,
    required this.onSignOut,
    this.internalEmail,
    this.electionHome,
    this.eventsHomeBuilder,
    this.demandsHomeBuilder,
    this.materialsHome,
    this.faqHome,
    this.mentorshipHome,
    this.academicCenterAction,
    this.hasActiveAcademicCenter = true,
    this.onCreateAcademicCenter,
    this.onCreateNews,
  });

  /// Fotografia do ramo pronto; a identidade da subárvore pertence ao gate.
  final SessionSignedIn state;

  /// E-mail usado na entrada por senha, quando o Firebase possui o vínculo.
  final String? internalEmail;

  /// Eleição apresentada na aba Início da sessão atual.
  final Widget? electionHome;

  /// Agenda de eventos publicados do Centro Acadêmico ativo.
  final Widget Function(BuildContext, SessionSignedIn)? eventsHomeBuilder;

  /// Área de materiais disponível para a sessão estudantil.
  final Widget? materialsHome;

  /// Consulta e acompanhamento dos fóruns de demandas na aba Demandas.
  final Widget Function(BuildContext, SessionSignedIn)? demandsHomeBuilder;

  /// Consulta e gestão do FAQ na aba FAQ.
  final Widget? faqHome;

  /// Aba do programa de apadrinhamento quando configurada para o contexto.
  final Widget? mentorshipHome;

  /// Ação global de seleção do Centro Acadêmico ativo.
  final Widget? academicCenterAction;

  /// Determina se as abas com conteúdo de CA podem ocupar o rodapé.
  final bool hasActiveAcademicCenter;

  /// Abre o cadastro de CA sem depender de uma seleção prévia.
  final Future<void> Function()? onCreateAcademicCenter;

  /// Abre a criação de notícia com seleção do CA de destino.
  final Future<void> Function()? onCreateNews;

  /// Executa o modo confirmado na Conta, com tratamento de falhas na composição.
  final Future<void> Function(AccountSignOutMode mode) onSignOut;

  @override
  State<MainPage> createState() => _MainPageState();
}

enum _Destination {
  home('CApp', 'Início', Icons.home_outlined, Icons.home),
  events('Eventos', 'Eventos', Icons.event_outlined, Icons.event),
  materials('Materiais', 'Materiais', Icons.school_outlined, Icons.school),
  demands('Demandas', 'Demandas', Icons.forum_outlined, Icons.forum),
  faq('FAQ', 'FAQ', Icons.help_outline, Icons.help),
  mentorship(
    'Apadrinhamento',
    'Apadrinhamento',
    Icons.group_outlined,
    Icons.group,
  ),
  account('Conta', 'Conta', Icons.person_outline, Icons.person);

  const _Destination(this.title, this.label, this.icon, this.selectedIcon);

  final String title;
  final String label;
  final IconData icon;
  final IconData selectedIcon;
}

enum _Creation { academicCenter, news }

class _MainPageState extends State<MainPage> {
  _Destination _selected = _Destination.home;

  @override
  Widget build(BuildContext context) {
    final destinations = [
      _Destination.home,
      if (widget.hasActiveAcademicCenter) ...[
        if (widget.eventsHomeBuilder != null) _Destination.events,
        if (widget.materialsHome != null) _Destination.materials,
        if (widget.demandsHomeBuilder != null) _Destination.demands,
        if (widget.faqHome != null) _Destination.faq,
        if (widget.mentorshipHome != null) _Destination.mentorship,
      ],
      _Destination.account,
    ];

    final current = destinations.contains(_selected)
        ? _selected
        : _Destination.home;
    return Scaffold(
      appBar: AppBar(
        title: Text(current.title),
        actions: [?widget.academicCenterAction],
      ),
      body: Column(
        children: [
          if (widget.state.verification!.profile.affiliation
              is NonStudentAffiliation)
            const SafeArea(
              bottom: false,
              child: Padding(
                padding: EdgeInsets.fromLTRB(16, 16, 16, 0),
                child: LimitedStudentAccessNotice(),
              ),
            ),
          Expanded(
            child: switch (current) {
              _Destination.home =>
                widget.electionHome ?? const SizedBox.expand(),
              _Destination.events => Builder(
                builder: (tabContext) =>
                    widget.eventsHomeBuilder!(tabContext, widget.state),
              ),
              _Destination.materials => widget.materialsHome!,
              _Destination.demands => Builder(
                builder: (tabContext) =>
                    widget.demandsHomeBuilder!(tabContext, widget.state),
              ),
              _Destination.faq => widget.faqHome!,
              _Destination.mentorship => widget.mentorshipHome!,
              _Destination.account => AccountPage(
                state: widget.state,
                onSignOut: widget.onSignOut,
                internalEmail: widget.internalEmail,
              ),
            },
          ),
        ],
      ),
      floatingActionButtonLocation: FloatingActionButtonLocation.centerDocked,
      floatingActionButton: widget.hasActiveAcademicCenter
          ? null
          : _createButton(context),
      bottomNavigationBar: !widget.hasActiveAcademicCenter
          ? _unscopedNavigation(context, current)
          : NavigationBar(
              labelBehavior: NavigationDestinationLabelBehavior.alwaysHide,
              selectedIndex: destinations.indexOf(current),
              onDestinationSelected: widget.state.isBusy
                  ? null
                  : (index) => setState(() => _selected = destinations[index]),
              destinations: [
                for (final destination in destinations)
                  NavigationDestination(
                    icon: Icon(destination.icon),
                    selectedIcon: Icon(destination.selectedIcon),
                    label: destination.label,
                  ),
              ],
            ),
    );
  }

  Widget _createButton(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return FloatingActionButton(
      tooltip: 'Criar',
      shape: const CircleBorder(),
      backgroundColor: colors.primary,
      foregroundColor: colors.onPrimary,
      onPressed: widget.state.isBusy ? null : _chooseCreation,
      child: const Icon(Icons.add_rounded, size: 30),
    );
  }

  Widget _unscopedNavigation(BuildContext context, _Destination current) {
    final colors = Theme.of(context).colorScheme;

    Widget tab(_Destination destination) => Expanded(
      child: IconButton(
        tooltip: destination.label,
        isSelected: current == destination,
        icon: Icon(destination.icon),
        selectedIcon: Icon(destination.selectedIcon),
        onPressed: widget.state.isBusy
            ? null
            : () => setState(() => _selected = destination),
      ),
    );

    return BottomAppBar(
      color: colors.surfaceContainerLow,
      surfaceTintColor: Colors.transparent,
      shape: const CircularNotchedRectangle(),
      notchMargin: 8,
      height: 64,
      padding: EdgeInsets.zero,
      child: Row(
        children: [
          tab(_Destination.home),
          const SizedBox(width: 76),
          tab(_Destination.account),
        ],
      ),
    );
  }

  Future<void> _chooseCreation() async {
    final selection = await showModalBottomSheet<_Creation>(
      context: context,
      showDragHandle: true,
      useSafeArea: true,
      builder: (sheetContext) => SafeArea(
        top: false,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            ListTile(
              leading: const Icon(Icons.apartment_outlined),
              title: const Text('Criar CA'),
              subtitle: widget.onCreateAcademicCenter == null
                  ? const Text(
                      'Disponível para estudantes com vínculo confirmado',
                    )
                  : null,
              onTap: widget.onCreateAcademicCenter == null
                  ? null
                  : () => Navigator.pop(sheetContext, _Creation.academicCenter),
            ),
            ListTile(
              leading: const Icon(Icons.article_outlined),
              title: const Text('Criar notícia'),
              onTap: widget.onCreateNews == null
                  ? null
                  : () => Navigator.pop(sheetContext, _Creation.news),
            ),
          ],
        ),
      ),
    );
    if (!mounted || widget.state.isBusy) return;

    switch (selection) {
      case _Creation.academicCenter:
        await widget.onCreateAcademicCenter?.call();
      case _Creation.news:
        await widget.onCreateNews?.call();
      case null:
        return;
    }
  }
}
