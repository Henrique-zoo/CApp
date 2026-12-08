/// Tela de listagem da agenda de eventos por Centro Acadêmico ativo (#95, #96, #99 e #87).
///
/// Apresenta o contexto do CA ativo (com seletor quando múltiplos CAs estiverem
/// disponíveis), estados de carregamento, erro com botão de nova tentativa,
/// lista vazia, cartões resumidos que navegam para [EventDetailPage] e —
/// exclusivamente para gestores autorizados no CA ativo — ações de criação,
/// edição e publicação direta de rascunhos.
library;

import 'dart:async';

import 'package:flutter/material.dart';

import '../../../presentation/presentation.dart';
import '../events.dart';
import 'event_detail_page.dart';
import 'event_form_page.dart';

/// Página principal da agenda de eventos do Centro Acadêmico ativo.
class EventsSchedulePage extends StatefulWidget {
  const EventsSchedulePage({
    super.key,
    required this.controller,
    this.autoLoadOnInit = true,
  });

  /// Controlador que coordena o CA ativo, consulta e gestão dos eventos.
  final EventsScheduleController controller;

  /// Inicia automaticamente a consulta dos eventos ao montar a página.
  final bool autoLoadOnInit;

  @override
  State<EventsSchedulePage> createState() => _EventsSchedulePageState();
}

class _EventsSchedulePageState extends State<EventsSchedulePage> {
  @override
  void initState() {
    super.initState();
    if (widget.autoLoadOnInit) {
      unawaited(widget.controller.loadEvents());
    }
  }

  @override
  void didUpdateWidget(covariant EventsSchedulePage oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (!identical(oldWidget.controller, widget.controller) &&
        widget.autoLoadOnInit) {
      unawaited(widget.controller.loadEvents());
    }
  }

  void _showSnackBar(String message, {bool isError = false}) {
    final messenger = ScaffoldMessenger.maybeOf(context);
    if (messenger == null) return;
    final colors = Theme.of(context).colorScheme;
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(
        SnackBar(
          content: Text(
            message,
            style: isError ? TextStyle(color: colors.onErrorContainer) : null,
          ),
          backgroundColor: isError ? colors.errorContainer : null,
        ),
      );
  }

  void _openEventDetail(PublishedEvent event) {
    Navigator.of(context).push<void>(
      MaterialPageRoute(
        builder: (_) => EventDetailPage(
          controller: widget.controller,
          eventId: event.id,
          initialEvent: event,
        ),
      ),
    );
  }

  Future<void> _openCreateEventForm({bool proposing = false}) async {
    final created = await Navigator.of(context).push<PublishedEvent>(
      MaterialPageRoute(
        builder: (_) =>
            EventFormPage(controller: widget.controller, proposing: proposing),
      ),
    );
    if (!mounted || created == null) return;
    _showSnackBar(
      proposing
          ? 'Proposta de evento enviada para homologação.'
          : created.isPublished
          ? 'Evento "${created.title}" publicado na agenda.'
          : 'Evento "${created.title}" salvo como rascunho.',
    );
  }

  Future<void> _openEditEventForm(PublishedEvent event) async {
    final updated = await Navigator.of(context).push<PublishedEvent>(
      MaterialPageRoute(
        builder: (_) =>
            EventFormPage(controller: widget.controller, initialEvent: event),
      ),
    );
    if (!mounted || updated == null) return;
    _showSnackBar('Evento "${updated.title}" atualizado.');
  }

  Future<void> _publishDraft(PublishedEvent event) async {
    try {
      final published = await widget.controller.publishEventDirectly(event.id);
      if (!mounted) return;
      _showSnackBar('Evento "${published.title}" publicado na agenda.');
    } on EventQueryException catch (failure) {
      if (!mounted) return;
      _showSnackBar(failure.message, isError: true);
    } catch (_) {
      if (!mounted) return;
      _showSnackBar('Não foi possível publicar o evento.', isError: true);
    }
  }

  Widget _buildActiveCaHeader(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final centers = widget.controller.academicCenters;
    final activeCa = widget.controller.activeAcademicCenter;
    final canManage = widget.controller.canManageActiveAcademicCenter;

    if (activeCa == null) {
      return const SizedBox.shrink();
    }

    return Padding(
      padding: const EdgeInsets.fromLTRB(24, 20, 24, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Icon(
                Icons.account_balance_outlined,
                color: colors.primary,
                size: 20,
              ),
              const SizedBox(width: 10),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      'Centro Acadêmico ativo',
                      style: theme.textTheme.labelSmall?.copyWith(
                        color: colors.onSurfaceVariant,
                      ),
                    ),
                    const SizedBox(height: 2),
                    if (centers.length > 1)
                      DropdownButtonHideUnderline(
                        child: DropdownButton<AcademicCenterContext>(
                          key: const ValueKey('active-ca-selector'),
                          isDense: true,
                          value: activeCa,
                          items: centers
                              .map(
                                (ca) => DropdownMenuItem<AcademicCenterContext>(
                                  value: ca,
                                  child: Text(
                                    ca.displayLabel,
                                    style: theme.textTheme.titleMedium
                                        ?.copyWith(fontWeight: FontWeight.w600),
                                  ),
                                ),
                              )
                              .toList(growable: false),
                          onChanged: widget.controller.isLoading
                              ? null
                              : (selected) {
                                  if (selected != null &&
                                      selected != activeCa) {
                                    unawaited(
                                      widget.controller.selectAcademicCenter(
                                        selected,
                                      ),
                                    );
                                  }
                                },
                        ),
                      )
                    else
                      Text(
                        activeCa.displayLabel,
                        style: theme.textTheme.titleMedium?.copyWith(
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                  ],
                ),
              ),
              IconButton(
                tooltip: 'Atualizar eventos',
                onPressed: widget.controller.isLoading
                    ? null
                    : () => unawaited(widget.controller.loadEvents()),
                icon: const Icon(Icons.refresh),
              ),
            ],
          ),
          if (canManage) ...[
            const SizedBox(height: 12),
            Align(
              alignment: Alignment.centerRight,
              child: FilledButton.icon(
                key: const ValueKey('create-event-button'),
                onPressed: widget.controller.isSavingEvent
                    ? null
                    : _openCreateEventForm,
                icon: const Icon(Icons.add),
                label: const Text('Novo evento'),
              ),
            ),
          ],
          if (widget.controller.canProposeInActiveAcademicCenter) ...[
            const SizedBox(height: 12),
            Align(
              alignment: Alignment.centerRight,
              child: OutlinedButton(
                onPressed: widget.controller.isSavingEvent
                    ? null
                    : () => _openCreateEventForm(proposing: true),
                child: const Text('Propor evento'),
              ),
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildEventList(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final controller = widget.controller;
    final events = controller.events;
    final drafts = controller.draftEvents;
    final canManage = controller.canManageActiveAcademicCenter;

    return RefreshIndicator(
      onRefresh: controller.loadEvents,
      child: ListView(
        padding: const EdgeInsets.fromLTRB(24, 12, 24, 24),
        children: [
          if (canManage && drafts.isNotEmpty) ...[
            Text(
              'Rascunhos e pendentes',
              style: theme.textTheme.titleSmall?.copyWith(
                color: colors.onSurfaceVariant,
                fontWeight: FontWeight.w600,
              ),
            ),
            const SizedBox(height: 8),
            for (final draft in drafts) ...[
              EventSummaryCard(
                key: ValueKey('event-card-${draft.id.uuid}'),
                event: draft,
                onTap: () => _openEventDetail(draft),
                showStatusBadge: true,
                onEdit: controller.isSavingEvent
                    ? null
                    : () => _openEditEventForm(draft),
                onPublish: draft.isDraft && !controller.isSavingEvent
                    ? () => _publishDraft(draft)
                    : null,
              ),
              const SizedBox(height: 12),
            ],
            if (events.isNotEmpty) ...[
              const SizedBox(height: 8),
              Text(
                'Agenda publicada',
                style: theme.textTheme.titleSmall?.copyWith(
                  color: colors.onSurfaceVariant,
                  fontWeight: FontWeight.w600,
                ),
              ),
              const SizedBox(height: 8),
            ],
          ],
          for (var i = 0; i < events.length; i++) ...[
            EventSummaryCard(
              key: ValueKey('event-card-${events[i].id.uuid}'),
              event: events[i],
              isRegistered: controller.isRegisteredIn(events[i].id),
              onTap: () => _openEventDetail(events[i]),
              onEdit: canManage && !controller.isSavingEvent
                  ? () => _openEditEventForm(events[i])
                  : null,
            ),
            if (i < events.length - 1) const SizedBox(height: 12),
          ],
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.controller,
      builder: (context, _) {
        final controller = widget.controller;
        final events = controller.events;
        final drafts = controller.draftEvents;
        final error = controller.error;
        final hasAnyEvent =
            events.isNotEmpty ||
            (controller.canManageActiveAcademicCenter && drafts.isNotEmpty);

        return SafeArea(
          child: Center(
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 640),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  _buildActiveCaHeader(context),
                  Expanded(
                    child: controller.isLoading
                        ? const Center(
                            child: CircularProgressIndicator(
                              semanticsLabel: 'Carregando agenda de eventos',
                            ),
                          )
                        : error != null
                        ? Center(
                            child: Padding(
                              padding: const EdgeInsets.all(24),
                              child: Column(
                                mainAxisSize: MainAxisSize.min,
                                children: [
                                  WarningBox(message: error.message),
                                  const SizedBox(height: 16),
                                  FilledButton.icon(
                                    onPressed: () =>
                                        unawaited(controller.loadEvents()),
                                    icon: const Icon(Icons.refresh),
                                    label: const Text('Tentar novamente'),
                                  ),
                                ],
                              ),
                            ),
                          )
                        : !hasAnyEvent
                        ? Center(
                            child: Padding(
                              padding: const EdgeInsets.all(24),
                              child: Column(
                                mainAxisSize: MainAxisSize.min,
                                children: [
                                  Icon(
                                    Icons.event_busy_outlined,
                                    size: 48,
                                    color: Theme.of(context)
                                        .colorScheme
                                        .onSurfaceVariant,
                                  ),
                                  const SizedBox(height: 16),
                                  Text(
                                    'Não há eventos publicados.',
                                    textAlign: TextAlign.center,
                                    style: Theme.of(context)
                                        .textTheme
                                        .titleMedium
                                        ?.copyWith(fontWeight: FontWeight.w600),
                                  ),
                                  const SizedBox(height: 8),
                                  Text(
                                    'Quando o Centro Acadêmico publicar novas atividades, elas aparecerão nesta agenda.',
                                    textAlign: TextAlign.center,
                                    style: Theme.of(context)
                                        .textTheme
                                        .bodyMedium
                                        ?.copyWith(
                                          color: Theme.of(context)
                                              .colorScheme
                                              .onSurfaceVariant,
                                        ),
                                  ),
                                ],
                              ),
                            ),
                          )
                        : _buildEventList(context),
                  ),
                ],
              ),
            ),
          ),
        );
      },
    );
  }
}

/// Cartão de resumo de um evento na listagem da agenda do CA.
class EventSummaryCard extends StatelessWidget {
  const EventSummaryCard({
    super.key,
    required this.event,
    required this.onTap,
    this.isRegistered = false,
    this.showStatusBadge = false,
    this.onEdit,
    this.onPublish,
  });

  final PublishedEvent event;
  final VoidCallback onTap;
  final bool isRegistered;
  final bool showStatusBadge;
  final VoidCallback? onEdit;
  final VoidCallback? onPublish;

  String? _buildSpotsLabel() {
    if (!event.requiresRegistration) {
      return null;
    }
    final maxCapacity = event.maxCapacity;
    if (maxCapacity == null) {
      return 'Vagas ilimitadas';
    }
    if (event.isFull) {
      return 'Lotado';
    }
    final remaining = event.effectiveRemainingSpots ?? maxCapacity;
    return '$remaining de $maxCapacity vagas disponíveis';
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final spotsLabel = _buildSpotsLabel();

    return Card(
      color: colors.surfaceContainer,
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.all(20),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Expanded(
                    child: Text(
                      event.title,
                      style: theme.textTheme.titleMedium?.copyWith(
                        fontWeight: FontWeight.w700,
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  Icon(Icons.chevron_right, color: colors.onSurfaceVariant),
                ],
              ),
              const SizedBox(height: 12),
              Row(
                children: [
                  Icon(
                    Icons.calendar_today_outlined,
                    size: 16,
                    color: colors.primary,
                  ),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      formatEventDateTime(event.startsAt),
                      style: theme.textTheme.bodyMedium?.copyWith(
                        color: colors.onSurfaceVariant,
                      ),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 6),
              Row(
                children: [
                  Icon(Icons.place_outlined, size: 16, color: colors.primary),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      event.locationLabel,
                      style: theme.textTheme.bodyMedium?.copyWith(
                        color: colors.onSurfaceVariant,
                      ),
                    ),
                  ),
                ],
              ),
              if (spotsLabel != null || isRegistered || showStatusBadge) ...[
                const SizedBox(height: 10),
                Wrap(
                  spacing: 8,
                  runSpacing: 6,
                  children: [
                    if (showStatusBadge)
                      Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 10,
                          vertical: 4,
                        ),
                        decoration: BoxDecoration(
                          color: colors.secondaryContainer,
                          borderRadius: BorderRadius.circular(999),
                        ),
                        child: Text(
                          event.status.displayLabel,
                          style: theme.textTheme.labelSmall?.copyWith(
                            color: colors.onSecondaryContainer,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ),
                    if (spotsLabel != null)
                      Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 10,
                          vertical: 4,
                        ),
                        decoration: BoxDecoration(
                          color: event.isFull
                              ? colors.errorContainer
                              : colors.surfaceContainerHighest,
                          borderRadius: BorderRadius.circular(999),
                        ),
                        child: Text(
                          spotsLabel,
                          style: theme.textTheme.labelSmall?.copyWith(
                            color: event.isFull
                                ? colors.onErrorContainer
                                : colors.onSurfaceVariant,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ),
                    if (isRegistered)
                      Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 10,
                          vertical: 4,
                        ),
                        decoration: BoxDecoration(
                          color: colors.primaryContainer,
                          borderRadius: BorderRadius.circular(999),
                        ),
                        child: Text(
                          'Inscrito',
                          style: theme.textTheme.labelSmall?.copyWith(
                            color: colors.onPrimaryContainer,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ),
                  ],
                ),
              ],
              if (onEdit != null || onPublish != null) ...[
                const SizedBox(height: 12),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  children: [
                    if (onEdit != null)
                      OutlinedButton.icon(
                        key: ValueKey(
                          'edit-event-card-button-${event.id.uuid}',
                        ),
                        onPressed: onEdit,
                        icon: const Icon(Icons.edit_outlined, size: 16),
                        label: const Text('Editar'),
                      ),
                    if (onPublish != null)
                      FilledButton.tonalIcon(
                        key: ValueKey('publish-draft-button-${event.id.uuid}'),
                        onPressed: onPublish,
                        icon: const Icon(Icons.publish_outlined, size: 16),
                        label: const Text('Publicar diretamente'),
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
}
