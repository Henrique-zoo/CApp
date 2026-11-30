/// Navegação da área autenticada entre o início do aplicativo e a conta.
///
/// A camada app possui o rodapé porque ele conecta áreas do aplicativo. A página
/// de conta continua no módulo de identidade, recebendo somente a fotografia da
/// sessão e o callback de saída. Nenhum SDK ou caso de uso é criado aqui.
///
/// Cada entrada na área pronta começa em Início. Trocar de aba não autentica,
/// renova ou encerra a sessão; atualizações da mesma conta preservam a seleção.
/// O SessionGate descarta toda a navegação quando o destino ou a identidade muda.
/// A ausência de grupo ou curso confirmado mantém o aviso de acesso limitado
/// visível tanto no início quanto na conta, sem bloquear a entrada.
/// O espaço inicial está disponível para as funcionalidades principais, sem
/// apresentar automaticamente os dados pessoais da conta.
/// Com a configuração do apadrinhamento disponível, uma aba própria fica entre
/// Início e Conta; sem ela, o rodapé mantém apenas Início e Conta.
/// O rodapé mostra somente ícones; os rótulos identificam os destinos para
/// leitores de tela e dicas de acessibilidade.
library;

import 'package:flutter/material.dart';

import '../modules/identity/identity.dart';
import '../modules/identity/identity_widgets.dart';

/// Compõe o rodapé global e a apresentação da conta autenticada.
class MainPage extends StatefulWidget {
  const MainPage({
    super.key,
    required this.state,
    required this.onSignOut,
    this.electionHome,
    this.mentorshipHome,
  });

  /// Fotografia do ramo pronto; a identidade da subárvore pertence ao gate.
  final SessionSignedIn state;

  /// Eleição apresentada na aba Início da sessão atual.
  final Widget? electionHome;

  /// Configuração do apadrinhamento; quando presente, acrescenta a aba
  /// Apadrinhamento ao rodapé. A permissão é decidida pelo servidor.
  final Widget? mentorshipHome;

  /// Executa o modo confirmado na Conta, com tratamento de falhas na composição.
  final Future<void> Function(AccountSignOutMode mode) onSignOut;

  @override
  State<MainPage> createState() => _MainPageState();
}

class _MainPageState extends State<MainPage> {
  int _selectedIndex = 0;

  bool get _hasMentorship => widget.mentorshipHome != null;

  /// Aba da Conta: sempre a última.
  int get _accountIndex => _hasMentorship ? 2 : 1;

  String get _title => switch (_selectedIndex) {
    0 => 'CApp',
    1 when _hasMentorship => 'Apadrinhamento',
    _ => 'Conta',
  };

  Widget get _body {
    if (_selectedIndex == 0) {
      return widget.electionHome ?? const SizedBox.expand();
    }
    if (_selectedIndex == _accountIndex) {
      return AccountPage(state: widget.state, onSignOut: widget.onSignOut);
    }
    return widget.mentorshipHome!;
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: Text(_title)),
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
        Expanded(child: _body),
      ],
    ),
    bottomNavigationBar: NavigationBar(
      labelBehavior: NavigationDestinationLabelBehavior.alwaysHide,
      selectedIndex: _selectedIndex,
      onDestinationSelected: widget.state.isBusy
          ? null
          : (index) => setState(() => _selectedIndex = index),
      destinations: [
        const NavigationDestination(
          icon: Icon(Icons.home_outlined),
          selectedIcon: Icon(Icons.home),
          label: 'Início',
        ),
        if (_hasMentorship)
          const NavigationDestination(
            icon: Icon(Icons.group_outlined),
            selectedIcon: Icon(Icons.group),
            label: 'Apadrinhamento',
          ),
        const NavigationDestination(
          icon: Icon(Icons.person_outline),
          selectedIcon: Icon(Icons.person),
          label: 'Conta',
        ),
      ],
    ),
  );
}
