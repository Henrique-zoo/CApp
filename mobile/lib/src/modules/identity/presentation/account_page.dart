/// Consulta da conta autenticada e confirmação de saída do dispositivo.
///
/// Esta página pertence à apresentação de identidade: mostra o perfil interno,
/// os dados institucionais e a origem dos complementos declarados. Não escolhe
/// o destino inicial do aplicativo nem monta a navegação entre módulos; a camada
/// app apresenta esta página somente ao selecionar a aba Conta.
///
/// Os valores do Graph têm precedência sobre complementos de nome.
/// A composição mantém o aviso de acesso limitado visível em todas as abas.
/// O formulário de edição abre em uma rota própria.
///
/// O botão de saída abre uma confirmação e então encaminha o modo de
/// saída à composição. A confirmação e a operação em curso bloqueiam novos
/// cliques. Falhas continuam no estado da sessão e são apresentadas pelo dono
/// do callback; uma troca de identidade descarta a página e sua confirmação.
library;

import 'package:flutter/material.dart';

import '../identity.dart';
import '../../../presentation/presentation.dart';
import 'account_sign_out_dialog.dart';
import 'profile_completion_page.dart';

/// Exibe os dados da conta e encaminha uma saída explicitamente confirmada.
class AccountPage extends StatefulWidget {
  const AccountPage({
    super.key,
    required this.state,
    required this.onSignOut,
    this.internalEmail,
    this.controller,
  });

  /// Fotografia pronta da sessão, com perfil e evidência institucional vigentes.
  final SessionSignedIn state;

  /// E-mail da credencial vinculada no Firebase, quando a conta oferece esse acesso.
  final String? internalEmail;

  final SessionController? controller;

  /// O proprietário executa a intenção e acompanha as falhas da operação.
  final Future<void> Function(AccountSignOutMode mode) onSignOut;

  @override
  State<AccountPage> createState() => _AccountPageState();
}

class _AccountPageState extends State<AccountPage> {
  bool _confirming = false;

  void _editProfile(SessionController controller) {
    final uid = widget.state.firebaseUid;
    Navigator.of(context).push<void>(
      MaterialPageRoute(
        builder: (context) => StreamBuilder(
          stream: controller.states,
          initialData: controller.state,
          builder: (context, snapshot) {
            final state = snapshot.data;
            if (state is SessionSignedIn &&
                state.firebaseUid == uid &&
                state.access == SessionAccess.ready) {
              return ProfileCompletionPage(
                controller: controller,
                state: state,
                editing: true,
              );
            }

            return Scaffold(
              appBar: AppBar(title: const Text('Editar perfil')),
              body: const Center(child: Text('Sessão indisponível.')),
            );
          },
        ),
      ),
    );
  }

  Future<void> _signOut() async {
    if (_confirming || widget.state.isBusy) return;

    setState(() => _confirming = true);

    try {
      final mode = await confirmAccountSignOut(
        context,
        canRequirePassword: widget.internalEmail != null,
      );

      if (mode != null && mounted && !widget.state.isBusy) {
        await widget.onSignOut(mode);
      }
    } finally {
      if (mounted) setState(() => _confirming = false);
    }
  }

  Widget _detail(String label, String? value, {bool declared = false}) =>
      Padding(
        padding: const EdgeInsets.only(bottom: 20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              label,
              style: Theme.of(context).textTheme.labelMedium?.copyWith(
                color: Theme.of(context).colorScheme.onSurfaceVariant,
              ),
            ),
            const SizedBox(height: 4),
            Text(
              value ?? 'Não informado',
              style: Theme.of(context).textTheme.bodyLarge,
            ),
            if (declared) ...[
              const SizedBox(height: 4),
              Text(
                'Informado por você',
                style: Theme.of(context).textTheme.bodySmall,
              ),
            ],
          ],
        ),
      );

  @override
  Widget build(BuildContext context) {
    final state = widget.state;
    final user = state.user;
    final verification = state.verification!;
    final profile = verification.profile;
    final affiliation = profile.affiliation;
    final institution = verification.institution;
    final busy = state.isBusy || _confirming;
    final controller = widget.controller;
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final nickname = user?.nickname?.trim();
    final displayName = nickname == null || nickname.isEmpty
        ? 'Minha conta'
        : nickname;

    return SafeArea(
      child: SingleChildScrollView(
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 24),
        child: Center(
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 560),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                DecoratedBox(
                  decoration: BoxDecoration(
                    color: colors.primaryContainer,
                    borderRadius: BorderRadius.circular(26),
                  ),
                  child: Padding(
                    padding: const EdgeInsets.all(20),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        CircleAvatar(
                          radius: 32,
                          backgroundColor: colors.primary,
                          foregroundColor: colors.onPrimary,
                          child: nickname == null || nickname.isEmpty
                              ? const Icon(Icons.person_rounded, size: 30)
                              : Text(
                                  nickname.characters.first.toUpperCase(),
                                  style: theme.textTheme.headlineSmall
                                      ?.copyWith(
                                        color: colors.onPrimary,
                                        fontWeight: FontWeight.w800,
                                      ),
                                ),
                        ),
                        const SizedBox(height: 12),
                        Text(
                          displayName,
                          style: theme.textTheme.headlineSmall?.copyWith(
                            color: colors.onPrimaryContainer,
                            fontWeight: FontWeight.w800,
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
                const SizedBox(height: 16),
                if (controller != null) ...[
                  OutlinedButton.icon(
                    style: OutlinedButton.styleFrom(
                      minimumSize: const Size.fromHeight(48),
                    ),
                    onPressed: busy ? null : () => _editProfile(controller),
                    icon: const Icon(Icons.edit_outlined),
                    label: const Text('Editar perfil'),
                  ),
                  const SizedBox(height: 16),
                ],
                Card(
                  margin: EdgeInsets.zero,
                  child: Padding(
                    padding: const EdgeInsets.fromLTRB(18, 18, 18, 0),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        Text(
                          'Dados da conta',
                          style: theme.textTheme.titleLarge?.copyWith(
                            fontWeight: FontWeight.w700,
                          ),
                        ),
                        const SizedBox(height: 18),
                        _detail(
                          'Nome',
                          profile.name ?? user?.name,
                          declared: profile.name == null && user?.name != null,
                        ),
                        _detail('E-mail de entrada', widget.internalEmail),
                        _detail(
                          'Instituição',
                          '${institution.name}${institution.acronym == null ? '' : ' (${institution.acronym})'}',
                        ),
                        if (affiliation is StudentAffiliation)
                          _detail('Curso', affiliation.courseName),
                        _detail(
                          'Período atual do curso',
                          user?.currentSemester?.toString(),
                        ),
                        _detail(
                          'Semestre de ingresso na instituição',
                          user?.institutionEntrySemester,
                        ),
                      ],
                    ),
                  ),
                ),
                const SizedBox(height: 16),
                FilledButton.icon(
                  style: FilledButton.styleFrom(
                    backgroundColor: const Color(0xFFDC2626),
                    foregroundColor: Colors.white,
                    minimumSize: const Size.fromHeight(48),
                  ),
                  onPressed: busy ? null : _signOut,
                  icon: const Icon(Icons.logout),
                  label: state.operation == SessionOperation.signingOut
                      ? const AnimatedEllipsisText('Saindo')
                      : const Text('Sair da conta'),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
