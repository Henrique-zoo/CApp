/// Caixa de entrada de respostas e mudanças de status das demandas da conta.
library;

import 'package:flutter/material.dart';

import '../application/demands_controller.dart';
import '../application/ports/demands_gateway.dart';
import 'demand_detail_page.dart';
import 'demand_formatting.dart';

/// Mostra as notificações persistidas e abre demandas do contexto atual.
class DemandNotificationsPage extends StatefulWidget {
  const DemandNotificationsPage({super.key, required this.controller});

  final DemandsController controller;

  @override
  State<DemandNotificationsPage> createState() =>
      _DemandNotificationsPageState();
}

class _DemandNotificationsPageState extends State<DemandNotificationsPage> {
  static const _pageSize = 30;
  late Future<List<DemandNotification>> _page = _load();
  int _offset = 0;

  Future<List<DemandNotification>> _load() =>
      widget.controller.listNotifications(limit: _pageSize, offset: _offset);

  Future<void> _open(DemandNotification notification) async {
    try {
      if (notification.readAt == null) {
        await widget.controller.markNotificationRead(notification.id);
      }
    } on Exception {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Não foi possível marcar a notificação como lida.'),
        ),
      );
      return;
    }

    if (!mounted) return;
    setState(() => _page = _load());
    if (notification.academicCenterId != widget.controller.academicCenterId) {
      await showDialog<void>(
        context: context,
        builder: (context) => AlertDialog(
          title: Text(notification.title),
          content: Text(notification.message),
          actions: [
            TextButton(
              onPressed: () => Navigator.of(context).pop(),
              child: const Text('Fechar'),
            ),
          ],
        ),
      );
      return;
    }

    await Navigator.of(context).push<void>(
      MaterialPageRoute(
        builder: (_) => DemandDetailPage(
          controller: widget.controller,
          demandId: notification.demandId,
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('Notificações de demandas')),
    body: FutureBuilder(
      future: _page,
      builder: (context, snapshot) {
        if (snapshot.connectionState == ConnectionState.waiting) {
          return const Center(child: CircularProgressIndicator());
        }
        if (snapshot.hasError) {
          return Center(
            child: TextButton(
              onPressed: () => setState(() => _page = _load()),
              child: const Text('Tentar novamente'),
            ),
          );
        }

        final notifications = snapshot.requireData;
        return ListView(
          children: [
            if (notifications.isEmpty)
              const ListTile(title: Text('Nenhuma notificação nesta página.')),
            for (final notification in notifications)
              ListTile(
                leading: Icon(
                  notification.readAt == null
                      ? Icons.notifications_active_outlined
                      : Icons.notifications_none,
                ),
                title: Text(notification.title),
                subtitle: Text(
                  '${notification.message}\n${formatDemandDate(notification.createdAt, includeTime: true)}',
                ),
                onTap: () => _open(notification),
              ),
            if (_offset > 0 || notifications.length == _pageSize)
              Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  TextButton(
                    onPressed: _offset == 0
                        ? null
                        : () => setState(() {
                            _offset -= _pageSize;
                            _page = _load();
                          }),
                    child: const Text('Anterior'),
                  ),
                  TextButton(
                    onPressed: notifications.length < _pageSize
                        ? null
                        : () => setState(() {
                            _offset += _pageSize;
                            _page = _load();
                          }),
                    child: const Text('Próxima'),
                  ),
                ],
              ),
          ],
        );
      },
    ),
  );
}
