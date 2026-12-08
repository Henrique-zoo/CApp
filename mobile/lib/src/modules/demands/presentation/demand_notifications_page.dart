/// Caixa de entrada de respostas e mudanças de status das demandas da conta.
library;

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../application/demands_controller.dart';
import '../application/ports/demands_gateway.dart';
import 'demand_detail_page.dart';
import 'demand_formatting.dart';

/// Mostra as notificações da conta e abre a demanda no CA de origem.
class DemandNotificationsPage extends StatefulWidget {
  const DemandNotificationsPage({
    super.key,
    required this.controller,
    this.controllerFor,
  });

  final DemandsController controller;
  final Future<DemandsController?> Function(UuidValue)? controllerFor;

  @override
  State<DemandNotificationsPage> createState() =>
      _DemandNotificationsPageState();
}

class _DemandNotificationsPageState extends State<DemandNotificationsPage> {
  static const _pageSize = 30;
  late Future<List<DemandNotification>> _page = _load();
  int _offset = 0;
  bool _opening = false;

  Future<List<DemandNotification>> _load() =>
      widget.controller.listNotifications(limit: _pageSize, offset: _offset);

  Future<void> _open(DemandNotification notification) async {
    if (_opening) return;
    setState(() => _opening = true);
    DemandsController? temporary;
    try {
      final current = widget.controller;
      if (notification.academicCenterId != current.academicCenterId) {
        temporary = await widget.controllerFor?.call(
          notification.academicCenterId,
        );
        if (!mounted) return;
        if (temporary == null) {
          _showFailure('O CA desta demanda está indisponível.');
          return;
        }
      }
      if (notification.readAt == null) {
        try {
          await current.markNotificationRead(notification.id);
        } on Exception {
          if (mounted) {
            _showFailure('Não foi possível marcar a notificação como lida.');
          }
        }
      }
      if (!mounted) return;
      await Navigator.of(context).push<void>(
        MaterialPageRoute(
          builder: (_) => DemandDetailPage(
            controller: temporary ?? current,
            demandId: notification.demandId,
          ),
        ),
      );
      if (mounted) _refresh();
    } on Exception {
      if (mounted) {
        _showFailure(
          'Não foi possível abrir o CA da demanda. Tente novamente.',
        );
      }
    } finally {
      temporary?.dispose();
      if (mounted) setState(() => _opening = false);
    }
  }

  void _refresh() {
    setState(() {
      _page = _load();
    });
  }

  void _showFailure(String message) =>
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(message)));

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
              onPressed: _refresh,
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
                onTap: _opening ? null : () => _open(notification),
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
