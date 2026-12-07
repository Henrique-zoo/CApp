/// Formulário editorial para criar uma notícia fora do contexto de um CA.
///
/// O seletor escolhe o destino da notícia sem alterar o contexto do aplicativo.
/// A publicação e o rascunho usam a mesma operação autenticada.
library;

import 'package:flutter/material.dart';

import '../application/news_creation.dart';
import '../application/published_news.dart';

/// Tela que seleciona o CA e registra uma notícia. Retorna true ao publicar e
/// false ao enviar uma proposta para homologação. Voltar sem gravar retorna nulo.
class CreateNewsPage extends StatefulWidget {
  const CreateNewsPage({
    super.key,
    required this.gateway,
    required this.selectCenter,
    this.activeCenter,
    this.canPublishDirectly,
    this.canPublishSelectedCenter,
    this.article,
    this.onEdit,
  });

  final NewsCreationGateway gateway;
  final NewsCenter? activeCenter;
  final bool? canPublishDirectly;
  final Future<bool> Function(NewsCenter center)? canPublishSelectedCenter;
  final PublishedNews? article;
  final Future<void> Function(String title, String body)? onEdit;
  final Future<NewsCenter?> Function(BuildContext) selectCenter;

  @override
  State<CreateNewsPage> createState() => _CreateNewsPageState();
}

class _CreateNewsPageState extends State<CreateNewsPage> {
  final _form = GlobalKey<FormState>();
  late final _title = TextEditingController(text: widget.article?.title);
  late final _body = TextEditingController(text: widget.article?.body);
  late NewsCenter? _center = widget.activeCenter;
  bool _publish = false;
  late bool _canPublishDirectly = widget.canPublishDirectly == true;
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
    if (!mounted || center == null) return;
    var canPublish = false;
    try {
      if (widget.canPublishSelectedCenter case final check?) {
        canPublish = await check(center);
      }
    } on Exception {
      // A publicação direta exige confirmação das permissões do CA escolhido.
    }
    if (!mounted) return;
    setState(() {
      _center = center;
      _canPublishDirectly = canPublish;
      _publish = false;
    });
  }

  Future<void> _save() async {
    if (_saving || !_form.currentState!.validate()) return;
    final center = _center;
    if (center == null && widget.onEdit == null) {
      setState(() => _error = 'Selecione o CA da notícia.');
      return;
    }

    FocusScope.of(context).unfocus();
    setState(() {
      _saving = true;
      _error = null;
    });

    try {
      if (widget.onEdit case final edit?) {
        await edit(_title.text.trim(), _body.text.trim());
        if (mounted) Navigator.of(context).pop(true);
        return;
      }
      await widget.gateway.create((
        academicCenterId: center!.id,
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
    appBar: AppBar(
      title: Text(widget.onEdit == null ? 'Criar notícia' : 'Editar notícia'),
    ),
    body: SafeArea(
      child: Form(
        key: _form,
        child: ListView(
          padding: const EdgeInsets.all(20),
          children: [
            if (widget.onEdit == null)
              ListTile(
                contentPadding: EdgeInsets.zero,
                title: const Text('Centro Acadêmico'),
                subtitle: Text(_center?.name ?? 'Selecione o CA da notícia'),
                trailing: widget.activeCenter == null
                    ? const Icon(Icons.chevron_right)
                    : null,
                onTap: _saving || widget.activeCenter != null
                    ? null
                    : _selectCenter,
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
            if (widget.onEdit == null && _canPublishDirectly)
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
                    : widget.onEdit != null
                    ? 'Salvar alterações'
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
