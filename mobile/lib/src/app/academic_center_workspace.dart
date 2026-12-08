/// Compartilha um único Centro Acadêmico entre as abas da conta autenticada.
///
/// A composição fornece o conteúdo das abas. Este widget restaura a escolha
/// associada à sessão e apresenta a ação de troca no cabeçalho. O seletor
/// consulta o catálogo pela mesma conta que fará as requisições nas abas.
library;

import 'dart:async';

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../modules/identity/identity.dart';
import '../modules/identity/identity_widgets.dart';

/// Constrói a área principal com o CA atual e a ação do cabeçalho.
typedef AcademicCenterWorkspaceBuilder = Widget Function(
  AcademicCenterOption? center,
  Widget action,
  bool restoring,
  Future<bool> Function(UuidValue id) selectCenterById,
  Future<void> Function()? createCenter,
);

/// Mantém a escolha enquanto a conta ocupa a área autenticada.
class AcademicCenterWorkspace extends StatefulWidget {
  const AcademicCenterWorkspace({
    super.key,
    required this.state,
    required this.controller,
    required this.builder,
    this.openCreation,
  });

  final SessionSignedIn state;
  final SessionController controller;
  final AcademicCenterWorkspaceBuilder builder;

  /// Abre o formulário para uma conta autorizada e devolve o CA criado.
  final Future<UuidValue?> Function(BuildContext context)? openCreation;

  @override
  State<AcademicCenterWorkspace> createState() =>
      _AcademicCenterWorkspaceState();
}

class _AcademicCenterWorkspaceState extends State<AcademicCenterWorkspace> {
  AcademicCenterOption? _center;
  bool _restoring = true;
  bool _restoreFailed = false;
  int _revision = 0;

  @override
  void initState() {
    super.initState();
    if (!widget.state.isBusy) unawaited(_restore());
  }

  @override
  void didUpdateWidget(covariant AcademicCenterWorkspace oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.state.verification?.institution.id !=
        widget.state.verification?.institution.id) {
      _center = null;
      _restoring = true;
      _revision++;
      if (!widget.state.isBusy) unawaited(_restore());
    } else if (oldWidget.state.isBusy &&
        !widget.state.isBusy &&
        _center == null &&
        (_restoring || _restoreFailed)) {
      unawaited(_restore());
    }
  }

  Future<void> _restore() async {
    final revision = ++_revision;
    try {
      final center = await widget.controller.restoreAcademicCenter();
      if (!mounted || revision != _revision) return;
      setState(() {
        _center = center;
        _restoring = false;
        _restoreFailed = false;
      });
      if (center != null) unawaited(_remember(center, reportFailure: false));
    } on Exception {
      if (!mounted || revision != _revision) return;
      setState(() {
        _restoring = false;
        _restoreFailed = true;
      });
    }
  }

  Future<void> _select() async {
    final institution = widget.state.verification?.institution.id;
    final center = await showAcademicCenterPicker(
      context,
      load: widget.controller.listAcademicCenters,
      selectedId: _center?.id,
      onCreate: widget.openCreation == null ? null : _createAcademicCenter,
    );
    if (!mounted ||
        center == null ||
        widget.state.isBusy ||
        institution != widget.state.verification?.institution.id) {
      return;
    }

    final revision = ++_revision;
    AcademicCenterOption? current;
    try {
      current = await widget.controller.loadAcademicCenterContext(center.id);
    } on IdentityException catch (error) {
      if (error.kind == IdentityFailureKind.communicationFailed ||
          error.kind == IdentityFailureKind.serviceUnavailable) {
        current = center;
      }
    } on Exception {
      // A seleção atual permanece quando não é possível confirmar o acesso.
    }
    if (!mounted || revision != _revision || widget.state.isBusy) return;
    if (current == null) {
      setState(() => _restoring = false);
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Centro Acadêmico indisponível.')),
      );
      return;
    }
    setState(() {
      _center = current;
      _restoring = false;
      _restoreFailed = false;
    });
    await _remember(current, reportFailure: true);
  }

  Future<bool> _selectCenterById(UuidValue id) async {
    final institution = widget.state.verification?.institution.id;
    final revision = ++_revision;
    try {
      final center = await widget.controller.loadAcademicCenterContext(id);
      if (!mounted ||
          revision != _revision ||
          institution != widget.state.verification?.institution.id ||
          center == null) {
        return false;
      }
      setState(() {
        _center = center;
        _restoring = false;
        _restoreFailed = false;
      });
      await _remember(center, reportFailure: true);
      return true;
    } on Exception {
      return false;
    }
  }

  Future<void> _createAcademicCenter() async {
    if (widget.state.isBusy) return;

    final id = await widget.openCreation?.call(context);
    if (!mounted || id == null) return;

    final opened = await _selectCenterById(id);
    if (!mounted) return;

    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          opened
              ? 'Centro Acadêmico criado.'
              : 'Centro Acadêmico criado, mas não foi possível abri-lo.',
        ),
      ),
    );
  }

  Future<void> _remember(
    AcademicCenterOption center, {
    required bool reportFailure,
  }) async {
    try {
      await widget.controller.rememberAcademicCenter(center);
    } on Exception {
      if (!mounted || !reportFailure) return;
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Não foi possível guardar o CA selecionado.'),
        ),
      );
    }
  }

  String? get _initials {
    final center = _center;
    if (center == null) return null;
    if (center.acronym case final acronym? when acronym.trim().isNotEmpty) {
      return acronym.toUpperCase();
    }
    return center.name
        .trim()
        .split(RegExp(r'\s+'))
        .take(2)
        .map((word) => word.characters.first)
        .join()
        .toUpperCase();
  }

  @override
  Widget build(BuildContext context) {
    final initials = _initials;
    final colors = Theme.of(context).colorScheme;
    return widget.builder(
      _center,
      Padding(
        padding: const EdgeInsetsDirectional.only(end: 12),
        child: Tooltip(
          message: _center == null
              ? 'Selecionar Centro Acadêmico'
              : 'Trocar Centro Acadêmico. Atual: ${_center!.name}',
          child: TextButton(
            onPressed: widget.state.isBusy ? null : _select,
            style: TextButton.styleFrom(
              backgroundColor: colors.primaryContainer,
              foregroundColor: colors.onPrimaryContainer,
              padding: const EdgeInsetsDirectional.fromSTEB(12, 0, 8, 0),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                if (initials == null) ...[
                  const Icon(Icons.apartment_rounded, size: 17),
                  const SizedBox(width: 6),
                ],
                Flexible(
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 90),
                    child: Text(
                      initials ?? 'Escolher CA',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(fontWeight: FontWeight.w700),
                    ),
                  ),
                ),
                const SizedBox(width: 4),
                const Icon(Icons.keyboard_arrow_down_rounded, size: 18),
              ],
            ),
          ),
        ),
      ),
      _restoring,
      _selectCenterById,
      widget.openCreation == null ? null : _createAcademicCenter,
    );
  }
}
