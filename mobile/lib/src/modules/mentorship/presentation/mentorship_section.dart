/// Histórico e ações de apadrinhamento do CA selecionado.
library;

import 'package:flutter/material.dart';

import '../application/models/open_program.dart';

/// Abre as operações autorizadas e mostra os programas anteriores do CA.
class MentorshipSection extends StatefulWidget {
  const MentorshipSection({
    super.key,
    required this.loadHistory,
    this.participation,
    this.management,
    this.createProgram,
  });

  final Future<List<OpenProgram>> Function() loadHistory;
  final WidgetBuilder? participation;
  final WidgetBuilder? management;
  final WidgetBuilder? createProgram;

  @override
  State<MentorshipSection> createState() => _MentorshipSectionState();
}

class _MentorshipSectionState extends State<MentorshipSection> {
  late var _history = widget.loadHistory();

  Future<void> _open(String title, WidgetBuilder build) async {
    await Navigator.of(context).push<void>(
      MaterialPageRoute(
        builder: (context) => Scaffold(
          appBar: AppBar(title: Text(title)),
          body: Builder(builder: build),
        ),
      ),
    );
    if (mounted) setState(() => _history = widget.loadHistory());
  }

  @override
  Widget build(BuildContext context) {
    final dates = MaterialLocalizations.of(context);
    return ListView(
      key: const PageStorageKey('mentorship-history'),
      padding: const EdgeInsets.all(16),
      children: [
        if (widget.createProgram case final create?)
          FilledButton.icon(
            onPressed: () => _open('Novo apadrinhamento', create),
            icon: const Icon(Icons.add),
            label: const Text('Iniciar apadrinhamento'),
          ),
        if (widget.management case final management?)
          ListTile(
            leading: const Icon(Icons.settings_outlined),
            title: const Text('Gerenciar apadrinhamento'),
            trailing: const Icon(Icons.chevron_right),
            onTap: () => _open('Gestão de apadrinhamento', management),
          ),
        if (widget.participation case final participation?)
          ListTile(
            leading: const Icon(Icons.group_add_outlined),
            title: const Text('Inscrições'),
            trailing: const Icon(Icons.chevron_right),
            onTap: () => _open('Inscrições', participation),
          ),
        Padding(
          padding: const EdgeInsets.only(top: 12),
          child: Text(
            'Histórico',
            style: Theme.of(context).textTheme.titleMedium,
          ),
        ),
        FutureBuilder(
          future: _history,
          builder: (context, snapshot) {
            if (snapshot.connectionState != ConnectionState.done) {
              return const LinearProgressIndicator();
            }
            if (snapshot.hasError) {
              return TextButton(
                onPressed: () =>
                    setState(() => _history = widget.loadHistory()),
                child: const Text('Tentar carregar o histórico novamente'),
              );
            }
            final programs = snapshot.requireData;
            if (programs.isEmpty) {
              return const ListTile(
                title: Text('Nenhum programa anterior neste CA.'),
              );
            }
            return Column(
              children: [
                for (final program in programs)
                  ListTile(
                    title: Text(program.name),
                    subtitle: Text(
                      program.endsAt != null
                          ? '${dates.formatCompactDate(program.startsAt.toLocal())} – ${dates.formatCompactDate(program.endsAt!.toLocal())}'
                          : 'Início em ${dates.formatCompactDate(program.startsAt.toLocal())}',
                    ),
                  ),
              ],
            );
          },
        ),
      ],
    );
  }
}
