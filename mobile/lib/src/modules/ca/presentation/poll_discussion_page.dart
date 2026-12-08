/// Mensagens da discussão de uma consulta estudantil.
library;

import 'package:flutter/material.dart';

import '../application/student_polls.dart';

class PollDiscussionPage extends StatefulWidget {
  const PollDiscussionPage({super.key, required this.load, required this.send});

  final Future<List<StudentPollMessage>> Function() load;
  final Future<void> Function(String) send;

  @override
  State<PollDiscussionPage> createState() => _PollDiscussionPageState();
}

class _PollDiscussionPageState extends State<PollDiscussionPage> {
  late Future<List<StudentPollMessage>> _messages = widget.load();
  final _body = TextEditingController();
  bool _sending = false;

  void _reload() {
    setState(() {
      _messages = widget.load();
    });
  }

  Future<void> _send() async {
    final body = _body.text.trim();
    if (_sending || body.isEmpty) return;
    setState(() => _sending = true);
    try {
      await widget.send(body);
      if (!mounted) return;
      _body.clear();
      _reload();
    } on StudentPollFailure catch (failure) {
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(failure.message)));
      }
    } finally {
      if (mounted) setState(() => _sending = false);
    }
  }

  @override
  void dispose() {
    _body.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(
      title: const Text('Discussão da consulta'),
      actions: [
        IconButton(
          tooltip: 'Atualizar mensagens',
          icon: const Icon(Icons.refresh),
          onPressed: _reload,
        ),
      ],
    ),
    body: SafeArea(
      child: FutureBuilder(
        future: _messages,
        builder: (context, snapshot) {
          if (snapshot.connectionState != ConnectionState.done) {
            return const Center(child: CircularProgressIndicator());
          }
          if (snapshot.hasError) {
            final error = snapshot.error;
            return Center(
              child: Padding(
                padding: const EdgeInsets.all(20),
                child: Text(
                  error is StudentPollFailure
                      ? error.message
                      : 'Não foi possível abrir a discussão.',
                ),
              ),
            );
          }
          final messages = snapshot.requireData;
          return Column(
            children: [
              Expanded(
                child: messages.isEmpty
                    ? const Center(
                        child: Text('Nenhuma mensagem na discussão.'),
                      )
                    : ListView.builder(
                        reverse: true,
                        itemCount: messages.length,
                        itemBuilder: (context, index) => ListTile(
                          title: Text(messages[index].author),
                          subtitle: SelectableText(messages[index].body),
                        ),
                      ),
              ),
              Padding(
                padding: const EdgeInsets.all(12),
                child: TextField(
                  controller: _body,
                  enabled: !_sending,
                  maxLength: 1000,
                  maxLines: 3,
                  minLines: 1,
                  decoration: InputDecoration(
                    labelText: 'Mensagem',
                    suffixIcon: IconButton(
                      onPressed: _sending ? null : _send,
                      icon: const Icon(Icons.send_outlined),
                      tooltip: 'Enviar mensagem',
                    ),
                  ),
                ),
              ),
            ],
          );
        },
      ),
    ),
  );
}
