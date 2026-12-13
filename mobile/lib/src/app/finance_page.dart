/// Lista de lançamentos publicados e formulário de prestação de contas.
library;

import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../modules/materials/materials.dart' show MaterialDevice, PdfSelection;

typedef FinancialRecord = ({
  String id,
  bool income,
  String description,
  int amountCents,
});

class FinancePage extends StatefulWidget {
  const FinancePage({
    super.key,
    required this.list,
    required this.download,
    required this.files,
    this.publish,
  });

  final Future<List<FinancialRecord>> Function() list;
  final Future<Uint8List> Function(String) download;
  final MaterialDevice files;
  final Future<void> Function(FinancialRecord, PdfSelection)? publish;

  @override
  State<FinancePage> createState() => _FinancePageState();
}

class _FinancePageState extends State<FinancePage> {
  late Future<List<FinancialRecord>> _entries = widget.list();
  String? _downloading;

  void _reload() {
    setState(() {
      _entries = widget.list();
    });
  }

  Future<void> _newEntry() async {
    await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (_) =>
            _FinancialEntryForm(files: widget.files, publish: widget.publish!),
      ),
    );
    if (mounted) _reload();
  }

  Future<void> _getDocument(FinancialRecord entry) async {
    if (_downloading != null) return;
    setState(() => _downloading = entry.id);

    try {
      final bytes = await widget.download(entry.id);
      if (!mounted) return;
      final saved = await widget.files.savePdf(
        'comprovante-${entry.id}.pdf',
        bytes,
      );
      if (mounted && saved) {
        ScaffoldMessenger.of(context)
            .showSnackBar(const SnackBar(content: Text('Comprovante salvo.')));
      }
    } on FormatException catch (error) {
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(error.message)));
      }
    } on Exception {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
            content: Text('Não foi possível salvar o comprovante.'),
          ),
        );
      }
    } finally {
      if (mounted) setState(() => _downloading = null);
    }
  }

  String _currency(int cents) =>
      'R\$ ${cents ~/ 100},${(cents % 100).toString().padLeft(2, '0')}';

  @override
  Widget build(BuildContext context) => FutureBuilder(
    future: _entries,
    builder: (context, snapshot) {
      if (snapshot.connectionState != ConnectionState.done) {
        return const Center(child: CircularProgressIndicator());
      }
      if (snapshot.hasError) {
        return Center(
          child: TextButton(
            onPressed: _reload,
            child: const Text('Tentar novamente'),
          ),
        );
      }
      final entries = snapshot.requireData;
      return ListView(
        padding: const EdgeInsets.all(16),
        children: [
          if (widget.publish != null)
            OutlinedButton(
              onPressed: _newEntry,
              child: const Text('Publicar lançamento'),
            ),
          if (entries.isEmpty)
            const ListTile(
              title: Text('Nenhum lançamento publicado neste CA.'),
            ),
          for (final entry in entries)
            ListTile(
              title: Text(entry.description),
              subtitle: Text(
                '${entry.income ? 'Receita' : 'Despesa'} · ${_currency(entry.amountCents)}',
              ),
              trailing: IconButton(
                tooltip: _downloading == entry.id
                    ? 'Baixando comprovante'
                    : 'Salvar comprovante',
                icon: _downloading == entry.id
                    ? const SizedBox.square(
                        dimension: 20,
                        child: CircularProgressIndicator(strokeWidth: 2),
                      )
                    : const Icon(Icons.download_outlined),
                onPressed: _downloading == null
                    ? () => _getDocument(entry)
                    : null,
              ),
            ),
        ],
      );
    },
  );
}

class _FinancialEntryForm extends StatefulWidget {
  const _FinancialEntryForm({required this.files, required this.publish});

  final MaterialDevice files;
  final Future<void> Function(FinancialRecord, PdfSelection) publish;

  @override
  State<_FinancialEntryForm> createState() => _FinancialEntryFormState();
}

class _FinancialEntryFormState extends State<_FinancialEntryForm> {
  final _id = const Uuid().v4();
  bool _income = true;
  bool _busy = false;
  String _description = '';
  String _value = '';
  PdfSelection? _pdf;
  String? _error;

  int? get _amount {
    final value = RegExp(r'^(\d{1,10})(?:[,.](\d{1,2}))?$')
        .firstMatch(_value.trim());
    if (value == null) return null;
    return int.parse(value[1]!) * 100 +
        int.parse((value[2] ?? '').padRight(2, '0'));
  }

  Future<void> _pickDocument() async {
    try {
      final selected = await widget.files.choosePdf();
      if (mounted && selected != null) setState(() => _pdf = selected);
    } on Exception {
      if (mounted) {
        setState(() => _error = 'Não foi possível abrir o seletor de PDF.');
      }
    }
  }

  Future<void> _publish() async {
    if (_busy) return;
    final pdf = _pdf;
    final amount = _amount;
    final description = _description.trim();
    if (description.isEmpty || amount == null || amount <= 0 || pdf == null) {
      setState(
        () => _error =
            'Informe a descrição, um valor positivo e o comprovante PDF.',
      );
      return;
    }
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await widget.publish((
        id: _id,
        income: _income,
        description: description,
        amountCents: amount,
      ), pdf);
      if (mounted) Navigator.pop(context, true);
    } on Exception {
      if (mounted) {
        setState(
          () => _error = 'Não foi possível publicar. Confira os dados ou atualize a lista.',
        );
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) => PopScope(
    canPop: !_busy,
    child: Scaffold(
      appBar: AppBar(title: const Text('Publicar lançamento')),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            SegmentedButton<bool>(
              segments: const [
                ButtonSegment(value: true, label: Text('Receita')),
                ButtonSegment(value: false, label: Text('Despesa')),
              ],
              selected: {_income},
              onSelectionChanged: _busy
                  ? null
                  : (selection) => setState(() => _income = selection.single),
            ),
            TextField(
              maxLength: 500,
              enabled: !_busy,
              decoration: const InputDecoration(labelText: 'Descrição'),
              onChanged: (value) => _description = value,
            ),
            TextField(
              enabled: !_busy,
              keyboardType: const TextInputType.numberWithOptions(
                decimal: true,
              ),
              decoration: const InputDecoration(
                labelText: 'Valor em reais',
                hintText: '150,00',
              ),
              onChanged: (value) => _value = value,
            ),
            OutlinedButton(
              onPressed: _busy ? null : _pickDocument,
              child: Text(_pdf?.name ?? 'Selecionar comprovante PDF'),
            ),
            if (_error case final error?) Text(error),
            FilledButton(
              onPressed: _busy ? null : _publish,
              child: Text(_busy ? 'Publicando…' : 'Publicar'),
            ),
          ],
        ),
      ),
    ),
  );
}
