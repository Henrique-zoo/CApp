/// Transporte da prestação de contas institucional.
library;

import 'dart:convert';
import 'dart:typed_data';

import 'package:dio/dio.dart';

typedef FinancialEntry = ({
  String id,
  bool income,
  String description,
  int amountCents,
});

final class FinanceApi {
  const FinanceApi(this._dio);
  final Dio _dio;

  String _path(String center) => '/academic-centers/$center/financial-entries';

  Options _auth({ResponseType? responseType}) => Options(
    responseType: responseType,
    extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
  );

  Future<List<FinancialEntry>> list(String center) async {
    final response = await _dio.get<List<dynamic>>(
      _path(center),
      options: _auth(),
    );
    return [
      for (final row in response.data!.cast<Map<String, dynamic>>())
        (
          id: row['id'] as String,
          income: row['kind'] == 'income',
          description: row['description'] as String,
          amountCents: row['amountCents'] as int,
        ),
    ];
  }

  Future<Uint8List> download(String center, String id) async {
    final response = await _dio.get<List<int>>(
      '${_path(center)}/$id/document',
      options: _auth(responseType: ResponseType.bytes),
    );
    final bytes = response.data;
    final mimeType = response.headers.value('content-type')?.split(';').first;
    if (mimeType != 'application/pdf' || bytes == null || bytes.isEmpty) {
      throw const FormatException(
        'O servidor não devolveu um comprovante PDF.',
      );
    }
    return Uint8List.fromList(bytes);
  }

  Future<void> publish(
    String center,
    FinancialEntry entry,
    String fileName,
    Uint8List file,
  ) => _dio.post<void>(
    _path(center),
    options: _auth(),
    data: FormData.fromMap({
      'metadata': jsonEncode({
        'id': entry.id,
        'kind': entry.income ? 'income' : 'expense',
        'description': entry.description,
        'amountCents': entry.amountCents,
      }),
      'file': MultipartFile.fromBytes(
        file,
        filename: fileName,
        contentType: DioMediaType('application', 'pdf'),
      ),
    }),
  );
}
