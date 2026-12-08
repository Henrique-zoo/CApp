/// Navegação da área autenticada com e sem um Centro Acadêmico ativo.
///
/// Com contexto, as abas recebem o conteúdo do CA da sessão. Antes da seleção,
/// o rodapé reúne Início, Conta e as ações de criação fornecidas pela composição.
library;

import 'package:flutter/material.dart';

import '../modules/identity/identity.dart';
import '../modules/identity/identity_widgets.dart';
import 'capp_mark.dart';
import 'theme.dart';

/// Compõe o rodapé global e as áreas disponíveis para a conta autenticada.
class MainPage extends StatefulWidget {
  const MainPage({
    super.key,
    required this.state,
    required this.onSignOut,
    this.internalEmail,
    this.sessionController,
    this.home,
    this.newsHome,
    this.academicCenterHome,
    this.eventsHomeBuilder,
    this.academicCenterAction,
    this.hasActiveAcademicCenter = true,
    this.onCreateAcademicCenter,
    this.onCreateNews,
  });

  /// Fotografia do ramo pronto; a identidade da subárvore pertence ao gate.
  final SessionSignedIn state;

  /// E-mail usado na entrada por senha, quando o Firebase possui o vínculo.
  final String? internalEmail;

  final SessionController? sessionController;

  /// Atividades do CA selecionado ou orientação para selecioná-lo.
  final Widget? home;

  /// Mural de notícias publicadas do CA ativo.
  final Widget? newsHome;

  /// Informações e serviços do CA ativo.
  final Widget? academicCenterHome;

  /// Agenda de eventos publicados do Centro Acadêmico ativo.
  final Widget Function(BuildContext, SessionSignedIn)? eventsHomeBuilder;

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
  news('Notícias', 'Notícias', Icons.article_outlined, Icons.article_rounded),
  academicCenter('CA', 'CA', Icons.apartment_outlined, Icons.apartment_rounded),
  events('Eventos', 'Eventos', Icons.event_outlined, Icons.event_rounded),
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
  void didUpdateWidget(covariant MainPage oldWidget) {
    super.didUpdateWidget(oldWidget);

    if (!widget.hasActiveAcademicCenter && _selected != _Destination.account) {
      _selected = _Destination.home;
    }
  }

  @override
  Widget build(BuildContext context) {
    const empty = SizedBox.expand();
    final current = _selected;
    final colors = Theme.of(context).colorScheme;
    return Scaffold(
      appBar: AppBar(
        title: current == _Destination.home
            ? Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  const CappMark(),
                  const SizedBox(width: 8),
                  Flexible(
                    child: Text(
                      current.title,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: 25,
                        fontWeight: FontWeight.w800,
                        color: colors.primary,
                      ),
                    ),
                  ),
                ],
              )
            : Text(current.title),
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
              _Destination.home => widget.home ?? empty,
              _Destination.news => widget.newsHome ?? empty,
              _Destination.academicCenter => widget.academicCenterHome ?? empty,
              _Destination.events => Builder(
                builder: (tabContext) =>
                    widget.eventsHomeBuilder?.call(tabContext, widget.state) ??
                    empty,
              ),
              _Destination.account => AccountPage(
                state: widget.state,
                onSignOut: widget.onSignOut,
                internalEmail: widget.internalEmail,
                controller: widget.sessionController,
              ),
            },
          ),
        ],
      ),
      floatingActionButtonLocation: FloatingActionButtonLocation.centerDocked,
      floatingActionButton: widget.hasActiveAcademicCenter
          ? null
          : _createButton(),
      bottomNavigationBar: !widget.hasActiveAcademicCenter
          ? _unscopedNavigation(context, current)
          : _navigation(context, current),
    );
  }

  Widget _navigation(BuildContext context, _Destination current) {
    const destinations = _Destination.values;
    final colors = Theme.of(context).colorScheme;
    final compact =
        MediaQuery.sizeOf(context).width < 360 ||
        MediaQuery.textScalerOf(context).scale(11) > 15;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: colors.surfaceContainerLowest,
        border: Border(top: BorderSide(color: colors.outlineVariant)),
      ),
      child: Padding(
        padding: const EdgeInsets.only(top: 1),
        child: Center(
          heightFactor: 1,
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 560),
            child: NavigationBar(
              height: 68,
              animationDuration: const Duration(milliseconds: 240),
              labelBehavior: compact
                  ? NavigationDestinationLabelBehavior.onlyShowSelected
                  : NavigationDestinationLabelBehavior.alwaysShow,
              selectedIndex: destinations.indexOf(current),
              onDestinationSelected: widget.state.isBusy
                  ? null
                  : (index) => setState(() => _selected = destinations[index]),
              destinations: [
                for (final destination in destinations)
                  NavigationDestination(
                    icon: _destinationIcon(context, destination),
                    selectedIcon: _destinationIcon(
                      context,
                      destination,
                      selected: true,
                    ),
                    label: destination.label,
                    enabled: !widget.state.isBusy,
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _destinationIcon(
    BuildContext context,
    _Destination destination, {
    bool selected = false,
  }) {
    final icon = selected ? destination.selectedIcon : destination.icon;
    if (destination != _Destination.account) return Icon(icon);
    final colors = Theme.of(context).colorScheme;
    return Container(
      width: 26,
      height: 26,
      decoration: BoxDecoration(
        shape: BoxShape.circle,
        border: Border.all(color: selected ? colors.primary : colors.outline),
      ),
      child: Icon(icon, size: 18),
    );
  }

  Widget _createButton() => FloatingActionButton(
    tooltip: 'Criar',
    shape: const CircleBorder(),
    backgroundColor: cappOrange,
    foregroundColor: const Color(0xFF211008),
    onPressed: widget.state.isBusy ? null : _chooseCreation,
    child: const Icon(Icons.add_rounded, size: 30),
  );

  Widget _unscopedNavigation(BuildContext context, _Destination current) {
    final colors = Theme.of(context).colorScheme;

    Widget tabIcon(_Destination destination, {bool selected = false}) => Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        _destinationIcon(context, destination, selected: selected),
        const SizedBox(height: 3),
        ExcludeSemantics(
          child: Text(
            destination.label,
            style: Theme.of(context).textTheme.labelSmall?.copyWith(
              fontWeight: selected ? FontWeight.w700 : FontWeight.w500,
              color: selected ? colors.primary : colors.onSurfaceVariant,
            ),
          ),
        ),
      ],
    );

    Widget tab(_Destination destination) => Expanded(
      child: IconButton(
        tooltip: destination.label,
        isSelected: current == destination,
        icon: tabIcon(destination),
        selectedIcon: tabIcon(destination, selected: true),
        onPressed: widget.state.isBusy
            ? null
            : () => setState(() => _selected = destination),
      ),
    );

    return BottomAppBar(
      color: colors.surfaceContainerLowest,
      surfaceTintColor: Colors.transparent,
      shape: const CircularNotchedRectangle(),
      notchMargin: 8,
      height: 68,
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
