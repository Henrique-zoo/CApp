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
import '../modules/mentorship/mentorship.dart';
import '../modules/mentorship/mentorship_widgets.dart';
import '../modules/news/news_widgets.dart';
import 'academic_center_home.dart';
import 'academic_center_workspace.dart';
import 'app_dependencies.dart';
import 'capp.dart';
import 'election_workspace.dart';
import 'finance_page.dart';
import 'main_page.dart';
import 'session_lifecycle_observer.dart';

/// Assume o encerramento das dependências e monta a interface autenticada.
class AppRoot extends StatefulWidget {
  const AppRoot({
    super.key,
    required this.dependencies,
    this.electionId = '',
    this.manifestHash = '',
  });

  final AppDependencies dependencies;

  /// Par opcional de eleição e hash confiável para demonstração.
  final String electionId;
  final String manifestHash;

  /// Restringe as opções de gestão de demonstração ao CA indicado.

  /// Programa de apadrinhamento usado na configuração da demonstração.

  /// CA configurado para a demonstração do apadrinhamento.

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
        workspaceBuilder: (state, onSignOut, accountPicker) =>
            AcademicCenterWorkspace(
              key: ValueKey(state.firebaseUid),
              state: state,
              controller: dependencies.sessionController,
              openCreation:
                  state.verification?.profile.affiliation is StudentAffiliation
                  ? (context) => Navigator.of(context).push<UuidValue>(
                      MaterialPageRoute(
                        builder: (_) => CreateAcademicCenterPage(
                          gateway: dependencies.academicCenterCreation,
                        ),
                      ),
                    )
                  : null,
              builder:
                  (center, action, restoring, selectCenterById, createCenter) {
                    final permissions = center?.permissions ?? const <String>{};
                    return _AcademicCenterTabs(
                      dependencies: dependencies,
                      state: state,
                      center: center,
                      action: action,
                      accountPicker: accountPicker,
                      restoring: restoring,
                      canManageFaq: permissions.contains('faq:manage'),
                      canManageEvents: permissions.contains(
                        'events:publish_direct',
                      ),
                      canApproveEvents: permissions.contains('events:approve'),
                      electionId: widget.electionId,
                      manifestHash: widget.manifestHash,
                      onSignOut: onSignOut,
                      onSelectAcademicCenter: selectCenterById,
                      onCreateAcademicCenter: createCenter,
                    );
                  },
            ),
      ),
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
    required this.accountPicker,
    required this.restoring,
    required this.canManageFaq,
    required this.canManageEvents,
    required this.canApproveEvents,
    required this.electionId,
    required this.manifestHash,
    required this.onSignOut,
    required this.onSelectAcademicCenter,
    required this.onCreateAcademicCenter,
  });

  final AppDependencies dependencies;
  final SessionSignedIn state;
  final AcademicCenterOption? center;
  final Widget action;
  final Widget accountPicker;
  final bool restoring;
  final bool canManageFaq;
  final bool canManageEvents;
  final bool canApproveEvents;
  final String electionId;
  final String manifestHash;
  final Future<void> Function(AccountSignOutMode) onSignOut;
  final Future<bool> Function(UuidValue id) onSelectAcademicCenter;
  final Future<void> Function()? onCreateAcademicCenter;

  bool get manager => center?.permissions.contains('demands:manage') ?? false;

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
    if (oldWidget.center?.id != widget.center?.id ||
        oldWidget.dependencies != widget.dependencies ||
        oldWidget.state.user?.id != widget.state.user?.id ||
        oldWidget.student?.courseName != widget.student?.courseName ||
        oldWidget.manager != widget.manager ||
        oldWidget.canManageEvents != widget.canManageEvents ||
        oldWidget.canApproveEvents != widget.canApproveEvents ||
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
      canApproveEvents: widget.canApproveEvents,
      canProposeEvents:
          widget.state.verification?.profile.affiliation is StudentAffiliation,
    );
    _demands = _demandsFor(center);
    _faq = dependencies.createFaqController(
      academicCenterId: center.id,
      academicCenterName: center.name,
      canManage: widget.canManageFaq,
    );
    if (account != null && widget.student != null) {
      _materials = dependencies.materialsFor(account, center.id);
    }
  }

  DemandsController _demandsFor(AcademicCenterOption center) =>
      DemandsController(
        gateway: widget.dependencies.demandsGateway,
        academicCenterId: center.id,
        academicCenterName: center.name,
        currentUserId: widget.state.user?.id,
        userCourseName: widget.student?.courseName,
        hasStudentMembership: widget.student != null,
        isCaManager: center.permissions.contains('demands:manage'),
      );

  Future<DemandsController?> _notificationControllerFor(UuidValue id) async {
    final center = await widget.dependencies.sessionController
        .loadAcademicCenterContext(id);
    return mounted && center != null ? _demandsFor(center) : null;
  }

  Future<void> _createNews() async {
    final published = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (context) => CreateNewsPage(
          gateway: widget.dependencies.newsCreation,
          activeCenter: widget.center == null
              ? null
              : (id: widget.center!.id, name: widget.center!.name),
          canPublishDirectly: widget.center?.permissions.contains(
            'news:publish_direct',
          ),
          canPublishSelectedCenter: (center) async {
            final selected = await widget.dependencies.sessionController
                .loadAcademicCenterContext(center.id);
            return selected?.permissions.contains('news:publish_direct') ??
                false;
          },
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

  Future<List<OpenProgram>> _openPrograms(UuidValue centerId) async {
    try {
      return await widget.dependencies.participation.listOpenPrograms(
        centerId.uuid,
      );
    } on ParticipationFailure catch (failure) {
      if (failure.reason == ParticipationFailureReason.notEligible) return [];
      rethrow;
    }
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
    final dependencies = widget.dependencies;
    final student = widget.student;
    final events = _events;
    final demands = _demands;
    final faq = _faq;
    final materials = _materials;
    final mentorshipConfiguration =
        center != null && center.permissions.contains('mentorship:manage')
        ? MentorshipManagementPage(
            key: ValueKey(center.id),
            configuration: dependencies.programConfiguration,
            participation: dependencies.participation,
            pairing: dependencies.pairing,
            caId: center.id.uuid,
          )
        : null;
    final unavailable = widget.restoring
        ? const Center(child: CircularProgressIndicator())
        : const NoAcademicCenterHome();

    final participation = center == null || student == null
        ? null
        : (BuildContext _) => ParticipationPage(
            service: dependencies.participation,
            caId: center.id.uuid,
          );

    return MainPage(
      state: widget.state,
      internalEmail: dependencies.sessionController.internalEmail,
      sessionController: dependencies.sessionController,
      academicCenterAction: widget.action,
      accountAction: widget.accountPicker,
      onSignOut: widget.onSignOut,
      hasActiveAcademicCenter: center != null,
      onCreateAcademicCenter: widget.onCreateAcademicCenter,
      onCreateNews: _createNews,
      home: center == null
          ? unavailable
          : AcademicCenterHome(
              key: ValueKey((center.id, dependencies, student != null)),
              centerName: center.name,
              loadElections: () => dependencies.electionsFor(center.id),
              loadPrograms: student == null
                  ? null
                  : () => _openPrograms(center.id),
              openElection: (context, election) => openElection(
                context,
                dependencies: dependencies,
                election: election,
                configuredElectionId: widget.electionId,
                configuredManifestHash: widget.manifestHash,
              ),
              openMentorship: participation == null
                  ? null
                  : (context) => Navigator.of(context).push<void>(
                      MaterialPageRoute(
                        builder: (context) => Scaffold(
                          appBar: AppBar(title: const Text('Apadrinhamento')),
                          body: participation(context),
                        ),
                      ),
                    ),
            ),
      newsHome: center == null
          ? null
          : NewsFeedPage(
              gateway: dependencies.newsFeed,
              onCreate: _createNews,
              sharing: center.permissions.contains('news:share')
                  ? dependencies.newsFeed
                  : null,
              selectShareTarget: (context) async {
                final target = await showAcademicCenterPicker(
                  context,
                  load: dependencies.sessionController.listAcademicCenters,
                  selectedId: center.id,
                );
                return target?.id;
              },
              canReview: center.permissions.contains('news:approve'),
              onEdit: !center.permissions.contains('news:approve')
                  ? null
                  : (article) => Navigator.of(context).push<bool>(
                      MaterialPageRoute(
                        builder: (_) => CreateNewsPage(
                          gateway: dependencies.newsCreation,
                          selectCenter: (_) async => null,
                          article: article,
                          onEdit: (title, body) => dependencies.newsFeed.edit(
                            article.id,
                            title,
                            body,
                          ),
                        ),
                      ),
                    ),
              academicCenterId: center.id,
            ),
      academicCenterHome: center == null
          ? null
          : AcademicCenterPage(
              key: PageStorageKey((center.id, dependencies)),
              name: center.name,
              acronym: center.acronym,
              courses: center.courses,
              loadMandate: () => dependencies.currentMandateFor(center.id),
              mandateHistory: (_) => MandateHistoryPage(
                load: () => dependencies.mandateHistoryFor(center.id),
              ),
              mandateManagement:
                  !center.permissions.contains('management:manage_members')
                  ? null
                  : (_) => MandateManagementPage(
                      center: center.id,
                      gateway: dependencies.mandateManagement,
                      findMembers:
                          dependencies.academicCenterCreation.findMembers,
                      onChanged: () async {
                        await widget.onSelectAcademicCenter(center.id);
                      },
                    ),
              studentPolls: (_) => StudentPollsPage(
                gateway: dependencies.studentPolls,
                center: center.id,
                isStudent: student != null,
                canManage: center.permissions.contains(
                  'governance:create_polls',
                ),
              ),
              finances: (_) => FinancePage(
                list: () => dependencies.financialEntries(center.id),
                download: (entry) =>
                    dependencies.financialDocument(center.id, entry),
                files: dependencies.financialFiles,
                publish:
                    center.permissions.contains('governance:publish_finances')
                    ? (entry, pdf) => dependencies.publishFinancialEntry(
                        center.id,
                        entry,
                        pdf,
                      )
                    : null,
              ),
              materials: materials == null
                  ? null
                  : (_) => MaterialsPage(
                      gateway: materials,
                      device: dependencies.materialDevice,
                      academicCenterId: center.id.uuid,
                    ),
              faq: faq == null ? null : (_) => FaqPage(controller: faq),
              demands: demands == null
                  ? null
                  : (_) => DemandsHome(
                      controller: demands,
                      notificationControllerFor: _notificationControllerFor,
                    ),
              elections: (_) => ElectionWorkspace(
                loadElections: () => dependencies.electionsFor(center.id),
                loadPreparations: () =>
                    dependencies.electionPreparationsFor(center.id),
                findMembers: dependencies.academicCenterCreation.findMembers,
                designate:
                    center.permissions.contains('elections:manage_commission')
                    ? (id, account) => dependencies.designateElectionCommission(
                        center.id,
                        id,
                        account,
                      )
                    : null,
                configure: dependencies.configureElection,
                loadMandateDuration: () =>
                    dependencies.mandateDuration(center.id),
                saveMandateDuration:
                    center.permissions.contains('management:manage_members')
                    ? (months) =>
                          dependencies.saveMandateDuration(center.id, months)
                    : null,
                open: (context, election) => openElection(
                  context,
                  dependencies: dependencies,
                  election: election,
                  configuredElectionId: widget.electionId,
                  configuredManifestHash: widget.manifestHash,
                ),
              ),
              mentorship: (_) => MentorshipSection(
                loadHistory: () =>
                    dependencies.participation.programHistory(center.id.uuid),
                participation: participation,
                management: mentorshipConfiguration == null
                    ? null
                    : (_) => mentorshipConfiguration,
                createProgram: mentorshipConfiguration == null
                    ? null
                    : (_) => ProgramConfigurationPage(
                        service: dependencies.programConfiguration,
                        caId: center.id.uuid,
                      ),
              ),
            ),
      eventsHomeBuilder: events == null
          ? null
          : (_, _) =>
                EventsSchedulePage(key: ObjectKey(events), controller: events),
    );
  }
}
