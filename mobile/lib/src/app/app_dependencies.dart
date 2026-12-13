/// Composição dos contratos, adaptadores e recursos compartilhados do CApp.
///
/// Esta biblioteca é a raiz de composição: conhece as implementações concretas
/// para que aplicação e apresentação possam trabalhar com contratos. As decisões
/// sobre qual SDK, transporte e armazenamento utilizar ficam concentradas aqui,
/// em vez de serem repetidas em telas ou casos de uso.
///
/// ## Construção do grafo
///
/// A criação assíncrona inicializa o MSAL em modo múltiplo e restaura o índice de
/// contas Firebase. FirebaseAccountAuth cria contêineres nomeados do mesmo projeto;
/// cada delegado FirebaseMicrosoftAuth recebe o provedor MSAL associado ao objeto
/// Microsoft dessa conta, preservando as sessões das demais.
///
/// A composição conecta uma instância FirebaseAccountAuth às portas de autenticação
/// e login Microsoft e à obtenção de ID tokens do transporte. A mesma identidade
/// é, portanto, usada na observação da conta e nas requisições protegidas.
///
/// BackendApi fornece o cliente HTTP ao gateway institucional. O gateway e o
/// adaptador Firebase alimentam InstitutionalAuthService; esse serviço e o
/// SessionStore alimentam SessionController. O serviço permanece interno à
/// composição, preservando o controlador como entrada das operações da interface.
///
/// ## Criação, início e encerramento
///
/// create deve ser aguardado depois do bootstrap, sem autenticar ou consultar o
/// backend. start registra o acompanhamento da sessão e solicita uma consulta de
/// prontidão em paralelo. Ambos publicam resultados assíncronos independentes.
/// AppRoot recebe a composição iniciada e solicita seu dispose.
/// A restauração da sessão pode iniciar renovação silenciosa conforme a evidência
/// encontrada; essa decisão pertence ao controlador, não à composição.
///
/// A consulta GET /ready informa disponibilidade ao usuário, sem condicionar
/// restauração, login ou acesso ao perfil válido em cache. Não consulta /health
/// e não repete sondagens ao retornar do navegador Microsoft.
///
/// A composição possui controlador, adaptador de seleção e transporte. O SDK possui
/// as sessões persistentes e o aplicativo Firebase global. O encerramento é compartilhado entre chamadas: aguarda o controlador
/// e fecha o transporte mesmo se aquele falhar. Não executa logout ou limpa cache;
/// I/O local já iniciado pode concluir sem publicar estado depois do descarte.
library;

import 'dart:async';
import 'dart:typed_data';

import '../modules/faq/faq.dart';
import '../modules/faq/infrastructure/backend_faq_gateway.dart';
import 'finance_page.dart' show FinancialRecord;

import 'package:firebase_auth/firebase_auth.dart';
import 'package:firebase_core/firebase_core.dart';
import 'package:firebase_app_check/firebase_app_check.dart';

import '../infrastructure/firebase/firebase_app_check_setup.dart';

import 'package:shared_preferences/shared_preferences.dart';
import 'package:flutter/widgets.dart' show AppLifecycleListener;
import 'package:uuid/uuid.dart';

import '../infrastructure/backend/backend_api.dart';
import '../modules/ca/ca.dart';
import '../modules/ca/infrastructure/backend_academic_center_creation.dart';
import '../modules/ca/infrastructure/backend_current_mandate.dart';
import '../modules/ca/infrastructure/backend_mandate_management.dart';
import '../modules/ca/infrastructure/backend_student_polls.dart';
import '../modules/demands/demands.dart';
import '../modules/demands/infrastructure/backend/backend_demands_gateway.dart';
import '../modules/elections/infrastructure/backend/election_slates_gateway.dart';
import '../modules/elections/elections.dart';
import '../modules/elections/infrastructure/backend/voter_registration_gateway.dart';
import '../modules/elections/infrastructure/device_voter_keys.dart';
import '../modules/elections/infrastructure/election_failure_adapter.dart';
import '../modules/elections/infrastructure/secret_voting.dart';
import '../modules/events/events.dart';
import '../modules/events/infrastructure/backend_events_gateway.dart';
import '../modules/identity/application/institutional_auth_service.dart';
import '../modules/identity/identity.dart';
import '../modules/identity/infrastructure/backend/backend_institutional_identity_gateway.dart';
import '../modules/identity/infrastructure/firebase/firebase_account_auth.dart';
import '../modules/identity/infrastructure/preferences/account_registry.dart';
import '../modules/identity/infrastructure/preferences/preferences_account_profile_store.dart';
import '../modules/identity/infrastructure/preferences/preferences_session_store.dart';
import '../modules/mentorship/infrastructure/backend/backend_pairing_gateway.dart';
import '../modules/mentorship/infrastructure/backend/backend_participation_gateway.dart';
import '../modules/mentorship/infrastructure/backend/backend_program_configuration_gateway.dart';
import '../modules/mentorship/mentorship.dart';
import '../modules/identity/infrastructure/microsoft/msal_client.dart';
import '../modules/identity/infrastructure/microsoft/msal_microsoft_token_provider.dart';
import '../modules/materials/infrastructure/backend_materials_gateway.dart';
import '../modules/materials/infrastructure/material_device.dart';
import '../modules/materials/materials.dart';
import '../modules/news/news.dart';
import '../modules/news/infrastructure/backend_news_creation.dart';
import '../modules/news/infrastructure/backend_news_feed.dart';
import 'backend_readiness_controller.dart';

/// Proprietário do transporte e dos controladores compartilhados.
///
/// Deve ser criado depois do binding Flutter e do bootstrap Firebase.
/// O chamador inicia com [start] e assume [dispose], normalmente por AppRoot.
///
/// O serviço institucional fica interno à composição para que a interface
/// solicite entrada pelo controlador, preservando estado, cache e concorrência.
final class AppDependencies {
  /// Assume os recursos construídos pela fábrica.
  AppDependencies._({
    required this._backendApi,
    required this._accountAuth,
    required this._preferences,
    required this.sessionController,
    required this.backendReadinessController,
  });

  final BackendApi _backendApi;

  /// Fornece o catálogo e a gravação da gestão inicial para o formulário de CA.
  late final AcademicCenterCreationGateway academicCenterCreation =
      BackendAcademicCenterCreation(_backendApi.academicCenterCreation);

  late final _currentMandate = BackendCurrentMandate(
    _backendApi.academicCenterMandates,
  );

  /// Busca o mandato vigente ou retorna nulo quando o CA ainda não possui um.
  Future<CurrentMandate?> currentMandateFor(UuidValue academicCenter) =>
      _currentMandate.load(academicCenter);

  Future<List<MandateHistoryEntry>> mandateHistoryFor(
    UuidValue academicCenter,
  ) => _currentMandate.history(academicCenter);

  late final MandateManagementGateway mandateManagement =
      BackendMandateManagement(_backendApi.academicCenterMandates);

  late final StudentPollsGateway studentPolls = BackendStudentPolls(
    _backendApi.studentPolls,
  );

  /// Fornece a gravação de notícias pelo transporte da conta atual.
  late final NewsCreationGateway newsCreation = BackendNewsCreation(
    _backendApi.news,
  );

  /// Fornece o mural de notícias publicadas no CA selecionado.
  late final BackendNewsFeed newsFeed = BackendNewsFeed(_backendApi.news);

  final FirebaseAccountAuth _accountAuth;
  final SharedPreferencesAsync _preferences;

  UuidValue? _currentAccount() {
    final state = sessionController.state;
    if (state is! SessionSignedIn ||
        state.firebaseUid != _accountAuth.currentUserId) {
      return null;
    }
    return state.user?.id;
  }

  late final _voterRegistrationGateway = BackendVoterRegistrationGateway(
    _backendApi.voterRegistration,
  );

  /// Caso de uso eleitoral com a sessão atual e os adaptadores do dispositivo.
  late final voterRegistration = VoterRegistrationService(
    _voterRegistrationGateway,
    DeviceVoterKeys(),
    _currentAccount,
  );

  /// Configuração do programa de apadrinhamento (§ 9.4).
  ///
  /// A autorização é decidida pelo servidor; o serviço só recusa localmente
  /// valores claramente inválidos.
  late final programConfiguration = ProgramConfigurationService(
    BackendProgramConfigurationGateway(_backendApi.mentorship),
  );

  /// Inscrição e gerenciamento de participantes do apadrinhamento (§ 9.1).
  ///
  /// Elegibilidade, janela de inscrição e permissão de gestão são decididas
  /// pelo servidor; o serviço apenas repassa e classifica as recusas.
  late final participation = ParticipationService(
    BackendParticipationGateway(_backendApi.mentorship),
  );

  /// Pareamento manual de padrinhos e afilhados (§ 9.2).
  ///
  /// Permissão de gestão, papéis, situação dos participantes e capacidade são
  /// decididos pelo servidor; o serviço só recusa localmente a seleção
  /// incompleta e classifica as recusas.
  late final pairing = PairingService(
    BackendPairingGateway(_backendApi.mentorship),
  );

  /// Entrada de desenvolvimento do apadrinhamento (`MENTORSHIP_DEV_SESSION`).
  ///
  /// Autentica a conta Firebase de teste por e-mail e senha, sem a verificação
  /// institucional Microsoft. Só deve ser chamada pela entrada de teste de
  /// `MentorshipDevApp`, que não existe em builds de release.
  Future<void> signInMentorshipDev({
    required String email,
    required String password,
  }) => _accountAuth.signInWithPassword(email: email, password: password);

  final classifyVotingFailure = classifyElectionFailure;

  late final secretVoting = SecretVotingClient(
    _backendApi.ballots,
    _voterRegistrationGateway,
    _currentAccount,
    _preferences,
  );

  /// Consulta as eleições acessíveis no CA ativo.
  Future<List<ElectionSummary>> electionsFor(UuidValue academicCenter) =>
      _backendApi.ballots.listForAcademicCenter(academicCenter);

  /// Indica quem representará a comissão da nova eleição deste CA.
  Future<void> designateElectionCommission(
    UuidValue center,
    UuidValue id,
    UuidValue account,
  ) => _backendApi.ballots.designateCommission(center, id, account);

  /// Consulta eleições que aguardam configuração pela comissão.
  Future<List<ElectionPreparation>> electionPreparationsFor(UuidValue center) =>
      _backendApi.ballots.listPreparations(center);

  /// Agenda a eleição e guarda no dispositivo a chave da comissão no modo secreto.
  ///
  /// Se a conta mudar durante o preparo da chave, a nova sessão não envia a
  /// credencial gerada para a comissão anterior.
  Future<void> configureElection(UuidValue id, ElectionSetupDraft draft) async {
    final account = _currentAccount();
    final credential = draft.confidential
        ? await secretVoting
              .authority(id)
              .prepareCredential(id, slate: null, endsAt: draft.endsAt)
        : null;
    if (account == null || account != _currentAccount()) {
      throw Exception('A conta ativa mudou.');
    }

    await _backendApi.ballots.configureSetup(id, {
      'startsAt': draft.startsAt.toUtc().toIso8601String(),
      'endsAt': draft.endsAt.toUtc().toIso8601String(),
      'takeoverDate': draft.takeoverDate.toIso8601String().split('T').first,
      'modality': draft.confidential ? 'confidential' : 'identified',
      'credential': ?credential,
    });
  }

  Future<Map<String, dynamic>> electionDetails(
    UuidValue election, {
    int after = 0,
  }) => _backendApi.ballots.cycleDetails(election, after: after);

  Future<void> voteIdentified(UuidValue election, UuidValue? slate) =>
      _backendApi.ballots.voteIdentified(election, slate);

  Future<int?> mandateDuration(UuidValue center) =>
      _backendApi.ballots.mandateDuration(center);

  Future<void> saveMandateDuration(UuidValue center, int months) =>
      _backendApi.ballots.saveMandateDuration(center, months);

  /// Inscreve a chapa e guarda sua chave no aparelho de quem a representa.
  Future<void> enrollSlate(
    ElectionSummary election,
    SlateDraft draft, {
    required bool useCredential,
  }) async {
    final account = _currentAccount();
    final id = useCredential ? const Uuid().v4obj() : null;
    final credential = id == null
        ? null
        : await secretVoting
              .authority(election.id)
              .prepareCredential(id, slate: id, endsAt: election.endsAt);
    if (account == null || account != _currentAccount()) {
      throw Exception('A conta ativa mudou.');
    }

    await electionSlates.register(
      election.id,
      draft,
      slate: id,
      credential: credential,
    );
  }

  /// Integra a consulta e o cadastro de candidaturas ao catálogo eleitoral.
  late final electionSlates = BackendElectionSlatesGateway(_backendApi.ballots);

  /// Conta que poderá ser escolhida diretamente no formulário da própria chapa.
  InitialMember? get slateApplicant {
    final state = sessionController.state;
    if (state is! SessionSignedIn || _currentAccount() == null) return null;
    final user = state.user;
    if (user == null) return null;
    return (id: user.id, nickname: user.nickname ?? 'Minha conta');
  }

  /// Porta de consulta de eventos publicados e seus detalhes no backend.
  late final EventsGateway eventsGateway = BackendEventsGateway(
    _backendApi.events,
  );

  final MaterialDevice materialDevice = const PlatformMaterialDevice();
  final MaterialDevice financialFiles = const PlatformMaterialDevice(
    saveToDownloads: true,
  );

  Future<List<FinancialRecord>> financialEntries(UuidValue center) =>
      _backendApi.finance.list(center.uuid);

  Future<Uint8List> financialDocument(UuidValue center, String id) =>
      _backendApi.finance.download(center.uuid, id);

  Future<void> publishFinancialEntry(
    UuidValue center,
    FinancialRecord entry,
    PdfSelection pdf,
  ) => _backendApi.finance.publish(center.uuid, entry, pdf.name, pdf.bytes);

  MaterialsGateway materialsFor(UuidValue account, UuidValue academicCenter) =>
      BackendMaterialsGateway(_backendApi.materials, () {
        if (_currentAccount() != account) {
          throw const MaterialFailure('A conta ativa mudou.');
        }
      }, academicCenterId: academicCenter.uuid);

  /// Porta de acesso remoto do módulo de demandas.
  late final DemandsGateway demandsGateway = BackendDemandsGateway(
    _backendApi.demands,
  );

  /// Gateway de acesso ao módulo de FAQ no backend CApp.
  late final FaqGateway faqGateway = BackendFaqGateway(_backendApi.faq);

  /// Cria um controlador de FAQ vinculado ao Centro Acadêmico ativo.
  FaqController createFaqController({
    UuidValue? academicCenterId,
    String? academicCenterName,
    bool canManage = false,
  }) => FaqController(
    gateway: faqGateway,
    academicCenterId: academicCenterId,
    academicCenterName: academicCenterName,
    canManage: canManage,
  );

  /// Coordenação exposta à interface pela API pública do módulo.
  ///
  /// Construir a composição não inicia seu acompanhamento.
  final SessionController sessionController;

  /// Diagnóstico global de prontidão, independente da coordenação da sessão.
  ///
  /// A consulta inicial é solicitada por [start]; a interface pode pedir nova
  /// tentativa. A composição possui o controlador e interrompe suas notificações
  /// antes de fechar o transporte, ignorando conclusões tardias.
  final BackendReadinessController backendReadinessController;

  // Consulta pendências só enquanto o app está em primeiro plano.
  Timer? _electionTimer;
  AppLifecycleListener? _electionLifecycle;
  bool _checkingElectionTasks = false;

  Future<void> _checkElectionTasks() async {
    final account = _currentAccount();
    if (_checkingElectionTasks || account == null) return;
    _checkingElectionTasks = true;
    try {
      final tasks = await _backendApi.ballots.pendingAuthorityWork();
      for (final task in tasks) {
        if (_currentAccount() != account || _disposeFuture != null) return;
        final id = UuidValue.withFormatValidation(task['id'] as String);
        final authority = secretVoting.authority(id);
        try {
          if (task['manifestHash'] case final String hash) {
            await authority.contribute(hash);
          } else {
            await authority.register();
          }
        } on Exception {
          // Uma falha transitória ou troca de aparelho não impede as demais tarefas.
        } on StateError {
          // O segredo dessa autoridade pode pertencer a outro aparelho.
        }
      }
    } on Exception {
      // O próximo ciclo volta a consultar tarefas pendentes.
    } finally {
      _checkingElectionTasks = false;
    }
  }

  void _resumeElectionTasks() {
    _electionTimer ??= Timer.periodic(const Duration(seconds: 15), (_) {
      unawaited(_checkElectionTasks());
    });
    unawaited(_checkElectionTasks());
  }

  void _pauseElectionTasks() {
    _electionTimer?.cancel();
    _electionTimer = null;
  }

  /// Future compartilhado da primeira solicitação de encerramento.
  Future<void>? _disposeFuture;

  /// Inicializa o MSAL e conecta os recursos compartilhados.
  ///
  /// Deve ser aguardado depois do bootstrap Firebase.
  /// A inicialização não abre interfaces de autenticação.
  ///
  /// Falhas de configuração ou inicialização são propagadas.
  /// [backendBaseUrl] aponta para a raiz HTTPS, sem prefixo de versão.
  /// [microsoftClientId] e [microsoftAndroidRedirectUri] são configurações públicas
  /// do registro Android; valores vazios são rejeitados antes de montar a interface.
  /// Os recursos retornados são compartilhados até [dispose].
  static Future<AppDependencies> create({
    required String backendBaseUrl,
    required String microsoftClientId,
    required String microsoftAndroidRedirectUri,
  }) async {
    final msalClient = await createMsalClient(
      clientId: microsoftClientId,
      androidRedirectUri: microsoftAndroidRedirectUri,
    );

    final preferences = SharedPreferencesAsync();
    final firebaseMicrosoftAuth = await FirebaseAccountAuth.create(
      registry: AccountRegistry(preferences),
      factory: (name) async {
        final existing = Firebase.apps.where((app) => app.name == name);
        final app = existing.isNotEmpty
            ? existing.first
            : await Firebase.initializeApp(
                name: name,
                options: Firebase.app().options,
              );

        await initializeFirebaseAppCheck(app);

        return FirebaseAuth.instanceFor(app: app);
      },
      tokensFor: (auth, {microsoftObjectId}) {
        final identities = auth.currentUser?.providerData.where(
          (p) => p.providerId == 'microsoft.com',
        );
        final objectId = identities == null || identities.isEmpty
            ? null
            : identities.first.uid;

        return MsalMicrosoftTokenProvider.forAccount(
          msalClient,
          accountId: objectId ?? microsoftObjectId,
        );
      },
    );
    final sessionStore = PreferencesSessionStore(preferences);

    final backendApi = BackendApi(
      baseUrl: backendBaseUrl,
      getFirebaseIdToken: firebaseMicrosoftAuth.getFirebaseIdToken,
      getFirebaseAppCheckToken: () => FirebaseAppCheck.instance.getToken(),
    );

    final identityGateway = BackendInstitutionalIdentityGateway(
      backendApi.identity,
    );

    final authService = InstitutionalAuthService(
      identityGateway: identityGateway,
      microsoftSignIn: firebaseMicrosoftAuth,
      authSession: firebaseMicrosoftAuth,
    );

    return AppDependencies._(
      backendApi: backendApi,
      accountAuth: firebaseMicrosoftAuth,
      preferences: preferences,
      backendReadinessController: BackendReadinessController(
        checkReadiness: backendApi.monitoring.getReadiness,
      ),
      sessionController: SessionController(
        authSession: firebaseMicrosoftAuth,
        sessionStore: sessionStore,
        authService: authService,
        accountAuthentication: firebaseMicrosoftAuth,
        accountGateway: identityGateway,
        accountProfileStore: PreferencesAccountProfileStore(preferences),
      ),
    );
  }

  /// Inicia a sessão e a consulta de prontidão sem aguardar os resultados.
  ///
  /// Cada controlador publica sua conclusão ou falha independentemente. Chamadas
  /// repetidas preservam as guardas de início e não repetem a consulta automática.
  /// Lança StateError depois de solicitar encerramento; outras falhas síncronas
  /// não capturadas propagam. Falha de prontidão não desfaz a restauração local.
  void start() {
    if (_disposeFuture != null) {
      throw StateError('As dependências estão sendo ou já foram encerradas');
    }

    sessionController.start();
    backendReadinessController.start();
    if (_electionLifecycle == null) {
      _electionLifecycle = AppLifecycleListener(
        onResume: _resumeElectionTasks,
        onPause: _pauseElectionTasks,
        onDetach: _pauseElectionTasks,
      );
      _resumeElectionTasks();
    }
  }

  /// Solicita encerramento e compartilha seu resultado entre chamadas.
  ///
  /// Interrompe notificações de prontidão, aguarda o controlador de sessão e
  /// fecha o transporte mesmo se aquele falhar. Não aguarda a consulta de rede.
  /// Não executa logout, remove cache ou desfaz efeitos no backend.
  /// O proprietário deve aguardar ou acompanhar a falha do Future.
  Future<void> dispose() => _disposeFuture ??= _disposeResources();

  /// Fecha os recursos próprios na ordem inversa de sua utilização.
  ///
  /// Falhas propagam; se o fechamento do transporte também lançar no finally,
  /// essa última exceção substitui a anterior segundo a semântica do Dart.
  Future<void> _disposeResources() async {
    _pauseElectionTasks();
    _electionLifecycle?.dispose();
    backendReadinessController.dispose();

    try {
      await sessionController.dispose();
    } finally {
      try {
        await _accountAuth.dispose();
      } finally {
        _backendApi.close(force: true);
      }
    }
  }
}
