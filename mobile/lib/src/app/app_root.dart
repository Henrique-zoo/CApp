/// Propriedade das dependências e composição das abas no contexto da conta.
///
/// O gate de sessão monta uma área principal por conta. O seletor fornece um
/// Centro Acadêmico para as abas; os controladores de conteúdo acompanham esse
/// contexto e são descartados quando o CA ou a conta muda.
library;

import 'dart:async';

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../modules/ca/ca_widgets.dart';
import '../modules/demands/demands.dart';
import '../modules/demands/demands_widgets.dart';
import '../modules/events/events.dart';
import '../modules/events/events_widgets.dart';
import '../modules/faq/faq.dart';
import '../modules/faq/faq_widgets.dart';
import '../modules/identity/identity.dart';
import '../modules/identity/identity_widgets.dart';
import '../modules/materials/materials.dart';
import '../modules/materials/materials_widgets.dart';
import '../modules/mentorship/mentorship_widgets.dart';
import '../modules/news/news_widgets.dart';
import 'academic_center_workspace.dart';
import 'app_dependencies.dart';
import 'capp.dart';
import 'election_workspace.dart';
import 'main_page.dart';
import 'session_lifecycle_observer.dart';

/// Assume o encerramento das dependências e monta a interface autenticada.
class AppRoot extends StatefulWidget {
  const AppRoot({
    super.key,
    required this.dependencies,
    this.electionId = '',
    this.manifestHash = '',
    this.managedAcademicCenterId = '',
    this.isCaManager = false,
    this.canManageFaq = false,
    this.canManageEvents = false,
    this.mentorshipProgramId = '',
    this.mentorshipCaId = '',
  });

  final AppDependencies dependencies;

  /// Par opcional de eleição e hash confiável para demonstração.
  final String electionId;
  final String manifestHash;

  /// Restringe as opções de gestão de demonstração ao CA indicado.
  final String managedAcademicCenterId;
  final bool isCaManager;
  final bool canManageFaq;
  final bool canManageEvents;

  /// Programa de apadrinhamento configurado para a aba de gestão.
  final String mentorshipProgramId;

  /// CA configurado para a demonstração do apadrinhamento.
  final String mentorshipCaId;

  @override
  State<AppRoot> createState() => _AppRootState();
}

class _AppRootState extends State<AppRoot> {
  @override
  void didUpdateWidget(covariant AppRoot oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (!identical(oldWidget.dependencies, widget.dependencies)) {
      unawaited(_disposeDependencies(oldWidget.dependencies));
    }
  }

  @override
  Widget build(BuildContext context) {
    final dependencies = widget.dependencies;
    return SessionLifecycleObserver(
      key: ObjectKey(dependencies),
      controller: dependencies.sessionController,
      child: CApp(
        sessionController: dependencies.sessionController,
        backendReadinessController: dependencies.backendReadinessController,
        workspaceBuilder: (state, onSignOut) => AcademicCenterWorkspace(
          key: ValueKey(state.firebaseUid),
          state: state,
          controller: dependencies.sessionController,
          builder: (center, action, restoring) {
            final managesCenter =
                center?.id.uuid ==
                widget.managedAcademicCenterId.trim().toLowerCase();
            return _AcademicCenterTabs(
              dependencies: dependencies,
              state: state,
              center: center,
              action: action,
              restoring: restoring,
              manager: managesCenter && widget.isCaManager,
              canManageFaq:
                  managesCenter && (widget.canManageFaq || widget.isCaManager),
              canManageEvents:
                  managesCenter &&
                  (widget.canManageEvents || widget.isCaManager),
              electionId: widget.electionId,
              manifestHash: widget.manifestHash,
              mentorshipHome: _mentorshipHome(center),
              onSignOut: onSignOut,
            );
          },
        ),
      ),
    );
  }

  /// Compõe a aba de apadrinhamento dentro do Centro Acadêmico selecionado.
  Widget? _mentorshipHome(AcademicCenterOption? center) {
    if (center == null) return null;

    final id = center.id.uuid;
    final configuredCenter = widget.mentorshipCaId.trim().toLowerCase();
    final programId = widget.mentorshipProgramId.trim();
    if (configuredCenter.isEmpty && programId.isEmpty) return null;
    if (configuredCenter.isNotEmpty && configuredCenter != id) return null;

    return ProgramConfigurationPage(
      key: ValueKey((id, programId)),
      service: widget.dependencies.programConfiguration,
      caId: id,
      programId: programId.isEmpty ? null : programId,
    );
  }

  @override
  void dispose() {
    unawaited(_disposeDependencies(widget.dependencies));
    super.dispose();
  }

  Future<void> _disposeDependencies(AppDependencies dependencies) async {
    try {
      await dependencies.dispose();
    } catch (error, stackTrace) {
      FlutterError.reportError(
        FlutterErrorDetails(
          exception: error,
          stack: stackTrace,
          library: 'capp',
          context: ErrorDescription('ao encerrar dependências da aplicação'),
        ),
      );
    }
  }
}

class _AcademicCenterTabs extends StatefulWidget {
  const _AcademicCenterTabs({
    required this.dependencies,
    required this.state,
    required this.center,
    required this.action,
    required this.restoring,
    required this.manager,
    required this.canManageFaq,
    required this.canManageEvents,
    required this.electionId,
    required this.manifestHash,
    required this.mentorshipHome,
    required this.onSignOut,
  });

  final AppDependencies dependencies;
  final SessionSignedIn state;
  final AcademicCenterOption? center;
  final Widget action;
  final bool restoring;
  final bool manager;
  final bool canManageFaq;
  final bool canManageEvents;
  final String electionId;
  final String manifestHash;
  final Widget? mentorshipHome;
  final Future<void> Function(AccountSignOutMode) onSignOut;

  StudentAffiliation? get student {
    final affiliation = state.verification?.profile.affiliation;
    return affiliation is StudentAffiliation ? affiliation : null;
  }

  @override
  State<_AcademicCenterTabs> createState() => _AcademicCenterTabsState();
}

class _AcademicCenterTabsState extends State<_AcademicCenterTabs> {
  EventsScheduleController? _events;
  DemandsController? _demands;
  FaqController? _faq;
  MaterialsGateway? _materials;

  @override
  void initState() {
    super.initState();
    _createControllers();
  }

  @override
  void didUpdateWidget(covariant _AcademicCenterTabs oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.center != widget.center ||
        oldWidget.dependencies != widget.dependencies ||
        oldWidget.state.user?.id != widget.state.user?.id ||
        oldWidget.student?.courseName != widget.student?.courseName ||
        oldWidget.manager != widget.manager ||
        oldWidget.canManageEvents != widget.canManageEvents ||
        oldWidget.canManageFaq != widget.canManageFaq) {
      _disposeControllers();
      _createControllers();
    }
  }

  void _createControllers() {
    final center = widget.center;
    if (center == null) return;

    final account = widget.state.user?.id;
    final dependencies = widget.dependencies;

    _events = EventsScheduleController(
      gateway: dependencies.eventsGateway,
      academicCenters: [
        AcademicCenterContext(id: center.id, name: center.name),
      ],
      currentUserId: account,
      canManageEvents: widget.canManageEvents,
    );
    _demands = DemandsController(
      gateway: dependencies.demandsGateway,
      academicCenterId: center.id,
      academicCenterName: center.name,
      currentUserId: account,
      userCourseName: widget.student?.courseName,
      hasStudentMembership: widget.student != null,
      isCaManager: widget.manager,
    );
    _faq = dependencies.createFaqController(
      academicCenterId: center.id,
      academicCenterName: center.name,
      canManage: widget.canManageFaq,
    );
    if (account != null && widget.student != null) {
      _materials = dependencies.materialsFor(account, center.id);
    }
  }

  Future<void> _createAcademicCenter() async {
    final id = await Navigator.of(context).push<UuidValue>(
      MaterialPageRoute(
        builder: (context) => CreateAcademicCenterPage(
          gateway: widget.dependencies.academicCenterCreation,
        ),
      ),
    );
    if (!mounted || id == null) return;

    ScaffoldMessenger.of(
      context,
    ).showSnackBar(const SnackBar(content: Text('Centro Acadêmico criado.')));
  }

  Future<void> _createNews() async {
    final published = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (context) => CreateNewsPage(
          gateway: widget.dependencies.newsCreation,
          selectCenter: (context) async {
            final center = await showAcademicCenterPicker(
              context,
              load: widget.dependencies.sessionController.listAcademicCenters,
            );
            return center == null ? null : (id: center.id, name: center.name);
          },
        ),
      ),
    );
    if (!mounted || published == null) return;

    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          published
              ? 'Notícia publicada.'
              : 'Notícia enviada para homologação.',
        ),
      ),
    );
  }

  void _disposeControllers() {
    _events?.dispose();
    _demands?.dispose();
    unawaited(_faq?.dispose());
    _events = null;
    _demands = null;
    _faq = null;
    _materials = null;
  }

  @override
  void dispose() {
    _disposeControllers();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final center = widget.center;
    final materials = _materials;
    final unavailable = widget.restoring
        ? const Center(child: CircularProgressIndicator())
        : const Center(
            child: Text('Selecione um Centro Acadêmico no cabeçalho.'),
          );

    return MainPage(
      state: widget.state,
      internalEmail: widget.dependencies.sessionController.internalEmail,
      academicCenterAction: widget.action,
      onSignOut: widget.onSignOut,
      hasActiveAcademicCenter: center != null,
      onCreateAcademicCenter: widget.student == null
          ? null
          : _createAcademicCenter,
      onCreateNews: _createNews,
      mentorshipHome: widget.mentorshipHome,
      electionHome: center == null
          ? unavailable
          : ElectionWorkspace(
              key: ValueKey(center.id),
              dependencies: widget.dependencies,
              academicCenterId: center.id,
              configuredElectionId: widget.electionId,
              configuredManifestHash: widget.manifestHash,
            ),
      eventsHomeBuilder: (_, _) => switch (_events) {
        final controller? => EventsSchedulePage(
          key: ObjectKey(controller),
          controller: controller,
        ),
        null => unavailable,
      },
      demandsHomeBuilder: (_, _) => switch (_demands) {
        final controller? => DemandsHome(
          key: ObjectKey(controller),
          controller: controller,
        ),
        null => unavailable,
      },
      faqHome: switch (_faq) {
        final controller? => FaqPage(
          key: ObjectKey(controller),
          controller: controller,
        ),
        null => unavailable,
      },
      materialsHome: widget.student == null
          ? null
          : materials == null || center == null
          ? unavailable
          : MaterialsPage(
              key: ValueKey(center.id),
              gateway: materials,
              device: widget.dependencies.materialDevice,
              academicCenterId: center.id.uuid,
            ),
    );
  }
}
