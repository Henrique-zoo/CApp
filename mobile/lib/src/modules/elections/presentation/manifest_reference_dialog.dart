import 'package:flutter/material.dart';

/// Solicita a referência pública que o participante recebeu da comissão.
///
/// Retorna o texto informado, sem espaços nas extremidades. Se o participante
/// dispensar o diálogo, retorna null. A tela chamadora valida a referência
/// antes de usá-la para conferir o manifesto.
Future<String?> showManifestReferenceDialog(BuildContext context) {
  var reference = '';

  return showDialog<String>(
    context: context,
    builder: (dialog) => AlertDialog(
      title: const Text('Referência do manifesto'),
      content: TextField(
        onChanged: (value) => reference = value,
        decoration: const InputDecoration(
          labelText: 'Hash recebido da comissão',
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(dialog),
          child: const Text('Cancelar'),
        ),
        FilledButton(
          onPressed: () => Navigator.pop(dialog, reference.trim()),
          child: const Text('Confirmar'),
        ),
      ],
    ),
  );
}
