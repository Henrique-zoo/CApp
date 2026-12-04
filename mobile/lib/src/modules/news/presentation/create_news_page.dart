/// Formulário editorial para criar uma notícia fora do contexto de um CA.
///
/// O seletor escolhe o destino da notícia sem alterar o contexto do aplicativo.
/// A publicação e o rascunho usam a mesma operação autenticada.
library;

import 'package:flutter/material.dart';

import '../application/news_creation.dart';

/// Tela que seleciona o CA e registra uma notícia. Retorna true ao publicar e
/// false ao enviar uma proposta para homologação. Voltar sem gravar retorna nulo.
class CreateNewsPage extends StatefulWidget {
  const CreateNewsPage({
    super.key,
    required this.gateway,
    required this.selectCenter,
  });

  final NewsCreationGateway gateway;
  final Future<NewsCenter?> Function(BuildContext) selectCenter;

  @override
  State<CreateNewsPage> createState() => _CreateNewsPageState();
}

class _CreateNewsPageState extends State<CreateNewsPage> {
  final _form = GlobalKey<FormState>();
  final _title = TextEditingController();
  final _body = TextEditingController();
  NewsCenter? _center;
  bool _publish = false;
  bool _saving = false;
  String? _error;

  @override
  void dispose() {
    _title.dispose();
    _body.dispose();
    super.dispose();
  }

  Future<void> _selectCenter() async {
    final center = await widget.selectCenter(context);
    if (mounted && center != null) setState(() => _center = center);
  }

  Future<void> _save() async {
    if (_saving || !_form.currentState!.validate()) return;
    final center = _center;
    if (center == null) {
      setState(() => _error = 'Selecione o CA da notícia.');
      return;
    }

    FocusScope.of(context).unfocus();
    setState(() {
      _saving = true;
      _error = null;
    });

    try {
      await widget.gateway.create((
        academicCenterId: center.id,
        title: _title.text.trim(),
        body: _body.text.trim(),
        publishDirectly: _publish,
      ));
      if (mounted) Navigator.of(context).pop(_publish);
    } on NewsCreationFailure catch (failure) {
      if (mounted) setState(() => _error = failure.message);
    } on Exception {
      if (mounted) {
        setState(() => _error = 'Não foi possível salvar a notícia.');
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('Criar notícia')),
    body: SafeArea(
      child: Form(
        key: _form,
        child: ListView(
          padding: const EdgeInsets.all(20),
          children: [
            ListTile(
              contentPadding: EdgeInsets.zero,
              title: const Text('Centro Acadêmico'),
              subtitle: Text(_center?.name ?? 'Selecione o CA da notícia'),
              trailing: const Icon(Icons.chevron_right),
              onTap: _saving ? null : _selectCenter,
            ),
            const SizedBox(height: 16),
            TextFormField(
              controller: _title,
              enabled: !_saving,
              textCapitalization: TextCapitalization.sentences,
              textInputAction: TextInputAction.next,
              decoration: const InputDecoration(labelText: 'Título'),
              validator: (value) =>
                  value!.trim().isEmpty ? 'Informe o título.' : null,
            ),
            const SizedBox(height: 16),
            TextFormField(
              controller: _body,
              enabled: !_saving,
              textCapitalization: TextCapitalization.sentences,
              minLines: 6,
              maxLines: 12,
              decoration: const InputDecoration(
                labelText: 'Texto da notícia',
                alignLabelWithHint: true,
              ),
              validator: (value) =>
                  value!.trim().isEmpty ? 'Escreva o texto da notícia.' : null,
            ),
            const SizedBox(height: 8),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              title: const Text('Publicar agora'),
              value: _publish,
              onChanged: _saving
                  ? null
                  : (value) => setState(() => _publish = value),
            ),
            if (_error case final message?)
              Semantics(
                liveRegion: true,
                child: Text(
                  message,
                  style: TextStyle(color: Theme.of(context).colorScheme.error),
                ),
              ),
            const SizedBox(height: 16),
            FilledButton(
              onPressed: _saving ? null : _save,
              child: Text(
                _saving
                    ? 'Salvando…'
                    : _publish
                    ? 'Publicar'
                    : 'Enviar para homologação',
              ),
            ),
          ],
        ),
      ),
    ),
  );
}
