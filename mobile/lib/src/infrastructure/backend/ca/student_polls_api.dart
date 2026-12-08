/// Transporte autenticado das consultas estudantis.
library;

import 'package:dio/dio.dart';
import 'package:uuid/uuid.dart';

/// Cliente HTTP do recurso de enquetes do CA.
final class StudentPollsApi {
  const StudentPollsApi(this._dio);

  final Dio _dio;

  String _path(UuidValue center, [UuidValue? poll]) =>
      '/academic-centers/${center.uuid}/polls'
      '${poll == null ? '' : '/${poll.uuid}'}';

  Options _authenticated() =>
      Options(extra: const {'firebaseAuth': true, 'firebaseAppCheck': true});

  Future<List<dynamic>> list(UuidValue center) async =>
      (await _dio.get<List<dynamic>>(
        _path(center),
        options: _authenticated(),
      )).data!;

  Future<Map<String, dynamic>> details(
    UuidValue center,
    UuidValue poll,
  ) async => (await _dio.get<Map<String, dynamic>>(
    _path(center, poll),
    options: _authenticated(),
  )).data!;

  Future<void> create(UuidValue center, Map<String, Object?> draft) =>
      _dio.post<void>(_path(center), data: draft, options: _authenticated());

  Future<void> vote(UuidValue center, UuidValue poll, UuidValue option) =>
      _dio.post<void>(
        '${_path(center, poll)}/votes',
        data: {'optionId': option.uuid},
        options: _authenticated(),
      );

  Future<Map<String, dynamic>> close(UuidValue center, UuidValue poll) async =>
      (await _dio.post<Map<String, dynamic>>(
        '${_path(center, poll)}/close',
        options: _authenticated(),
      )).data!;

  Future<List<dynamic>> discussion(UuidValue center, UuidValue poll) async =>
      (await _dio.get<List<dynamic>>(
        '${_path(center, poll)}/discussion',
        options: _authenticated(),
      )).data!;

  Future<void> discuss(UuidValue center, UuidValue poll, String body) =>
      _dio.post<void>(
        '${_path(center, poll)}/discussion',
        data: {'body': body},
        options: _authenticated(),
      );
}
