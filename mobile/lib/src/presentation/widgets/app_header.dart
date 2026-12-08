/// Cabeçalho compartilhado da área autenticada do CApp.
///
/// A composição alterna o conteúdo central conforme a aba. As colunas
/// laterais reservam a mesma largura para manter o centro da barra.
library;

import 'package:flutter/material.dart';

/// Exibe o conteúdo central e o controle opcional à direita.
class AppHeader extends StatelessWidget implements PreferredSizeWidget {
  const AppHeader({
    super.key,
    required this.brandName,
    required this.brandMark,
    this.center,
    this.trailing,
  });

  /// Nome exibido ao lado da marca nas abas de conteúdo.
  final String brandName;
  final Widget brandMark;

  /// Controle que ocupa o lugar da marca na aba Conta.
  final Widget? center;

  /// Controle opcional no fim da barra.
  final Widget? trailing;

  @override
  Size get preferredSize => const Size.fromHeight(kToolbarHeight);

  @override
  Widget build(BuildContext context) {
    final brand = Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        brandMark,
        const SizedBox(width: 8),
        Flexible(
          child: Text(
            brandName,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              fontSize: 25,
              fontWeight: FontWeight.w800,
              color: Theme.of(context).colorScheme.primary,
            ),
          ),
        ),
      ],
    );

    return AppBar(
      title: Row(
        children: [
          const Spacer(),
          Expanded(child: Center(child: center ?? brand)),
          Expanded(
            child: Align(
              alignment: AlignmentDirectional.centerEnd,
              child: trailing,
            ),
          ),
        ],
      ),
    );
  }
}
