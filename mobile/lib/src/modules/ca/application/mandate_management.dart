/// Contratos para manter a composição e registrar a sucessão de uma gestão.
library;

import 'package:uuid/uuid.dart';

import 'academic_center_creation.dart';

typedef MandateRole = ({
  UuidValue id,
  String name,
  bool required,
  int maxMembers,
  bool custom,
});
typedef MandateManagementOptions = ({
  bool canManage,
  bool canTransition,
  List<MandateRole> roles,
  List<RolePermission> rolePermissions,
});
typedef ManagedMandate = ({
  UuidValue id,
  String? title,
  List<({UuidValue id, UuidValue? userId, String name, String role})> members,
});
typedef SuccessorMandate = ({
  String? title,
  String startDate,
  String endDate,
  List<({UuidValue userId, UuidValue roleId})> assignments,
});

abstract interface class MandateManagementGateway {
  Future<MandateManagementOptions> options(UuidValue center);
  Future<ManagedMandate?> current(UuidValue center);
  Future<void> createRole(UuidValue center, CustomRole role);
  Future<void> archiveRole(UuidValue center, UuidValue role);
  Future<void> updateRoleCapacity(
    UuidValue center,
    UuidValue role,
    int capacity,
  );
  Future<void> link(
    UuidValue center,
    UuidValue mandate,
    InitialMember member,
    MandateRole role,
  );
  Future<void> unlink(UuidValue center, UuidValue mandate, UuidValue member);
  Future<void> conclude(UuidValue center);
  Future<void> transition(UuidValue center, SuccessorMandate successor);
}

class MandateManagementFailure implements Exception {
  const MandateManagementFailure(this.message);
  final String message;
}
