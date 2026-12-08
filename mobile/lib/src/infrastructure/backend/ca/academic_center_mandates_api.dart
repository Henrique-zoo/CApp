/// Transporte da consulta de gestão de Centros Acadêmicos.
///
/// A conta e o atestado do aplicativo acompanham a consulta pelo transporte
/// compartilhado. O adaptador do módulo interpreta o JSON e a ausência de mandato.
library;

import 'package:dio/dio.dart';
import 'package:uuid/uuid.dart';

/// Acesso à representação HTTP do mandato vigente de um CA.
final class AcademicCenterMandatesApi {
  const AcademicCenterMandatesApi(this._dio);

  final Dio _dio;

  String _path(UuidValue id) => '/academic-centers/${id.uuid}/mandates';

  Options _authenticated() =>
      Options(extra: const {'firebaseAuth': true, 'firebaseAppCheck': true});

  /// Consulta o mandato vigente identificado pelo UUID do CA.
  Future<Response<Map<String, dynamic>>> current(UuidValue id) =>
      _dio.get('${_path(id)}/current', options: _authenticated());

  /// Lista os mandatos anteriores do CA informado.
  Future<Response<List<dynamic>>> history(UuidValue id) =>
      _dio.get('${_path(id)}/history', options: _authenticated());

  Future<Response<Map<String, dynamic>>> managementOptions(UuidValue id) =>
      _dio.get('${_path(id)}/management-options', options: _authenticated());

  Future<void> createRole(UuidValue id, Map<String, Object?> body) =>
      _dio.post<void>(
        '/academic-centers/${id.uuid}/roles',
        data: body,
        options: _authenticated(),
      );

  Future<void> archiveRole(UuidValue id, UuidValue role) => _dio.delete<void>(
    '/academic-centers/${id.uuid}/roles/${role.uuid}',
    options: _authenticated(),
  );

  Future<void> updateRoleCapacity(UuidValue id, UuidValue role, int capacity) =>
      _dio.patch<void>(
        '/academic-centers/${id.uuid}/roles/${role.uuid}',
        data: {'maxMembers': capacity},
        options: _authenticated(),
      );

  Future<void> link(
    UuidValue id,
    UuidValue mandate,
    Map<String, Object?> body,
  ) => _dio.post<void>(
    '${_path(id)}/${mandate.uuid}/members',
    data: body,
    options: _authenticated(),
  );

  Future<void> unlink(UuidValue id, UuidValue mandate, UuidValue member) =>
      _dio.post<void>(
        '${_path(id)}/${mandate.uuid}/members/${member.uuid}/disaffiliate',
        options: _authenticated(),
      );

  Future<void> conclude(UuidValue id) =>
      _dio.post<void>('${_path(id)}/conclude', options: _authenticated());

  Future<void> transition(UuidValue id, Map<String, Object?> body) =>
      _dio.post<void>(
        '${_path(id)}/transition',
        data: body,
        options: _authenticated(),
      );
}
