/// Exibe os mandatos anteriores e seus integrantes no Centro Acadêmico.
library;

import 'package:flutter/material.dart';

import '../application/current_mandate.dart';

/// Consulta o histórico ao abrir a tela e permite repetir a consulta.
class MandateHistoryPage extends StatefulWidget {
  const MandateHistoryPage({super.key, required this.load});

  final Future<List<MandateHistoryEntry>> Function() load;

  @override
  State<MandateHistoryPage> createState() => _MandateHistoryPageState();
}

class _MandateHistoryPageState extends State<MandateHistoryPage> {
  late Future<List<MandateHistoryEntry>> _history = widget.load();

  @override
  Widget build(BuildContext context) => FutureBuilder(
    future: _history,
    builder: (context, snapshot) {
      if (snapshot.connectionState != ConnectionState.done) {
        return const Center(child: CircularProgressIndicator());
      }
      if (snapshot.hasError) {
        return Center(
          child: TextButton(
            onPressed: () => setState(() {
              _history = widget.load();
            }),
            child: const Text('Tentar carregar o histórico novamente'),
          ),
        );
      }
      final mandates = snapshot.requireData;
      if (mandates.isEmpty) {
        return const Center(child: Text('Nenhuma gestão anterior registrada.'));
      }
      final dates = MaterialLocalizations.of(context);
      return ListView(
        padding: const EdgeInsets.all(16),
        children: [
          for (final mandate in mandates)
            ExpansionTile(
              title: Text(mandate.title ?? 'Gestão anterior'),
              subtitle: Text(
                '${dates.formatCompactDate(mandate.startDate)} – '
                '${dates.formatCompactDate(mandate.endDate)}',
              ),
              children: [
                for (final member in mandate.members)
                  ListTile(
                    title: Text(member.name),
                    subtitle: Text(member.role),
                    trailing: switch (member.leftAt) {
                      final date? => Text(
                        'Saída em ${dates.formatCompactDate(date)}',
                      ),
                      null => null,
                    },
                  ),
                if (mandate.members.isEmpty)
                  const ListTile(title: Text('Nenhum integrante registrado.')),
              ],
            ),
        ],
      );
    },
  );
}
