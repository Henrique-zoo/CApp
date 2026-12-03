/// Navegação da área autenticada entre Início, Eventos, Materiais, Demandas, FAQ,
/// Apadrinhamento e Conta.
///
/// Com a configuração do apadrinhamento disponível, uma aba própria fica antes
/// de Conta; sem ela, o rodapé não a apresenta.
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
    this.eventsHome,
    this.materialsHome,
    this.demandsHome,
    this.faqHome,
    this.mentorshipHome,
  });

  /// Fotografia do ramo pronto; a identidade da subárvore pertence ao gate.
  final SessionSignedIn state;

  /// E-mail obtido da credencial interna da sessão atual.
  final String? internalEmail;

  /// Eleição apresentada na aba Início da sessão atual.
  final Widget? electionHome;

  /// Agenda de eventos publicados do Centro Acadêmico ativo.
  final Widget? eventsHome;

  /// Área de materiais disponível para a sessão estudantil.
  final Widget? materialsHome;

  /// Consulta e acompanhamento dos fóruns de demandas na aba Demandas.
  final Widget? demandsHome;

  /// Consulta e gestão do FAQ na aba FAQ.
  final Widget? faqHome;

  /// Configuração do apadrinhamento; quando presente, acrescenta a aba
  /// Apadrinhamento ao rodapé. A permissão é decidida pelo servidor.
  final Widget? mentorshipHome;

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

class _MainPageState extends State<MainPage> {
  _Destination _selected = _Destination.home;

  @override
  Widget build(BuildContext context) {
    final destinations = [
      _Destination.home,
      if (widget.eventsHome != null) _Destination.events,
      if (widget.materialsHome != null) _Destination.materials,
      if (widget.demandsHome != null) _Destination.demands,
      if (widget.faqHome != null) _Destination.faq,
      if (widget.mentorshipHome != null) _Destination.mentorship,
      _Destination.account,
    ];
    final current = destinations.contains(_selected)
        ? _selected
        : _Destination.home;
    return Scaffold(
      appBar: AppBar(title: Text(current.title)),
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
              _Destination.events => widget.eventsHome!,
              _Destination.materials => widget.materialsHome!,
              _Destination.demands => widget.demandsHome!,
              _Destination.faq => widget.faqHome!,
              _Destination.mentorship => widget.mentorshipHome!,
              _Destination.account => AccountPage(
                state: widget.state,
                internalEmail: widget.internalEmail,
                onSignOut: widget.onSignOut,
              ),
            },
          ),
        ],
      ),
      bottomNavigationBar: NavigationBar(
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
}
