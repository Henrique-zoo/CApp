/// Persistência da fotografia interna para retomar a interface sem rede.
///
/// A fotografia é associada ao UID autenticado e nunca substitui autorização
/// backend. A validade institucional continua no SessionStore.
library;

import 'package:uuid/uuid.dart';

import '../models/internal_user.dart';
import 'account_gateway.dart';

/// Escolha de navegação em cache, vinculada à instituição confirmada da conta.
typedef SavedAcademicCenter = ({
  UuidValue institutionId,
  AcademicCenterOption center,
});

abstract interface class AccountProfileStore {
  Future<InternalUser?> loadUser(String firebaseUid);

  Future<void> saveUser(String firebaseUid, InternalUser user);

  /// Retoma o último contexto usado no dispositivo por esta conta.
  Future<SavedAcademicCenter?> loadAcademicCenter(String firebaseUid);

  /// Persiste a seleção sem alterar o CA favorito do perfil interno.
  Future<void> saveAcademicCenter(
    String firebaseUid,
    SavedAcademicCenter value,
  );

  /// Remove a fotografia do usuário e seu último contexto de navegação.
  Future<void> removeUser(String firebaseUid);
}
