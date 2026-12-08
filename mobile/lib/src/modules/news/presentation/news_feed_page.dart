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
    this.sharing,
    this.selectShareTarget,
  });

  /// Fonte do mural para [academicCenterId].
  final NewsFeedGateway gateway;
  final UuidValue academicCenterId;

  /// Propõe uma notícia para o CA exibido e atualiza a lista ao voltar.
  final Future<void> Function()? onCreate;
  final Future<bool?> Function(PublishedNews)? onEdit;
  final bool canReview;
  final NewsSharingGateway? sharing;
  final Future<UuidValue?> Function(BuildContext)? selectShareTarget;

  @override
  State<NewsFeedPage> createState() => _NewsFeedPageState();
}

class _NewsFeedPageState extends State<NewsFeedPage> {
  bool _pending = false;
  bool _sendingShare = false;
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
              if (widget.sharing != null &&
                  widget.selectShareTarget != null &&
                  !article.shared &&
                  !_pending)
                IconButton(
                  tooltip: 'Compartilhar com outro CA',
                  icon: const Icon(Icons.share_outlined),
                  onPressed: () => _share(context, article),
                ),
              if (!article.shared && widget.onEdit != null)
                IconButton(
                  tooltip: 'Editar notícia',
                  icon: const Icon(Icons.edit_outlined),
                  onPressed: () async {
                    if (await widget.onEdit!(article) != true) return;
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

  Future<void> _share(BuildContext context, PublishedNews article) async {
    if (_sendingShare) return;
    _sendingShare = true;
    try {
      final target = await widget.selectShareTarget!(context);
      if (target == null || !context.mounted) return;
      if (target == widget.academicCenterId) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Selecione outro Centro Acadêmico.')),
        );
        return;
      }
      await widget.sharing!.share(article, target);
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Compartilhamento enviado para o CA.')),
        );
      }
    } on Exception {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
            content: Text(
              'Não foi possível compartilhar esta revisão. Atualize o mural.',
            ),
          ),
        );
      }
    } finally {
      _sendingShare = false;
    }
  }

  Future<void> _openShares(NewsSharingGateway sharing) async {
    await Navigator.of(context).push<void>(
      MaterialPageRoute(
        builder: (_) =>
            _NewsSharesPage(center: widget.academicCenterId, gateway: sharing),
      ),
    );
    if (mounted) await _refresh();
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
            if (widget.sharing case final sharing?)
              TextButton(
                onPressed: () => _openShares(sharing),
                child: const Text('Compartilhamentos recebidos'),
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

class _NewsSharesPage extends StatefulWidget {
  const _NewsSharesPage({required this.center, required this.gateway});

  final UuidValue center;
  final NewsSharingGateway gateway;

  @override
  State<_NewsSharesPage> createState() => _NewsSharesPageState();
}

class _NewsSharesPageState extends State<_NewsSharesPage> {
  late Future<List<PendingNewsShare>> _pending = _load();
  bool _busy = false;

  Future<List<PendingNewsShare>> _load() =>
      widget.gateway.pendingShares(widget.center);

  Future<void> _decide(PendingNewsShare share, bool approved) async {
    if (_busy) return;
    setState(() => _busy = true);
    try {
      await widget.gateway.decideShare(widget.center, share, approved);
    } on Exception {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
            content: Text('Não foi possível decidir este compartilhamento.'),
          ),
        );
      }
    } finally {
      if (mounted) {
        setState(() {
          _busy = false;
          _pending = _load();
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('Compartilhamentos recebidos')),
    body: FutureBuilder(
      future: _pending,
      builder: (context, snapshot) {
        if (snapshot.connectionState != ConnectionState.done) {
          return const Center(child: CircularProgressIndicator());
        }
        if (snapshot.hasError) {
          return Center(
            child: TextButton(
              onPressed: () => setState(() {
                _pending = _load();
              }),
              child: const Text('Tentar novamente'),
            ),
          );
        }
        final shares = snapshot.requireData;
        if (shares.isEmpty) {
          return const Center(child: Text('Nenhum compartilhamento pendente.'));
        }
        return ListView(
          children: [
            for (final share in shares)
              ExpansionTile(
                key: ValueKey(share.id),
                title: Text(share.title),
                subtitle: Text(share.source),
                children: [
                  Padding(
                    padding: const EdgeInsets.all(16),
                    child: SelectableText(share.body),
                  ),
                  Wrap(
                    spacing: 8,
                    children: [
                      OutlinedButton(
                        onPressed: _busy ? null : () => _decide(share, false),
                        child: const Text('Rejeitar'),
                      ),
                      FilledButton(
                        onPressed: _busy ? null : () => _decide(share, true),
                        child: const Text('Exibir no mural'),
                      ),
                    ],
                  ),
                ],
              ),
          ],
        );
      },
    ),
  );
}
