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

  /// Consulta o mandato vigente identificado pelo UUID do CA.
  Future<Response<Map<String, dynamic>>> current(UuidValue id) => _dio.get(
    '/academic-centers/${id.uuid}/mandates/current',
    options: Options(
      extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
    ),
  );

  /// Lista os mandatos anteriores do CA informado.
  Future<Response<List<dynamic>>> history(UuidValue id) => _dio.get(
    '/academic-centers/${id.uuid}/mandates/history',
    options: Options(
      extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
    ),
  );
}
