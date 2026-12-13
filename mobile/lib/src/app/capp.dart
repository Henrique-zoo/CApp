/// Composição visual dos destinos de entrada e da área principal.
///
/// Esta biblioteca pertence à camada app porque une a apresentação do módulo
/// de identidade ao tema e à navegação do aplicativo. Ela recebe o controlador
/// pronto; a escolha de SDKs e a construção de adaptadores pertencem à composição.
///
/// ## Fluxo de apresentação
///
/// CApp fornece ao SessionGate os builders de carregamento, entrada, área
/// principal e falha de restauração. O destino vem do estado publicado pelo
/// controlador. Uma conta Firebase conhecida continua na entrada enquanto não
/// houver verificação institucional válida na política local.
///
/// Cada builder monta seu próprio MaterialApp e Navigator dentro do ramo
/// identificado pelo gate. Quando o destino ou a conta muda, a navegação anterior
/// é descartada junto com sua subárvore.
/// O builder de cada MaterialApp também apresenta a consulta global de prontidão:
/// progresso enquanto pendente e aviso persistente com nova tentativa em falha.
/// Essa informação não muda o destino da sessão nem bloqueia a interface.
/// BackendReadinessNotice traduz o diagnóstico; o componente visual é consumido
/// pela fachada da apresentação compartilhada, sem depender de controladores.
///
/// ## Área principal atual
///
/// A área pronta começa em Início. O cabeçalho permite trocar o Centro
/// Acadêmico que orienta a navegação entre as abas do rodapé.
/// A página Conta apresenta o perfil e seu cabeçalho permite escolher outra
/// conta salva ou adicionar uma. Uma conta escolhida chega à entrada junto
/// com o fim da saída, para iniciar sua autenticação sem exibir o seletor.
/// Um aviso persistente de acesso limitado
/// acompanha todas as abas quando não há grupo e curso institucionais confirmados.
/// Falha exclusiva de persistência acrescenta um aviso e preserva a entrada na
/// execução atual.
/// A ação de saída é injetada na página Conta. Falhas esperadas são apresentadas pelo
/// estado; a composição acompanha o Future sem depender do contexto da tela
/// depois que o logout troca o ramo da navegação.
/// Quando o Firebase informa ausência de usuário, uma interface de espera
/// apresenta Saindo... até terminar a limpeza de credenciais, índice e caches.
/// Somente então o seletor é montado. Se a tentativa falhar depois do logout,
/// a entrada apresenta o diagnóstico e, quando aplicável, a ação de repetir a
/// remoção; uma falha não simula sucesso nem restaura a autenticação encerrada.
///
/// A biblioteca não calcula validade, chama backend ou infere permissões gerais
/// a partir do vínculo estudantil. As funcionalidades principais do produto
/// podem ser compostas a partir desta área.
library;

import 'package:capp/src/presentation/presentation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:uuid/uuid.dart';

import '../modules/ca/ca_widgets.dart';
import '../modules/identity/identity.dart';
import '../modules/identity/identity_widgets.dart';
import 'backend_readiness_notice.dart';
import 'backend_readiness_controller.dart';
import 'session_gate.dart';
import 'theme.dart';
import 'main_page.dart';

/// Fornece a área principal com a conta atual e os controles da sessão.
typedef SignedInWorkspaceBuilder = Widget Function(
  SessionSignedIn state,
  Future<void> Function(AccountSignOutMode) onSignOut,
  Widget accountPicker,
);

/// Apresenta a interface correspondente à situação atual da sessão.
///
/// Recebe controladores já iniciados. Não cria adaptadores, inicia serviços
/// ou assume o encerramento da composição.
///
/// A área principal somente é montada após restauração de cache válido
/// ou conclusão bem-sucedida da verificação no backend.
class CApp extends StatefulWidget {
  /// Recebe os controladores já iniciados e pertencentes à composição.
  ///
  /// A sessão seleciona o destino. A prontidão informa o resultado da consulta
  /// inicial, sem participar da autorização ou iniciar operações neste widget.
  const CApp({
    super.key,
    required this.sessionController,
    required this.backendReadinessController,
    this.electionHome,
    this.eventsHomeBuilder,
    this.materialsBuilder,
    this.demandsHomeBuilder,
    this.faqHome,
    this.workspaceBuilder,

    this.mentorshipHome,
  });

  /// Fonte do estado e das operações de entrada.
  final SessionController sessionController;

  /// Diagnóstico observado por todas as telas, inclusive rotas internas.
  final BackendReadinessController backendReadinessController;

  /// Conteúdo eleitoral apresentado no Início após o login institucional.
  final Widget? electionHome;

  /// Construtor opcional da aba Eventos com acesso ao estado autenticado da sessão.
  final Widget Function(BuildContext context, SessionSignedIn state)?
  eventsHomeBuilder;

  /// Entrada do módulo de materiais vinculada à conta da sessão.
  final Widget Function(UuidValue)? materialsBuilder;

  /// Entrada opcional de Demandas com acesso ao estado da sessão atual.
  final Widget Function(BuildContext context, SessionSignedIn state)?
  demandsHomeBuilder;

  /// Conteúdo de FAQ acessível pela página do CA.
  final Widget? faqHome;

  /// Composição da navegação com o contexto acadêmico da sessão.
  final SignedInWorkspaceBuilder? workspaceBuilder;

  /// Configuração do apadrinhamento (§ 9.4), acessível pela página do CA.
  final Widget? mentorshipHome;

  @override
  State<CApp> createState() => _CAppState();
}

class _CAppState extends State<CApp> {
  SavedAccount? _nextAccount;

  SessionController get sessionController => widget.sessionController;

  @override
  void didUpdateWidget(covariant CApp oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.sessionController != sessionController) _nextAccount = null;
  }

  /// Solicita saída apenas para uma conta conhecida e sem outra operação.
  ///
  /// O controlador publica os diagnósticos das falhas esperadas. Contextos
  /// obsoletos e limpeza parcialmente concluída não geram Futures sem tratamento
  /// no callback do botão. Exceções sem diagnóstico publicado e Errors propagam.
  Future<void> _signOut({
    AccountSignOutMode mode = AccountSignOutMode.keepSession,
    SavedAccount? nextAccount,
  }) async {
    final controller = sessionController;
    final current = controller.state;

    if (current is! SessionSignedIn || current.isBusy) return;

    if (nextAccount != null) setState(() => _nextAccount = nextAccount);

    var signedOut = false;
    try {
      await controller.signOut(mode: mode);
      signedOut = true;
    } on SessionIdentityChangedException {
      // A operação deixou de pertencer à conta que originou o clique.
    } on SessionCacheRemovalException {
      // A autenticação já terminou; a entrada apresenta o aviso de limpeza.
    } on Exception catch (error, stackTrace) {
      if (!identical(controller.state.failureDetails?.cause, error)) {
        Error.throwWithStackTrace(error, stackTrace);
      }
    } finally {
      if (!signedOut &&
          mounted &&
          _nextAccount != null &&
          identical(controller, sessionController)) {
        setState(() => _nextAccount = null);
      }
    }
  }

  /// Monta o gate e a navegação correspondente ao ramo selecionado.
  ///
  /// [context] identifica a posição deste widget na árvore.
  /// Nenhuma requisição é iniciada durante a construção.
  @override
  Widget build(BuildContext context) {
    return SessionGate(
      controller: sessionController,
      restoringBuilder: (_) => _buildApplication(
        const Scaffold(body: Center(child: CircularProgressIndicator())),
      ),
      signingOutBuilder: (_, _) => _buildApplication(
        PopScope(
          canPop: false,
          child: Scaffold(
            body: Center(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  CircularProgressIndicator(
                    semanticsLabel: _nextAccount == null
                        ? 'Saindo da conta'
                        : 'Trocando de conta',
                  ),
                  const SizedBox(height: 16),
                  AnimatedEllipsisText(
                    _nextAccount == null ? 'Saindo' : 'Trocando de conta',
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
      entryBuilder: (_, state) => _buildApplication(
        AccountLoginPage(
          controller: sessionController,
          state: state,
          initialAccount: _nextAccount,
          onInitialAccountConsumed: () => _nextAccount = null,
        ),
      ),
      profileBuilder: (_, state) => _buildApplication(
        ProfileCompletionPage(controller: sessionController, state: state),
      ),
      signedInBuilder: (_, state) {
        final cause = state.failureDetails?.cause;
        final warning =
            cause is SessionCacheWriteException ||
                state.failure == SessionFailure.cacheWriteFailed ||
                state.failure == SessionFailure.signOutFailed
            ? cause
            : null;
        final accountId = state.user?.id;
        final student =
            state.verification?.profile.affiliation is StudentAffiliation;
        final materials = widget.materialsBuilder;
        final demands = widget.demandsHomeBuilder;
        final faq = widget.faqHome;
        final mentorship = widget.mentorshipHome;
        final nickname = state.user?.nickname?.trim();
        final accountPicker = SavedAccountPicker(
          nickname: nickname == null || nickname.isEmpty ? 'Conta' : nickname,
          currentUid: state.firebaseUid,
          loadAccounts: sessionController.savedAccounts,
          canRequirePassword: sessionController.hasInternalPassword,
          busy: state.isBusy,
          onLeave: (mode, account) =>
              _signOut(mode: mode, nextAccount: account),
        );

        return _buildApplication(
          TemporaryWarning(
            warningId: warning,
            message: warning == null ? null : sessionFailureMessage(state),
            child:
                widget.workspaceBuilder?.call(
                  state,
                  (mode) => _signOut(mode: mode),
                  accountPicker,
                ) ??
                MainPage(
                  state: state,
                  internalEmail: sessionController.internalEmail,
                  sessionController: sessionController,
                  accountAction: accountPicker,
                  home: widget.electionHome,
                  eventsHomeBuilder: widget.eventsHomeBuilder,
                  academicCenterHome: AcademicCenterPage(
                    materials: student && accountId != null && materials != null
                        ? (_) => materials(accountId)
                        : null,
                    demands: demands == null
                        ? null
                        : (context) => demands(context, state),
                    faq: faq == null ? null : (_) => faq,
                    mentorship: mentorship == null ? null : (_) => mentorship,
                  ),
                  onSignOut: (mode) => _signOut(mode: mode),
                ),
          ),
        );
      },
      restorationFailedBuilder: (_, state) => _buildApplication(
        const Scaffold(
          body: SafeArea(
            child: Center(
              child: Padding(
                padding: EdgeInsets.all(24),
                child: Text(
                  'Não foi possível recuperar sua sessão. '
                  'Feche e abra o aplicativo para tentar novamente.',
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }

  /// Constrói tema e navegação para a interface selecionada.
  ///
  /// [home] pertence ao ramo atual do gate. Quando esse ramo muda,
  /// sua subárvore e seu Navigator são descartados.
  Widget _buildApplication(Widget home) {
    return MaterialApp(
      title: 'CApp',
      locale: const Locale('pt', 'BR'),
      supportedLocales: const [Locale('pt', 'BR')],
      localizationsDelegates: GlobalMaterialLocalizations.delegates,
      theme: createLightTheme(),
      darkTheme: createDarkTheme(),
      builder: (context, child) => BackendReadinessNotice(
        controller: widget.backendReadinessController,
        child: child!,
      ),
      home: home,
    );
  }
}
