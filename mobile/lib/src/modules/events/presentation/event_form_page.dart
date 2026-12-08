/// Formulário de criação e edição de eventos pela gestão do Centro Acadêmico (#87, #89, #90 e #98).
///
/// Suporta:
/// - criação como rascunho ou publicação direta na agenda do CA ativo;
/// - edição de título, descrição, local, início, término, inscrição e limite opcional de vagas;
/// - validação local de campos obrigatórios, período (`término > início`) e limite positivo (`> 0`);
/// - exibição clara de erros da API (`403 Forbidden`, redução de vagas abaixo de inscritos, etc.).
library;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../../../presentation/presentation.dart';
import '../application/event_models.dart'
    show academicCenterVenue, academicCenterVenueLabel;
import '../events.dart';
import 'event_detail_page.dart';

/// Página de criação (quando [initialEvent] é `null`) ou edição de um evento do CA ativo.
class EventFormPage extends StatefulWidget {
  const EventFormPage({
    super.key,
    required this.controller,
    this.initialEvent,
    this.initialStartsAt,
    this.initialEndsAt,
    this.proposing = false,
  });

  /// Controlador da agenda e gestão de eventos do CA ativo.
  final EventsScheduleController controller;

  /// Evento existente quando a página é aberta em modo de edição.
  final PublishedEvent? initialEvent;
  final bool proposing;

  /// Data/hora inicial padrão opcional (útil em testes e pré-preenchimento).
  final DateTime? initialStartsAt;

  /// Data/hora de término padrão opcional (útil em testes e pré-preenchimento).
  final DateTime? initialEndsAt;

  bool get isEditing => initialEvent != null;

  @override
  State<EventFormPage> createState() => _EventFormPageState();
}

class _EventFormPageState extends State<EventFormPage> {
  final _formKey = GlobalKey<FormState>();
  late final TextEditingController _titleController;
  late final TextEditingController _descriptionController;
  late final TextEditingController _locationController;
  late final TextEditingController _maxCapacityController;

  late DateTime _startsAt;
  late DateTime _endsAt;
  late bool _requiresRegistration;
  late bool _publishDirectly;
  String? _periodError;
  String? _submissionError;

  @override
  void initState() {
    super.initState();
    final existing = widget.initialEvent;
    final defaultStart = _nextFullHour(DateTime.now().toUtc());

    _titleController = TextEditingController(text: existing?.title ?? '');
    _descriptionController = TextEditingController(
      text: existing?.description ?? '',
    );
    _locationController = TextEditingController(
      text: existing?.locationLabel ?? '',
    );
    _maxCapacityController = TextEditingController(
      text: existing?.maxCapacity?.toString() ?? '',
    );
    _startsAt = existing?.startsAt ?? widget.initialStartsAt ?? defaultStart;
    _endsAt =
        existing?.endsAt ??
        widget.initialEndsAt ??
        _startsAt.add(const Duration(hours: 2));
    _requiresRegistration = existing?.requiresRegistration ?? true;
    _publishDirectly = false;
  }

  @override
  void dispose() {
    _titleController.dispose();
    _descriptionController.dispose();
    _locationController.dispose();
    _maxCapacityController.dispose();
    super.dispose();
  }

  static DateTime _nextFullHour(DateTime now) => DateTime.utc(
    now.year,
    now.month,
    now.day,
    now.hour,
  ).add(const Duration(hours: 2));

  Future<void> _pickDateTime({required bool isStart}) async {
    final current = isStart ? _startsAt : _endsAt;
    final firstDate = DateTime.utc(2024);
    final lastDate = DateTime.utc(2035, 12, 31);

    final pickedDate = await showDatePicker(
      context: context,
      initialDate: current,
      firstDate: firstDate,
      lastDate: lastDate,
    );
    if (pickedDate == null || !mounted) return;

    final pickedTime = await showTimePicker(
      context: context,
      initialTime: TimeOfDay(hour: current.hour, minute: current.minute),
    );
    if (pickedTime == null || !mounted) return;

    final selected = DateTime.utc(
      pickedDate.year,
      pickedDate.month,
      pickedDate.day,
      pickedTime.hour,
      pickedTime.minute,
    );

    setState(() {
      if (isStart) {
        _startsAt = selected;
      } else {
        _endsAt = selected;
      }
      _periodError = EventFormValidator.validatePeriod(_startsAt, _endsAt);
      _submissionError = null;
    });
  }

  void _clearMaxCapacity() {
    setState(() {
      _maxCapacityController.clear();
      _submissionError = null;
    });
  }

  Future<void> _submit() async {
    final periodValidation = EventFormValidator.validatePeriod(
      _startsAt,
      _endsAt,
    );
    final fieldsValid = _formKey.currentState?.validate() ?? false;

    setState(() {
      _periodError = periodValidation;
      _submissionError = null;
    });

    if (!fieldsValid || periodValidation != null) {
      return;
    }

    final parsedCapacity = _requiresRegistration
        ? EventFormValidator.parseMaxCapacity(_maxCapacityController.text)
        : null;

    try {
      final PublishedEvent saved;
      final existing = widget.initialEvent;
      if (existing == null) {
        saved = await widget.controller.createEvent(
          CreateEventInput(
            title: _titleController.text.trim(),
            description: _descriptionController.text.trim(),
            location:
                _locationController.text.trim() == academicCenterVenueLabel
                ? academicCenterVenue
                : _locationController.text.trim(),
            startsAt: _startsAt,
            endsAt: _endsAt,
            publishDirectly: _publishDirectly,
            submitForReview: widget.proposing,
            requiresRegistration: _requiresRegistration,
            maxCapacity: parsedCapacity,
          ),
        );
      } else {
        saved = await widget.controller.updateEvent(
          existing.id,
          UpdateEventInput(
            title: _titleController.text.trim(),
            description: _descriptionController.text.trim(),
            location:
                _locationController.text.trim() == academicCenterVenueLabel
                ? academicCenterVenue
                : _locationController.text.trim(),
            startsAt: _startsAt,
            endsAt: _endsAt,
            requiresRegistration: _requiresRegistration,
            maxCapacity: parsedCapacity,
            updateMaxCapacity: true,
          ),
        );
      }

      if (!mounted) return;
      Navigator.of(context).pop(saved);
    } on EventQueryException catch (failure) {
      if (!mounted) return;
      setState(() {
        _submissionError = failure.message;
      });
    } catch (_) {
      if (!mounted) return;
      setState(() {
        _submissionError = widget.isEditing
            ? 'Não foi possível salvar as alterações do evento.'
            : 'Não foi possível criar o evento.';
      });
    }
  }

  Widget _buildDateTimeTile({
    required BuildContext context,
    required Key tileKey,
    required String label,
    required DateTime value,
    required VoidCallback? onTap,
  }) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;

    return InkWell(
      key: tileKey,
      onTap: onTap,
      borderRadius: BorderRadius.circular(12),
      child: InputDecorator(
        decoration: InputDecoration(
          labelText: label,
          prefixIcon: const Icon(Icons.schedule_outlined),
          suffixIcon: const Icon(Icons.edit_calendar_outlined),
          border: const OutlineInputBorder(),
        ),
        child: Text(
          formatEventDateTime(value),
          style: theme.textTheme.bodyLarge?.copyWith(color: colors.onSurface),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final activeCa = widget.controller.activeAcademicCenter;

    return ListenableBuilder(
      listenable: widget.controller,
      builder: (context, _) {
        final isSaving = widget.controller.isSavingEvent;

        return Scaffold(
          appBar: AppBar(
            title: Text(
              widget.isEditing
                  ? 'Editar evento'
                  : widget.proposing
                  ? 'Propor evento'
                  : 'Novo evento',
            ),
          ),
          body: SafeArea(
            child: SingleChildScrollView(
              padding: const EdgeInsets.all(24),
              child: Center(
                child: ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: 640),
                  child: Form(
                    key: _formKey,
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        if (activeCa != null) ...[
                          Row(
                            children: [
                              Icon(
                                Icons.account_balance_outlined,
                                size: 18,
                                color: colors.primary,
                              ),
                              const SizedBox(width: 8),
                              Expanded(
                                child: Text(
                                  activeCa.displayLabel,
                                  style: theme.textTheme.labelLarge?.copyWith(
                                    color: colors.primary,
                                  ),
                                ),
                              ),
                            ],
                          ),
                          const SizedBox(height: 16),
                        ],
                        if (_submissionError != null) ...[
                          WarningBox(
                            key: const ValueKey('event-form-error-box'),
                            message: _submissionError!,
                          ),
                          const SizedBox(height: 16),
                        ],
                        TextFormField(
                          key: const ValueKey('event-form-title-field'),
                          controller: _titleController,
                          enabled: !isSaving,
                          textInputAction: TextInputAction.next,
                          decoration: const InputDecoration(
                            labelText: 'Título do evento *',
                            hintText: 'Ex.: Semana Acadêmica de Computação',
                            border: OutlineInputBorder(),
                          ),
                          validator: EventFormValidator.validateTitle,
                        ),
                        const SizedBox(height: 16),
                        TextFormField(
                          key: const ValueKey('event-form-description-field'),
                          controller: _descriptionController,
                          enabled: !isSaving,
                          minLines: 3,
                          maxLines: 6,
                          decoration: const InputDecoration(
                            labelText: 'Descrição *',
                            hintText: 'Informe a programação, público-alvo e detalhes do evento',
                            border: OutlineInputBorder(),
                            alignLabelWithHint: true,
                          ),
                          validator: EventFormValidator.validateDescription,
                        ),
                        const SizedBox(height: 16),
                        TextFormField(
                          key: const ValueKey('event-form-location-field'),
                          controller: _locationController,
                          enabled: !isSaving,
                          textInputAction: TextInputAction.next,
                          decoration: InputDecoration(
                            labelText: 'Local *',
                            suffixIcon: IconButton(
                              tooltip: academicCenterVenueLabel,
                              icon: const Icon(Icons.apartment),
                              onPressed: isSaving
                                  ? null
                                  : () {
                                      _locationController.text =
                                          academicCenterVenueLabel;
                                    },
                            ),
                            hintText:
                                'Ex.: Auditório da Faculdade de Tecnologia',
                            prefixIcon: const Icon(Icons.place_outlined),
                            border: const OutlineInputBorder(),
                          ),
                          validator: EventFormValidator.validateLocation,
                        ),
                        const SizedBox(height: 20),
                        Text(
                          'Período do evento',
                          style: theme.textTheme.titleSmall?.copyWith(
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                        const SizedBox(height: 12),
                        _buildDateTimeTile(
                          context: context,
                          tileKey: const ValueKey('event-form-start-picker'),
                          label: 'Início *',
                          value: _startsAt,
                          onTap: isSaving
                              ? null
                              : () => _pickDateTime(isStart: true),
                        ),
                        const SizedBox(height: 12),
                        _buildDateTimeTile(
                          context: context,
                          tileKey: const ValueKey('event-form-end-picker'),
                          label: 'Término *',
                          value: _endsAt,
                          onTap: isSaving
                              ? null
                              : () => _pickDateTime(isStart: false),
                        ),
                        if (_periodError != null) ...[
                          const SizedBox(height: 8),
                          Text(
                            _periodError!,
                            key: const ValueKey('event-form-period-error'),
                            style: theme.textTheme.bodySmall?.copyWith(
                              color: colors.error,
                            ),
                          ),
                        ],
                        const SizedBox(height: 20),
                        Card(
                          color: colors.surfaceContainer,
                          child: Padding(
                            padding: const EdgeInsets.all(16),
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.stretch,
                              children: [
                                SwitchListTile(
                                  key: const ValueKey(
                                    'event-form-requires-registration-switch',
                                  ),
                                  contentPadding: EdgeInsets.zero,
                                  title: const Text('Requer inscrição prévia'),
                                  subtitle: const Text(
                                    'Desative para eventos de entrada livre.',
                                  ),
                                  value: _requiresRegistration,
                                  onChanged: isSaving
                                      ? null
                                      : (value) {
                                          setState(() {
                                            _requiresRegistration = value;
                                            if (!value) {
                                              _maxCapacityController.clear();
                                            }
                                          });
                                        },
                                ),
                                if (_requiresRegistration) ...[
                                  const SizedBox(height: 12),
                                  TextFormField(
                                    key: const ValueKey(
                                      'event-form-max-capacity-field',
                                    ),
                                    controller: _maxCapacityController,
                                    enabled: !isSaving,
                                    keyboardType: TextInputType.number,
                                    inputFormatters: [
                                      FilteringTextInputFormatter.allow(
                                        RegExp(r'[-0-9]'),
                                      ),
                                    ],
                                    decoration: InputDecoration(
                                      labelText:
                                          'Limite máximo de vagas (opcional)',
                                      hintText: 'Deixe em branco para vagas ilimitadas',
                                      helperText:
                                          widget.initialEvent != null &&
                                              widget
                                                      .initialEvent!
                                                      .confirmedRegistrations >
                                                  0
                                          ? 'Inscritos atuais: ${widget.initialEvent!.confirmedRegistrations}. Deixe vazio para remover o limite.'
                                          : 'Deixe em branco para não limitar o número de inscritos.',
                                      prefixIcon: const Icon(
                                        Icons.groups_outlined,
                                      ),
                                      suffixIcon:
                                          _maxCapacityController.text.isNotEmpty
                                          ? IconButton(
                                              key: const ValueKey(
                                                'event-form-clear-capacity-button',
                                              ),
                                              tooltip:
                                                  'Remover limite de vagas',
                                              onPressed: isSaving
                                                  ? null
                                                  : _clearMaxCapacity,
                                              icon: const Icon(Icons.clear),
                                            )
                                          : null,
                                      border: const OutlineInputBorder(),
                                    ),
                                    onChanged: (_) => setState(() {}),
                                    validator:
                                        EventFormValidator.validateMaxCapacity,
                                  ),
                                ],
                              ],
                            ),
                          ),
                        ),
                        if (!widget.isEditing && !widget.proposing) ...[
                          const SizedBox(height: 16),
                          Card(
                            color: colors.surfaceContainer,
                            child: Padding(
                              padding: const EdgeInsets.symmetric(
                                horizontal: 16,
                                vertical: 8,
                              ),
                              child: SwitchListTile(
                                key: const ValueKey(
                                  'event-form-publish-directly-switch',
                                ),
                                contentPadding: EdgeInsets.zero,
                                title: const Text('Publicar diretamente'),
                                subtitle: Text(
                                  _publishDirectly
                                      ? 'O evento ficará visível imediatamente na agenda pública do CA.'
                                      : 'O evento será salvo como rascunho para revisão antes da publicação.',
                                ),
                                value: _publishDirectly,
                                onChanged: isSaving
                                    ? null
                                    : (value) => setState(
                                        () => _publishDirectly = value,
                                      ),
                              ),
                            ),
                          ),
                        ],
                        const SizedBox(height: 24),
                        FilledButton.icon(
                          key: const ValueKey('event-form-submit-button'),
                          onPressed: isSaving ? null : _submit,
                          icon: isSaving
                              ? const SizedBox(
                                  width: 18,
                                  height: 18,
                                  child: CircularProgressIndicator(
                                    strokeWidth: 2,
                                  ),
                                )
                              : Icon(
                                  widget.isEditing
                                      ? Icons.save_outlined
                                      : (_publishDirectly
                                            ? Icons.publish_outlined
                                            : Icons.drafts_outlined),
                                ),
                          label: Text(
                            widget.isEditing
                                ? 'Salvar alterações'
                                : (widget.proposing
                                      ? 'Enviar para homologação'
                                      : _publishDirectly
                                      ? 'Criar e publicar evento'
                                      : 'Salvar como rascunho'),
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ),
          ),
        );
      },
    );
  }
}
