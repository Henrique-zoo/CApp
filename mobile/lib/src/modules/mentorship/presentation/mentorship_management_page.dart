/// Integra configuração, inscrições e pareamento na gestão do CA selecionado.
library;

import 'package:flutter/material.dart';

import '../application/models/mentorship_program.dart';
import '../application/pairing_service.dart';
import '../application/participation_service.dart';
import '../application/program_configuration_service.dart';
import 'manual_pairing_page.dart';
import 'participants_management_page.dart';
import 'program_configuration_page.dart';

/// Lista os programas que a gestão pode abrir sem conhecer seus identificadores.
class MentorshipManagementPage extends StatefulWidget {
  const MentorshipManagementPage({
    super.key,
    required this.caId,
    required this.configuration,
    required this.participation,
    required this.pairing,
  });

  final String caId;
  final ProgramConfigurationService configuration;
  final ParticipationService participation;
  final PairingService pairing;

  @override
  State<MentorshipManagementPage> createState() =>
      _MentorshipManagementPageState();
}

class _MentorshipManagementPageState extends State<MentorshipManagementPage> {
  late Future<List<MentorshipProgram>> _programs = _load();

  Future<List<MentorshipProgram>> _load() =>
      widget.configuration.listPrograms(widget.caId);

  Future<void> _configure([MentorshipProgram? program]) async {
    await Navigator.of(context).push<void>(
      MaterialPageRoute(
        builder: (_) => Scaffold(
          appBar: AppBar(title: const Text('Configuração do programa')),
          body: ProgramConfigurationPage(
            service: widget.configuration,
            caId: widget.caId,
            programId: program?.id,
          ),
        ),
      ),
    );
    if (mounted) {
      setState(() {
        _programs = _load();
      });
    }
  }

  void _open(MentorshipProgram program, {required bool pairing}) {
    Navigator.of(context).push<void>(
      MaterialPageRoute(
        builder: (_) => Scaffold(
          appBar: AppBar(
            title: Text(pairing ? 'Formar pares' : 'Participantes'),
          ),
          body: pairing
              ? ManualPairingPage(
                  pairing: widget.pairing,
                  participation: widget.participation,
                  programId: program.id,
                  mentorsPerMentee: program.configuration.mentorsPerMentee,
                )
              : ParticipantsManagementPage(
                  service: widget.participation,
                  programId: program.id,
                ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) => FutureBuilder(
    future: _programs,
    builder: (context, snapshot) {
      if (snapshot.connectionState == ConnectionState.waiting) {
        return const Center(child: CircularProgressIndicator());
      }
      if (snapshot.hasError) {
        return Center(
          child: TextButton(
            onPressed: () => setState(() {
              _programs = _load();
            }),
            child: const Text('Tentar carregar os programas novamente'),
          ),
        );
      }

      return ListView(
        children: [
          ListTile(
            leading: const Icon(Icons.add),
            title: const Text('Criar programa'),
            onTap: _configure,
          ),
          for (final program in snapshot.requireData)
            ExpansionTile(
              title: Text(program.configuration.name),
              children: [
                ListTile(
                  title: const Text('Configuração'),
                  onTap: () => _configure(program),
                ),
                ListTile(
                  title: const Text('Participantes'),
                  onTap: () => _open(program, pairing: false),
                ),
                ListTile(
                  title: const Text('Formar pares'),
                  onTap: () => _open(program, pairing: true),
                ),
              ],
            ),
        ],
      );
    },
  );
}
