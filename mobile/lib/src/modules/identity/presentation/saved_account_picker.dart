/// Seletor das contas lembradas, aberto pelo cabeçalho da aba Conta.
///
/// O painel inferior consulta os metadados locais na abertura. Ao escolher outra conta
/// ou adicionar uma, o usuário decide como sair da atual. A composição aplica
/// essa decisão e encaminha a conta escolhida à tela de entrada.
library;

import 'package:flutter/material.dart';

import '../identity.dart';
import 'account_sign_out_dialog.dart';

/// Abre a lista rolável de contas e mantém a ação de adicionar junto ao rodapé.
class SavedAccountPicker extends StatefulWidget {
  const SavedAccountPicker({
    super.key,
    required this.nickname,
    required this.currentUid,
    required this.loadAccounts,
    required this.canRequirePassword,
    required this.busy,
    required this.onLeave,
  });

  final String nickname;
  final String currentUid;
  final Future<List<SavedAccount>> Function() loadAccounts;
  final bool canRequirePassword;
  final bool busy;

  /// Recebe o modo aplicado à conta atual e o destino. Nulo indica adicionar conta.
  final Future<void> Function(AccountSignOutMode, SavedAccount?) onLeave;

  @override
  State<SavedAccountPicker> createState() => _SavedAccountPickerState();
}

class _SavedAccountPickerState extends State<SavedAccountPicker> {
  bool _selecting = false;

  Future<void> _open() async {
    if (_selecting || widget.busy) return;

    setState(() => _selecting = true);
    try {
      final selection = await showModalBottomSheet<Object>(
        context: context,
        isScrollControlled: true,
        showDragHandle: true,
        constraints: BoxConstraints(
          maxHeight: MediaQuery.sizeOf(context).height * .65,
        ),
        builder: (_) => _SavedAccountsSheet(
          currentUid: widget.currentUid,
          loadAccounts: widget.loadAccounts,
        ),
      );
      if (!mounted || selection == null || widget.busy) return;

      final mode = await confirmAccountSignOut(
        context,
        canRequirePassword: widget.canRequirePassword,
      );
      if (!mounted || mode == null || widget.busy) return;

      await widget.onLeave(mode, selection is SavedAccount ? selection : null);
    } finally {
      if (mounted) setState(() => _selecting = false);
    }
  }

  @override
  Widget build(BuildContext context) => TextButton(
    onPressed: widget.busy || _selecting ? null : _open,
    child: Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Flexible(
          child: Text(
            widget.nickname,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
        ),
        const Icon(Icons.keyboard_arrow_down_rounded),
      ],
    ),
  );
}

enum _AccountPickerAction { add }

class _SavedAccountsSheet extends StatefulWidget {
  const _SavedAccountsSheet({
    required this.currentUid,
    required this.loadAccounts,
  });

  final String currentUid;
  final Future<List<SavedAccount>> Function() loadAccounts;

  @override
  State<_SavedAccountsSheet> createState() => _SavedAccountsSheetState();
}

class _SavedAccountsSheetState extends State<_SavedAccountsSheet> {
  late Future<List<SavedAccount>> _accounts = widget.loadAccounts();

  void _reload() {
    final accounts = widget.loadAccounts();
    setState(() {
      _accounts = accounts;
    });
  }

  Widget _accountTile(SavedAccount account) {
    final current = account.firebaseUid == widget.currentUid;

    return ListTile(
      leading: Icon(
        account.requiresPassword
            ? Icons.lock_outline
            : Icons.account_circle_outlined,
      ),
      title: Text(account.name ?? account.email ?? 'Conta salva'),
      subtitle: account.email != null && account.email != account.name
          ? Text(account.email!)
          : null,
      trailing: current ? const Icon(Icons.check) : null,
      selected: current,
      onTap: current ? null : () => Navigator.pop(context, account),
    );
  }

  @override
  Widget build(BuildContext context) => SafeArea(
    top: false,
    child: Padding(
      padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          Text('Contas salvas', style: Theme.of(context).textTheme.titleLarge),
          const SizedBox(height: 12),
          Flexible(
            child: FutureBuilder<List<SavedAccount>>(
              future: _accounts,
              builder: (context, snapshot) {
                if (snapshot.connectionState != ConnectionState.done) {
                  return const Padding(
                    padding: EdgeInsets.all(16),
                    child: LinearProgressIndicator(),
                  );
                }
                if (snapshot.hasError) {
                  return TextButton(
                    onPressed: _reload,
                    child: const Text('Tentar carregar contas salvas'),
                  );
                }

                final accounts = snapshot.data ?? const [];
                return ListView.builder(
                  key: const ValueKey('saved-account-menu-list'),
                  shrinkWrap: true,
                  primary: false,
                  itemCount: accounts.length,
                  itemBuilder: (_, index) => _accountTile(accounts[index]),
                );
              },
            ),
          ),
          const Divider(height: 1),
          ListTile(
            leading: const Icon(Icons.person_add_outlined),
            title: const Text('Adicionar conta'),
            onTap: () => Navigator.pop(context, _AccountPickerAction.add),
          ),
        ],
      ),
    ),
  );
}
