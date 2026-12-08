/// Seleção de um CA no cadastro e na navegação da conta.
///
/// O painel e a busca em tela inteira carregam uma página por vez. Avançar
/// mantém os resultados anteriores e trocar o termo reinicia na primeira
/// página. A escolha volta ao chamador do cadastro ou da navegação.
library;

import 'dart:async';

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../application/ports/account_gateway.dart';

/// Abre a lista de CAs e retorna a opção confirmada pelo usuário.
///
/// [load] consulta uma página da instituição da conta. [selectedId] identifica
/// o contexto atual. [suggestCourse] indica os CAs que representam o curso.
/// Quando [onCreate] é fornecido, o painel oferece a criação após a lista.
/// Fechar o painel ou a busca com Voltar retorna nulo.
Future<AcademicCenterOption?> showAcademicCenterPicker(
  BuildContext context, {
  required Future<List<AcademicCenterOption>> Function(
    String, {
    required int page,
    required int limit,
  })
  load,
  UuidValue? selectedId,
  bool suggestCourse = false,
  Future<void> Function()? onCreate,
}) async {
  final result = await showModalBottomSheet<Object>(
    context: context,
    isScrollControlled: true,
    showDragHandle: true,
    builder: (context) => FractionallySizedBox(
      heightFactor: .68,
      child: SafeArea(
        child: Padding(
          padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
          child: Column(
            children: [
              Align(
                alignment: Alignment.centerLeft,
                child: Text(
                  suggestCourse
                      ? 'Centro Acadêmico favorito'
                      : 'Centros Acadêmicos',
                  style: Theme.of(context).textTheme.titleLarge,
                ),
              ),
              const SizedBox(height: 12),
              TextField(
                key: const ValueKey('open-academic-center-search'),
                readOnly: true,
                onTap: () => Navigator.pop(context, _PickerAction.search),
                decoration: const InputDecoration(
                  labelText: 'Buscar por nome ou sigla',
                  prefixIcon: Icon(Icons.search),
                  border: OutlineInputBorder(),
                ),
              ),
              Expanded(
                child: _CenterResults(
                  load: load,
                  selectedId: selectedId,
                  suggestCourse: suggestCourse,
                  onSelect: (option) => Navigator.pop(context, option),
                ),
              ),
              if (onCreate != null) ...[
                const Divider(height: 1),
                ListTile(
                  leading: const Icon(Icons.add),
                  title: const Text('Criar CA'),
                  onTap: () => Navigator.pop(context, _PickerAction.create),
                ),
              ],
            ],
          ),
        ),
      ),
    ),
  );

  if (result == _PickerAction.create && context.mounted) {
    await onCreate?.call();
    return null;
  }
  if (result == _PickerAction.search && context.mounted) {
    return Navigator.of(context).push<AcademicCenterOption>(
      MaterialPageRoute(
        fullscreenDialog: true,
        builder: (context) => _SearchPage(
          load: load,
          selectedId: selectedId,
          suggestCourse: suggestCourse,
        ),
      ),
    );
  }
  if (result case final AcademicCenterOption option) return option;
  return null;
}

enum _PickerAction { search, create }

class _SearchPage extends StatefulWidget {
  const _SearchPage({
    required this.load,
    required this.selectedId,
    required this.suggestCourse,
  });

  final Future<List<AcademicCenterOption>> Function(
    String, {
    required int page,
    required int limit,
  })
  load;
  final UuidValue? selectedId;
  final bool suggestCourse;

  @override
  State<_SearchPage> createState() => _SearchPageState();
}

class _SearchPageState extends State<_SearchPage> {
  String _query = '';
  Timer? _debounce;

  @override
  void dispose() {
    _debounce?.cancel();
    super.dispose();
  }

  void _search(String value) {
    _debounce?.cancel();
    setState(() => _query = value.trim());
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('Buscar Centro Acadêmico')),
    body: SafeArea(
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 16),
        child: Column(
          children: [
            TextField(
              autofocus: true,
              textInputAction: TextInputAction.search,
              onChanged: (value) {
                _debounce?.cancel();
                _debounce = Timer(
                  const Duration(milliseconds: 250),
                  () => _search(value),
                );
              },
              onSubmitted: _search,
              decoration: const InputDecoration(
                labelText: 'Buscar por nome ou sigla',
                prefixIcon: Icon(Icons.search),
                border: OutlineInputBorder(),
              ),
            ),
            Expanded(
              child: _CenterResults(
                key: ValueKey(_query),
                load: widget.load,
                query: _query,
                selectedId: widget.selectedId,
                suggestCourse: widget.suggestCourse,
                onSelect: (option) => Navigator.pop(context, option),
              ),
            ),
          ],
        ),
      ),
    ),
  );
}

class _CenterResults extends StatefulWidget {
  const _CenterResults({
    super.key,
    required this.load,
    required this.selectedId,
    required this.suggestCourse,
    required this.onSelect,
    this.query = '',
  });

  final Future<List<AcademicCenterOption>> Function(
    String, {
    required int page,
    required int limit,
  })
  load;
  final UuidValue? selectedId;
  final bool suggestCourse;
  final ValueChanged<AcademicCenterOption> onSelect;
  final String query;

  @override
  State<_CenterResults> createState() => _CenterResultsState();
}

class _CenterResultsState extends State<_CenterResults> {
  static const _pageSize = 20;

  final _centers = <AcademicCenterOption>[];
  final _scroll = ScrollController(keepScrollOffset: false);
  int _nextPage = 1;
  bool _hasMore = true;
  bool _loading = false;
  bool _failed = false;

  @override
  void initState() {
    super.initState();
    _scroll.addListener(_onScroll);
    unawaited(_loadNextPage());
  }

  @override
  void dispose() {
    _scroll.dispose();
    super.dispose();
  }

  void _onScroll() {
    if (_failed || !_scroll.hasClients) return;

    final position = _scroll.position;
    if (!position.hasContentDimensions) return;

    if (position.extentAfter <= position.viewportDimension * 0.5) {
      unawaited(_loadNextPage());
    }
  }

  Future<void> _loadNextPage() async {
    if (_loading || !_hasMore) return;

    setState(() {
      _loading = true;
      _failed = false;
    });

    try {
      final centers = await widget.load(
        widget.query,
        page: _nextPage,
        limit: _pageSize,
      );
      if (!mounted) return;

      setState(() {
        _centers.addAll(centers);
        _nextPage++;
        _hasMore = centers.length == _pageSize;
        _loading = false;
      });

      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _onScroll();
      });
    } catch (_) {
      if (!mounted) return;

      setState(() {
        _failed = true;
        _loading = false;
      });
    }
  }

  Widget _pageControl() => Center(
    child: _loading
        ? const Padding(
            padding: EdgeInsets.all(12),
            child: CircularProgressIndicator(),
          )
        : TextButton(
            onPressed: _loadNextPage,
            child: Text('Tentar buscar novamente'),
          ),
  );

  @override
  Widget build(BuildContext context) {
    if (_centers.isEmpty) {
      return _hasMore
          ? _pageControl()
          : const Center(child: Text('Nenhum CA encontrado.'));
    }

    return ListView.builder(
      controller: _scroll,
      keyboardDismissBehavior: ScrollViewKeyboardDismissBehavior.onDrag,
      itemCount: _centers.length + ((_loading || _failed) ? 1 : 0),
      itemBuilder: (context, index) {
        if (index == _centers.length) return _pageControl();

        final center = _centers[index];
        final selected = center.id == widget.selectedId;
        final suggested = widget.suggestCourse && center.representsCourse;
        return ListTile(
          title: Text(center.name),
          subtitle: suggested
              ? const Text('Representa seu curso')
              : center.acronym == null
              ? null
              : Text(center.acronym!),
          selected: selected,
          trailing: selected ? const Icon(Icons.check) : null,
          onTap: () => widget.onSelect(center),
        );
      },
    );
  }
}
