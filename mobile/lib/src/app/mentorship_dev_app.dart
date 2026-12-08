/// Entrada de desenvolvimento para testar a configuração do apadrinhamento.
///
/// Substitui a sessão institucional por um login de e-mail e senha em uma conta
/// Firebase de teste. O backend continua exigindo token Firebase e App Check,
/// mas a verificação Microsoft não é simulada: as rotas de apadrinhamento só
/// exigem uma conta ativa, e não a evidência institucional.
///
/// A biblioteca só é montada por `MENTORSHIP_DEV_SESSION=true` fora de builds de
/// release (ver `main.dart`). Não substitui o fluxo institucional do CApp.
library;

import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';

import '../modules/mentorship/mentorship.dart';
import '../modules/mentorship/mentorship_widgets.dart';

/// Autentica a conta de teste por e-mail e senha.
///
/// Lança a falha da autenticação quando as credenciais não são aceitas.
typedef DevSignIn = Future<void> Function({
  required String email,
  required String password,
});

/// Tela de login de teste seguida das abas do apadrinhamento: configuração do
/// programa, participação do estudante, gestão de participantes e pareamento
/// manual.
///
/// [service], [participation], [pairing], [programId] e [caId] são recebidos da
/// composição; esta tela não cria adaptadores nem acessa o backend diretamente.
class MentorshipDevApp extends StatefulWidget {
  /// Cria a entrada de teste com a autenticação e a configuração já prontas.
  const MentorshipDevApp({
    super.key,
    required this.signIn,
    required this.service,
    required this.participation,
    required this.pairing,
    this.programId,
    this.caId,
  });

  /// Operação de login por e-mail e senha da conta de teste.
  final DevSignIn signIn;

  /// Serviço da configuração do programa, já ligado ao backend.
  final ProgramConfigurationService service;

  /// Serviço da inscrição e dos participantes, já ligado ao backend.
  final ParticipationService participation;

  /// Serviço do pareamento manual, já ligado ao backend.
  final PairingService pairing;

  /// Programa a configurar, cujos participantes e pares gerir, quando já existir.
  final String? programId;

  /// CA para criar o programa, quando [programId] não for informado, e cujos
  /// programas abertos o estudante vê na aba de participação.
  final String? caId;

  @override
  State<MentorshipDevApp> createState() => _MentorshipDevAppState();
}

class _MentorshipDevAppState extends State<MentorshipDevApp> {
  final _email = TextEditingController();
  final _password = TextEditingController();
  bool _busy = false;
  bool _signedIn = false;
  String? _error;

  @override
  void dispose() {
    _email.dispose();
    _password.dispose();
    super.dispose();
  }

  /// Tenta o login. Credenciais recusadas mantêm o formulário e exibem o motivo.
  Future<void> _submit() async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await widget.signIn(email: _email.text, password: _password.text);
      if (!mounted) return;
      setState(() => _signedIn = true);
    } catch (error) {
      if (!mounted) return;
      setState(() => _error = 'Não foi possível entrar: $error');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Widget _loginForm() => Center(
    child: ConstrainedBox(
      constraints: const BoxConstraints(maxWidth: 420),
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            const Text(
              'Conta de teste do apadrinhamento',
              style: TextStyle(fontWeight: FontWeight.bold),
            ),
            const SizedBox(height: 16),
            TextField(
              key: const Key('dev-email'),
              controller: _email,
              keyboardType: TextInputType.emailAddress,
              autofillHints: const [AutofillHints.email],
              decoration: const InputDecoration(labelText: 'E-mail'),
            ),
            const SizedBox(height: 12),
            TextField(
              key: const Key('dev-password'),
              controller: _password,
              obscureText: true,
              autofillHints: const [AutofillHints.password],
              decoration: const InputDecoration(labelText: 'Senha'),
              onSubmitted: (_) => _busy ? null : _submit(),
            ),
            const SizedBox(height: 16),
            FilledButton(
              key: const Key('dev-submit'),
              onPressed: _busy ? null : _submit,
              child: _busy
                  ? const SizedBox(
                      height: 18,
                      width: 18,
                      child: CircularProgressIndicator(strokeWidth: 2),
                    )
                  : const Text('Entrar'),
            ),
            if (_error != null) ...[
              const SizedBox(height: 12),
              Text(
                _error!,
                key: const Key('dev-error'),
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ],
          ],
        ),
      ),
    ),
  );

  Widget _missing(String message) => Center(
    child: Padding(
      padding: const EdgeInsets.all(24),
      child: Text(message, textAlign: TextAlign.center),
    ),
  );

  /// Abas de configuração, participação do estudante, gestão de participantes e
  /// pareamento manual.
  ///
  /// `TabBarView` monta só a aba visível, então cada aba consulta o servidor ao
  /// ser aberta e reflete o estado atual.
  Widget _tabs() {
    final programId = widget.programId;
    final caId = widget.caId;
    return DefaultTabController(
      length: 4,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Apadrinhamento (teste)'),
          bottom: const TabBar(
            tabs: [
              Tab(text: 'Configuração'),
              Tab(text: 'Participação'),
              Tab(text: 'Participantes'),
              Tab(text: 'Pareamentos'),
            ],
          ),
        ),
        body: TabBarView(
          children: [
            ProgramConfigurationPage(
              service: widget.service,
              programId: programId,
              caId: caId,
            ),
            caId == null
                ? _missing('Informe MENTORSHIP_CA_ID para ver a participação.')
                : ParticipationPage(service: widget.participation, caId: caId),
            programId == null
                ? _missing(
                    'Informe MENTORSHIP_PROGRAM_ID para gerir participantes.',
                  )
                : ParticipantsManagementPage(
                    service: widget.participation,
                    programId: programId,
                  ),
            programId == null
                ? _missing('Informe MENTORSHIP_PROGRAM_ID para formar pares.')
                : ManualPairingPage(
                    pairing: widget.pairing,
                    participation: widget.participation,
                    programId: programId,
                  ),
          ],
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) => MaterialApp(
    title: 'CApp (teste do apadrinhamento)',
    locale: const Locale('pt', 'BR'),
    supportedLocales: const [Locale('pt', 'BR')],
    localizationsDelegates: GlobalMaterialLocalizations.delegates,
    theme: ThemeData(useMaterial3: true, colorSchemeSeed: Colors.indigo),
    home: _signedIn
        ? _tabs()
        : Scaffold(
            appBar: AppBar(title: const Text('Apadrinhamento (teste)')),
            body: _loginForm(),
          ),
  );
}
