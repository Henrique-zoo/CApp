/// Dependências controladas do fluxo interno, compartilhadas por testes de aplicação e UI.
///
/// O harness monta o SessionController e o caso de uso reais. As portas registram
/// obtenção de credenciais, consultas e mutações, permitindo testar a separação
/// entre Firebase, perfil interno e sincronização Microsoft sem serviços remotos.
library;

import 'package:capp/src/modules/identity/identity.dart';
import 'package:capp/src/modules/identity/application/institutional_auth_service.dart';

import 'identity_fakes.dart';
export 'identity_fakes.dart'
    show testFavoriteAcademicCenterId, testInternalUser;

final accountTestNow = DateTime.utc(2026, 11, 11);

const testProfileCompletion = ProfileCompletion(
  nickname: 'Apelido',
  currentSemester: 4,
  institutionEntrySemester: '2023.2',
  favoriteAcademicCenterId: testFavoriteAcademicCenterId,
);

class AccountIdentityHarness {
  AccountIdentityHarness({
    String? uid = 'a',
    String? suggestedEmail,
    String? institutionalName = 'Pessoa Exemplo',
    bool student = false,
    String? courseName = 'Engenharia de Software',
    String? courseDisplayName,
  }) : auth = FakeAuthSession(uid) {
    accounts = FakeAccountAuthentication(auth);
    proof = testVerification(
      expiresAt: accountTestNow.add(const Duration(days: 120)),
      name: institutionalName,
      student: student,
      courseName: courseName,
      courseDisplayName: courseDisplayName,
    );
    identity = FakeIdentityGateway(proof)..suggestedEmail = suggestedEmail;
    gateway = FakeAccountGateway(testInternalUser(), proof);
    identity.userProvider = () => gateway.user;
    identity.resolveUid = () => auth.currentUserId;
    gateway.proofProvider = () => identity.verifiedByUid[auth.currentUserId];
    ms = FakeMicrosoftSignIn(auth);
    controller = _newController();
  }

  DateTime currentTime = accountTestNow;
  final FakeAuthSession auth;
  final store = FakeSessionStore();
  final users = FakeAccountProfileStore();
  late final InstitutionalVerification proof;
  late final FakeIdentityGateway identity;
  late final FakeMicrosoftSignIn ms;
  late final FakeAccountAuthentication accounts;
  late final FakeAccountGateway gateway;
  late SessionController controller;

  SessionController _newController() => SessionController(
    authSession: auth,
    sessionStore: store,
    authService: InstitutionalAuthService(
      identityGateway: identity,
      microsoftSignIn: ms,
      authSession: auth,
    ),
    now: () => currentTime,
    accountAuthentication: accounts,
    accountGateway: gateway,
    accountProfileStore: users,
  );

  /// Recria o controlador com as mesmas portas do dispositivo.
  ///
  /// Permite testar o relogin sem preservar o estado do controlador anterior,
  /// mantendo somente a identidade do SDK e os registros das portas locais.
  Future<void> restart() async {
    await controller.dispose();
    controller = _newController();
  }

  Future<void> start() async {
    controller.start();
    await flushSessionEvents();
  }

  Future<void> dispose() async {
    await controller.dispose();
    await auth.close();
  }
}
