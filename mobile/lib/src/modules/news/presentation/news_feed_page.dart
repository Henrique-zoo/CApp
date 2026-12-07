/// Mural de leitura das notícias publicadas pelo CA selecionado.
///
/// O catálogo traz o texto completo de cada artigo. Abrir um item usa esse
/// conteúdo para montar a leitura, sem repetir a consulta ao servidor.
library;

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../application/published_news.dart';

/// Lista as notícias publicadas no CA da aba atual.
class NewsFeedPage extends StatefulWidget {
  const NewsFeedPage({
    super.key,
    required this.gateway,
    required this.academicCenterId,
    this.onCreate,
    this.onEdit,
    this.canReview = false,
  });

  /// Fonte do mural para [academicCenterId].
  final NewsFeedGateway gateway;
  final UuidValue academicCenterId;

  /// Propõe uma notícia para o CA exibido e atualiza a lista ao voltar.
  final Future<void> Function()? onCreate;
  final Future<bool?> Function(PublishedNews)? onEdit;
  final bool canReview;

  @override
  State<NewsFeedPage> createState() => _NewsFeedPageState();
}

class _NewsFeedPageState extends State<NewsFeedPage> {
  bool _pending = false;
  late Future<List<PublishedNews>> _articles = _load();

  Future<List<PublishedNews>> _load() => _pending
      ? widget.gateway.listPending(widget.academicCenterId)
      : widget.gateway.listPublished(widget.academicCenterId);

  @override
  void didUpdateWidget(covariant NewsFeedPage oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.academicCenterId != widget.academicCenterId ||
        oldWidget.gateway != widget.gateway ||
        oldWidget.canReview != widget.canReview) {
      _pending = false;
      _articles = _load();
    }
  }

  Future<void> _refresh() async {
    final articles = _load();
    setState(() => _articles = articles);
    await articles.then<void>((_) {}, onError: (Object _) {});
  }

  Future<void> _review(
    BuildContext routeContext,
    PublishedNews article,
    bool approved,
  ) async {
    try {
      await widget.gateway.review(article, approved);
      if (routeContext.mounted &&
          ModalRoute.isCurrentOf(routeContext) == true) {
        Navigator.of(routeContext).pop();
      }
      if (mounted) await _refresh();
    } on Exception {
      if (!routeContext.mounted) return;
      ScaffoldMessenger.of(routeContext).showSnackBar(
        const SnackBar(
          content: Text(
            'Não foi possível homologar a notícia. Atualize a fila.',
          ),
        ),
      );
    }
  }

  void _openArticle(PublishedNews article, String? date) {
    final canReview = _pending && widget.canReview;
    Navigator.of(context).push<void>(
      MaterialPageRoute(
        builder: (context) => Scaffold(
          appBar: AppBar(
            title: const Text('Notícia'),
            actions: [
              if (widget.onEdit case final edit?)
                IconButton(
                  tooltip: 'Editar notícia',
                  icon: const Icon(Icons.edit_outlined),
                  onPressed: () async {
                    if (await edit(article) != true) return;
                    if (context.mounted &&
                        ModalRoute.isCurrentOf(context) == true) {
                      Navigator.of(context).pop();
                    }
                    if (mounted) await _refresh();
                  },
                ),
            ],
          ),
          body: ListView(
            padding: const EdgeInsets.all(20),
            children: [
              Text(
                article.title,
                style: Theme.of(context).textTheme.headlineSmall,
              ),
              if (date != null) ...[
                const SizedBox(height: 4),
                Text(date, style: Theme.of(context).textTheme.labelMedium),
              ],
              const SizedBox(height: 20),
              SelectableText(article.body),
              if (canReview) ...[
                const SizedBox(height: 20),
                Wrap(
                  spacing: 8,
                  children: [
                    OutlinedButton(
                      onPressed: () => _review(context, article, false),
                      child: const Text('Rejeitar'),
                    ),
                    FilledButton(
                      onPressed: () => _review(context, article, true),
                      child: const Text('Homologar'),
                    ),
                  ],
                ),
              ],
            ],
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) => FutureBuilder(
    key: ValueKey((widget.academicCenterId, widget.gateway, _pending)),
    future: _articles,
    builder: (context, snapshot) {
      if (snapshot.connectionState != ConnectionState.done &&
          !snapshot.hasData) {
        return const Center(child: CircularProgressIndicator());
      }
      if (snapshot.hasError) {
        return Center(
          child: TextButton(
            onPressed: _refresh,
            child: const Text('Tentar carregar notícias novamente'),
          ),
        );
      }

      final articles = snapshot.requireData;
      final dates = MaterialLocalizations.of(context);
      String? publicationDate(PublishedNews article) {
        final date = article.publishedAt;
        return date == null ? null : dates.formatShortDate(date.toLocal());
      }

      return RefreshIndicator(
        onRefresh: _refresh,
        child: ListView(
          physics: const AlwaysScrollableScrollPhysics(),
          padding: const EdgeInsets.all(16),
          children: [
            if (widget.canReview)
              TextButton(
                onPressed: () {
                  setState(() {
                    _pending = !_pending;
                    _articles = _load();
                  });
                },
                child: Text(
                  _pending ? 'Ver publicadas' : 'Ver pendentes de homologação',
                ),
              ),
            if (widget.onCreate case final create?)
              ListTile(
                leading: const Icon(Icons.add),
                title: const Text('Criar notícia'),
                onTap: () async {
                  await create();
                  if (mounted) await _refresh();
                },
              ),
            if (articles.isEmpty)
              ListTile(
                title: Text(
                  _pending
                      ? 'Nenhuma notícia pendente.'
                      : 'Nenhuma notícia publicada neste CA.',
                ),
              ),
            for (final article in articles)
              ListTile(
                title: Text(article.title),
                subtitle: switch (publicationDate(article)) {
                  final date? => Text(date),
                  null => null,
                },
                trailing: const Icon(Icons.chevron_right),
                onTap: () => _openArticle(article, publicationDate(article)),
              ),
          ],
        ),
      );
    },
  );
}
