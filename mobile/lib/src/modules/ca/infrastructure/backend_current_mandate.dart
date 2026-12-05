/// Tradução da consulta HTTP de mandato vigente para a página do CA.
///
/// O servidor distingue a ausência de gestão vigente de uma falha de acesso
/// ou de consulta. Essa distinção permite à página oferecer nova tentativa
/// apenas para falhas.
library;

import 'package:dio/dio.dart';
import 'package:uuid/uuid.dart';

import '../../../infrastructure/backend/ca/academic_center_mandates_api.dart';
import '../application/current_mandate.dart';

/// Consulta o mandato que está em vigor no CA informado.
final class BackendCurrentMandate {
  const BackendCurrentMandate(this._api);

  final AcademicCenterMandatesApi _api;

  /// Retorna a gestão e seus membros ativos, ou `null` se não houver mandato.
  Future<CurrentMandate?> load(UuidValue id) async {
    try {
      final response = await _api.current(id);
      final data = response.data!;
      final members = (data['members'] as List).cast<Map<String, dynamic>>();

      return (
        title: data['title'] as String?,
        startDate: DateTime.parse(data['startDate'] as String),
        endDate: DateTime.parse(data['endDate'] as String),
        members: [
          for (final member in members)
            if (member['isActive'] as bool)
              (name: member['name'] as String, role: member['role'] as String),
        ],
      );
    } on DioException catch (failure) {
      final response = failure.response;
      final data = response?.data;
      if (response?.statusCode == 404 &&
          data is Map &&
          data['error'] is Map &&
          data['error']['code'] == 'no_active_mandate') {
        return null;
      }
      rethrow;
    }
  }
}
