/// Propriedade da composição durante o ciclo de vida da interface.
library;

import 'dart:async';

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../modules/demands/demands.dart';
import '../modules/demands/demands_widgets.dart';
import '../modules/elections/elections_widgets.dart';
import '../modules/events/events.dart';
import '../modules/events/events_widgets.dart';
import '../modules/faq/faq.dart';
import '../modules/faq/faq_widgets.dart';
import '../modules/identity/identity.dart';
import '../modules/materials/materials_widgets.dart';
import '../modules/mentorship/mentorship_widgets.dart';
import 'app_dependencies.dart';
import 'capp.dart';
import 'session_lifecycle_observer.dart';

/// Widget que assume o encerramento das dependências da aplicação.
class AppRoot extends StatefulWidget {
  const AppRoot({
    super.key,
    required this.dependencies,
    this.electionId = '',
    this.manifestHash = '',
    this.academicCenterId = '',
    this.academicCenterName = '',
    this.isCaManager = false,
    this.canManageFaq = false,
    this.canManageEvents = false,
    this.mentorshipProgramId = '',
    this.mentorshipCaId = '',
  });

  final AppDependencies dependencies;
  final String electionId;
  final String manifestHash;
  final String academicCenterId;
  final String academicCenterName;
  final bool isCaManager;
  final bool canManageFaq;
  final bool canManageEvents;

  /// Programa de apadrinhamento a configurar (§ 9.4); vazio quando não há.
  final String mentorshipProgramId;

  /// Centro acadêmico para criar o programa quando [mentorshipProgramId] é
  /// vazio. Sem nenhum dos dois, a aba de apadrinhamento não é apresentada.
  final String mentorshipCaId;

  @override
  State<AppRoot> createState() => _AppRootState();
}

class _AppRootState extends State<AppRoot> {
  String? _localManifestHash;
  String? _localAcademicCenterId;
  DemandsController? _demandsController;
  String? _demandsControllerKey;
  late FaqController _faqController;

  UuidValue? _resolvedAcademicCenterId() {
    final raw = _localAcademicCenterId ?? widget.academicCenterId;
    if (!Uuid.isValidUUIDFormat(fromString: raw)) {
      return null;
    }
    return UuidValue.withFormatValidation(raw.toLowerCase());
  }

  String? _resolvedAcademicCenterName() {
    final trimmed = widget.academicCenterName.trim();
    return trimmed.isEmpty ? null : trimmed;
  }

  FaqController _buildFaqController() =>
      widget.dependencies.createFaqController(
        academicCenterId: _resolvedAcademicCenterId(),
        academicCenterName: _resolvedAcademicCenterName(),
        canManage: widget.canManageFaq || widget.isCaManager,
      );

  @override
  void initState() {
    super.initState();
    _faqController = _buildFaqController();
  }

  void _disposeDemandsController() {
    _demandsController?.dispose();
    _demandsController = null;
    _demandsControllerKey = null;
  }

  @override
  void didUpdateWidget(covariant AppRoot oldWidget) {
    super.didUpdateWidget(oldWidget);

    if (oldWidget.electionId != widget.electionId ||
        oldWidget.manifestHash != widget.manifestHash) {
      _localManifestHash = null;
    }
    if (oldWidget.academicCenterId != widget.academicCenterId) {
      _localAcademicCenterId = null;
      _disposeDemandsController();
    }
    if (!identical(oldWidget.dependencies, widget.dependencies)) {
      _disposeDemandsController();
      unawaited(_faqController.dispose());
      _faqController = _buildFaqController();
      unawaited(_disposeDependencies(oldWidget.dependencies));
    } else if (oldWidget.academicCenterId != widget.academicCenterId ||
        oldWidget.academicCenterName != widget.academicCenterName ||
        oldWidget.canManageFaq != widget.canManageFaq ||
        oldWidget.isCaManager != widget.isCaManager) {
      unawaited(
        _faqController.setAcademicCenter(
          _resolvedAcademicCenterId(),
          academicCenterName: _resolvedAcademicCenterName(),
          canManage: widget.canManageFaq || widget.isCaManager,
        ),
      );
    }
  }

  Future<void> _enterAcademicCenterId(BuildContext context) async {
    final input = TextEditingController(
      text: _localAcademicCenterId ?? widget.academicCenterId,
    );
    final rawId = await showDialog<String>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Centro Acadêmico'),
        content: TextField(
          controller: input,
          decoration: const InputDecoration(
            labelText: 'Identificador UUID do Centro Acadêmico',
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('Cancelar'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, input.text.trim()),
            child: const Text('Confirmar'),
          ),
        ],
      ),
    );
    input.dispose();
    if (!mounted || !context.mounted || rawId == null) return;
    if (!Uuid.isValidUUIDFormat(fromString: rawId)) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Informe um UUID válido para o CA.')),
      );
      return;
    }
    setState(() {
      _localAcademicCenterId = rawId.toLowerCase();
      _disposeDemandsController();
    });
    unawaited(
      _faqController.setAcademicCenter(
        _resolvedAcademicCenterId(),
        academicCenterName: _resolvedAcademicCenterName(),
        canManage: widget.canManageFaq || widget.isCaManager,
      ),
    );
  }

  Future<void> _enterManifestHash(BuildContext context) async {
    final hash = await showManifestReferenceDialog(context);

    if (!mounted || !context.mounted || hash == null) return;
    if (!RegExp(r'^[0-9a-f]{64}$').hasMatch(hash)) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Informe 64 dígitos hexadecimais minúsculos.'),
        ),
      );
      return;
    }
    setState(() => _localManifestHash = hash);
  }

  Widget _buildElectionHome(BuildContext context) {
    if (widget.electionId.isEmpty && widget.manifestHash.isEmpty) {
      return const Center(child: Text('Nenhuma eleição disponível.'));
    }
    if (!Uuid.isValidUUIDFormat(fromString: widget.electionId)) {
      return const Center(child: Text('Eleição não configurada.'));
    }
    final election = UuidValue.withFormatValidation(
      widget.electionId.toLowerCase(),
    );
    final dependencies = widget.dependencies;
    final hash = _localManifestHash ?? widget.manifestHash;
    void openAuthority() {
      Navigator.of(context).push<void>(
        MaterialPageRoute(
          builder: (_) => ElectionAuthorityPage(
            session: dependencies.secretVoting.authority(election),
            manifestHash: hash,
          ),
        ),
      );
    }

    if (!RegExp(r'^[0-9a-f]{64}$').hasMatch(hash)) {
      return Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            FilledButton(
              onPressed: () => _enterManifestHash(context),
              child: const Text('Informar hash do manifesto'),
            ),
            TextButton(
              onPressed: openAuthority,
              child: const Text('Autoridades da eleição'),
            ),
          ],
        ),
      );
    }
    return ElectionHome(
      key: ValueKey((election, hash)),
      classifyFailure: dependencies.classifyVotingFailure,
      openAuthority: openAuthority,
      audit: (download, {bundleJson, anchorJson}) =>
          dependencies.secretVoting.audit(
            election,
            trustedManifestHash: hash,
            download: download,
            bundleJson: bundleJson,
            anchorJson: anchorJson,
          ),
      inspect: () => dependencies.secretVoting.inspect(
        election,
        trustedManifestHash: hash,
      ),
      register: () async {
        await dependencies.voterRegistration.register(election);
      },
    );
  }

  Widget _buildEventsHome(BuildContext context, SessionSignedIn state) {
    final caId = _resolvedAcademicCenterId();
    final caName = _resolvedAcademicCenterName() ?? 'Centro Acadêmico';
    final centers = caId == null
        ? const <AcademicCenterContext>[]
        : [AcademicCenterContext(id: caId, name: caName)];
    final canManage = widget.canManageEvents || widget.isCaManager;
    final controller = EventsScheduleController(
      gateway: widget.dependencies.eventsGateway,
      academicCenters: centers,
      currentUserId: state.user?.id,
      canManageEvents: canManage,
    );
    return EventsSchedulePage(
      key: ValueKey((
        widget.dependencies.eventsGateway,
        caId,
        state.user?.id,
        canManage,
      )),
      controller: controller,
    );
  }

  Widget _buildDemandsHome(BuildContext context, SessionSignedIn state) {
    final rawCenterId = _localAcademicCenterId ?? widget.academicCenterId;
    if (rawCenterId.isEmpty) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              const Text('Nenhum Centro Acadêmico ativo configurado.'),
              const SizedBox(height: 12),
              FilledButton(
                onPressed: () => _enterAcademicCenterId(context),
                child: const Text('Informar Centro Acadêmico'),
              ),
            ],
          ),
        ),
      );
    }
    if (!Uuid.isValidUUIDFormat(fromString: rawCenterId)) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              const Text('Centro Acadêmico não configurado.'),
              const SizedBox(height: 12),
              FilledButton(
                onPressed: () => _enterAcademicCenterId(context),
                child: const Text('Informar Centro Acadêmico'),
              ),
            ],
          ),
        ),
      );
    }

    final academicCenterId = UuidValue.withFormatValidation(
      rawCenterId.toLowerCase(),
    );
    final affiliation = state.verification?.profile.affiliation;
    final courseName = affiliation is StudentAffiliation
        ? affiliation.courseName
        : null;
    final key =
        '${state.firebaseUid}|${academicCenterId.uuid}|${state.user?.id.uuid}|'
        '$courseName|${widget.isCaManager}';

    if (_demandsController == null || _demandsControllerKey != key) {
      _demandsController?.dispose();
      _demandsControllerKey = key;
      _demandsController = DemandsController(
        gateway: widget.dependencies.demandsGateway,
        academicCenterId: academicCenterId,
        academicCenterName: widget.academicCenterName.isEmpty
            ? null
            : widget.academicCenterName,
        currentUserId: state.user?.id,
        userCourseName: courseName,
        hasStudentMembership: affiliation is StudentAffiliation,
        isCaManager: widget.isCaManager,
      );
    }

    return DemandsHome(
      controller: _demandsController!,
      onChangeAcademicCenter: () => _enterAcademicCenterId(context),
    );
  }

  Widget? _buildMentorshipHome() {
    final programId = widget.mentorshipProgramId;
    final caId = widget.mentorshipCaId;
    if (programId.isEmpty && caId.isEmpty) return null;
    return ProgramConfigurationPage(
      key: ValueKey((programId, caId)),
      service: widget.dependencies.programConfiguration,
      programId: programId.isEmpty ? null : programId,
      caId: caId.isEmpty ? null : caId,
    );
  }

  /// Monta a interface com os controladores da composição atual.
  ///
  /// A identidade da composição preserva a interface em reconstruções
  /// normais e a recria quando as dependências são substituídas.
  ///
  /// Ambos os controladores já devem estar iniciados pelo chamador.
  @override
  Widget build(BuildContext context) {
    return SessionLifecycleObserver(
      key: ObjectKey(widget.dependencies),
      controller: widget.dependencies.sessionController,
      child: CApp(
        electionHome: Builder(builder: _buildElectionHome),
        eventsHomeBuilder: _buildEventsHome,
        materialsBuilder: (accountId) => MaterialsPage(
          key: ValueKey(accountId),
          gateway: widget.dependencies.materialsFor(accountId),
          device: widget.dependencies.materialDevice,
        ),
        demandsHomeBuilder: _buildDemandsHome,
        faqHome: FaqPage(controller: _faqController),
        mentorshipHome: _buildMentorshipHome(),
        sessionController: widget.dependencies.sessionController,
        backendReadinessController:
            widget.dependencies.backendReadinessController,
      ),
    );
  }

  @override
  void dispose() {
    _disposeDemandsController();
    unawaited(_faqController.dispose());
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
