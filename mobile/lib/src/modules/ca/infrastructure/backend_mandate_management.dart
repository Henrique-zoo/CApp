/// Adapta as operações de composição e sucessão da gestão.
library;

import 'package:dio/dio.dart';
import 'package:uuid/uuid.dart';

import '../../../infrastructure/backend/ca/academic_center_mandates_api.dart';
import '../application/academic_center_creation.dart';
import '../application/mandate_management.dart';

final class BackendMandateManagement implements MandateManagementGateway {
  const BackendMandateManagement(this._api);
  final AcademicCenterMandatesApi _api;

  @override
  Future<MandateManagementOptions> options(UuidValue center) =>
      _request(() async {
        final data = (await _api.managementOptions(center)).data!;
        return (
          canManage: data['canManage'] as bool,
          canTransition: data['canTransition'] as bool,
          roles: [
            for (final item
                in (data['roles'] as List).cast<Map<String, dynamic>>())
              (
                id: UuidValue.withFormatValidation(item['id'] as String),
                name: item['name'] as String,
                required: item['required'] as bool,
                maxMembers: item['maxMembers'] as int,
                custom: item['custom'] == true,
              ),
          ],
          rolePermissions: [
            for (final entry in (data['rolePermissions'] as List? ?? const []))
              (id: entry['id'] as String, label: entry['label'] as String),
          ],
        );
      });

  @override
  Future<ManagedMandate?> current(UuidValue center) => _request(() async {
    try {
      final data = (await _api.current(center)).data!;
      return (
        id: UuidValue.withFormatValidation(data['id'] as String),
        title: data['title'] as String?,
        members: [
          for (final member
              in (data['members'] as List).cast<Map<String, dynamic>>())
            if (member['isActive'] == true)
              (
                id: UuidValue.withFormatValidation(member['id'] as String),
                userId: switch (member['userId']) {
                  final String id => UuidValue.withFormatValidation(id),
                  _ => null,
                },
                name: member['name'] as String,
                role: member['role'] as String,
              ),
        ],
      );
    } on DioException catch (failure) {
      if (_code(failure) == 'no_active_mandate') return null;
      rethrow;
    }
  });

  @override
  Future<void> createRole(UuidValue center, CustomRole role) => _request(
    () => _api.createRole(center, {
      'name': role.name,
      'maxMembers': role.maxMembers,
      'permissions': [for (final permission in role.permissions) permission.id],
    }),
  );

  @override
  Future<void> archiveRole(UuidValue center, UuidValue role) =>
      _request(() => _api.archiveRole(center, role));

  @override
  Future<void> updateRoleCapacity(
    UuidValue center,
    UuidValue role,
    int capacity,
  ) => _request(() => _api.updateRoleCapacity(center, role, capacity));

  @override
  Future<void> link(
    UuidValue center,
    UuidValue mandate,
    InitialMember member,
    MandateRole role,
  ) => _request(
    () => _api.link(center, mandate, {
      'name': member.nickname,
      'role': role.name,
      'userId': member.id.uuid,
    }),
  );

  @override
  Future<void> unlink(UuidValue center, UuidValue mandate, UuidValue member) =>
      _request(() => _api.unlink(center, mandate, member));

  @override
  Future<void> conclude(UuidValue center) =>
      _request(() => _api.conclude(center));

  @override
  Future<void> transition(UuidValue center, SuccessorMandate successor) =>
      _request(
        () => _api.transition(center, {
          'title': successor.title,
          'startDate': successor.startDate,
          'endDate': successor.endDate,
          'assignments': [
            for (final assignment in successor.assignments)
              {
                'userId': assignment.userId.uuid,
                'roleId': assignment.roleId.uuid,
              },
          ],
        }),
      );

  String? _code(DioException failure) {
    final data = failure.response?.data;
    final error = data is Map ? data['error'] : null;
    return error is Map ? error['code'] as String? : null;
  }

  Future<T> _request<T>(Future<T> Function() call) async {
    try {
      return await call();
    } on DioException catch (failure) {
      throw MandateManagementFailure(switch (_code(failure)) {
        'role_capacity_exceeded' =>
          'O cargo já atingiu seu limite de integrantes.',
        'last_management_administrator' || 'last_manager' =>
          'A gestão precisa manter pelo menos um administrador.',
        'invalid_successor_management' =>
          'Confira os cargos obrigatórios e seus integrantes.',
        'invalid_mandate_dates' => 'Confira o período do mandato.',
        'role_name_taken' => 'Já existe um cargo com esse nome.',
        'role_in_use' => 'Desvincule os integrantes antes de arquivar o cargo.',
        'role_permission_not_held' =>
          'Sua conta só pode conceder suas próprias permissões.',
        'invalid_role' => 'Confira o nome e o limite de integrantes.',
        'user_not_permitted_in_ca' =>
          'Sua conta não pode alterar a gestão deste CA.',
        _ => 'Não foi possível concluir a operação. Tente novamente.',
      });
    }
  }
}
