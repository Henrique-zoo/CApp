import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:uuid/uuid.dart';

import '../serialization/election_json.dart';
import 'ballot_dto.dart';

/// A decodificação JSON do Dio valida a sintaxe, mas sua conversão para Map
/// perderia nomes repetidos. Confira os nomes no texto original antes disso.
String _decodeEvidence(
  List<int> bytes,
  RequestOptions _,
  ResponseBody response,
) {
  final text = utf8.decode(bytes);
  if (response.statusCode < 200 || response.statusCode >= 300) return text;
  return checkElectionJson(text);
}

/// O quadro é público. O voto e o recibo pessoal usam a sessão autenticada.
final class BallotApi {
  BallotApi(this._dio);
  final Dio _dio;

  /// Registra a indicação da comissão no CA ativo.
  Future<void> designateCommission(
    UuidValue center,
    UuidValue id,
    UuidValue account,
  ) async {
    _requireHttps();
    await _dio.post<void>(
      '/academic-centers/${center.uuid}/elections',
      data: {'id': id.uuid, 'commissionAccountId': account.uuid},
      options: Options(extra: _setupAuth, followRedirects: false),
    );
  }

  /// Consulta as preparações que a conta pode visualizar.
  Future<List<({UuidValue id, String representative, bool canConfigure})>>
  listPreparations(UuidValue center) async {
    _requireHttps();
    final response = await _dio.get<List<dynamic>>(
      '/academic-centers/${center.uuid}/elections/preparations',
      options: Options(extra: _setupAuth, followRedirects: false),
    );

    final rows = response.data;
    if (rows == null) {
      throw const FormatException('Lista de preparações ausente');
    }
    return rows.map((row) {
      if (row case {
        'id': final String id,
        'representative': final String representative,
        'canConfigure': final bool canConfigure,
      }) {
        return (
          id: UuidValue.withFormatValidation(id),
          representative: representative,
          canConfigure: canConfigure,
        );
      }
      throw const FormatException('Preparação eleitoral inválida');
    }).toList();
  }

  /// Envia o calendário definido pela comissão.
  Future<void> configureSetup(UuidValue id, Map<String, Object?> body) async {
    _requireHttps();
    await _dio.put<void>(
      '/elections/${id.uuid}/setup',
      data: body,
      options: Options(extra: _setupAuth, followRedirects: false),
    );
  }

  /// Lê as candidaturas da eleição e as opções para a conta autenticada.
  Future<SlateOptionsResponse> slateOptions(UuidValue id) async {
    _requireHttps();
    final response = await _dio.get<Map<String, dynamic>>(
      '/elections/${id.uuid}/slates',
      options: Options(extra: _setupAuth, followRedirects: false),
    );
    final body =
        response.data ?? (throw const FormatException('Chapas ausentes'));
    final deadline = body['registrationEndsAt'] as String?;
    return (
      registrationEndsAt: deadline == null ? null : DateTime.parse(deadline),
      canRegister: body['canRegister'] as bool,
      roles: [
        for (final role in (body['roles'] as List).cast<Map<String, dynamic>>())
          (
            id: UuidValue.withFormatValidation(role['id'] as String),
            name: role['name'] as String,
            required: role['required'] as bool,
            maxMembers: role['maxMembers'] as int,
          ),
      ],
      slates: [
        for (final slate
            in (body['slates'] as List).cast<Map<String, dynamic>>())
          (
            id: UuidValue.withFormatValidation(slate['id'] as String),
            name: slate['name'] as String,
            representative: slate['representative'] as bool,
          ),
      ],
    );
  }

  /// Entrega os cargos escolhidos e identifica o representante pela sessão.
  Future<void> registerSlate(UuidValue id, Map<String, Object> body) async {
    _requireHttps();
    await _dio.post<void>(
      '/elections/${id.uuid}/slates',
      data: body,
      options: Options(extra: _setupAuth, followRedirects: false),
    );
  }

  /// Carrega fase, resultado e página do quadro para a sessão atual.
  Future<Map<String, dynamic>> cycleDetails(
    UuidValue election, {
    int after = 0,
  }) async {
    _requireHttps();
    final response = await _dio.get<Map<String, dynamic>>(
      '/elections/${election.uuid}/details',
      queryParameters: {'after': after},
      options: Options(extra: _setupAuth),
    );
    return response.data ??
        (throw const FormatException('Eleição indisponível'));
  }

  /// Envia o voto da própria conta em uma eleição identificada.
  Future<void> voteIdentified(UuidValue election, UuidValue? slate) async {
    _requireHttps();
    await _dio.post<void>(
      '/elections/${election.uuid}/identified-ballots',
      data: {'slateId': slate?.uuid},
      options: Options(extra: _setupAuth),
    );
  }

  /// Lê a duração definida pela gestão para as próximas eleições.
  Future<int?> mandateDuration(UuidValue center) async {
    _requireHttps();
    return (await _dio.get<Map<String, dynamic>>(
          '/academic-centers/${center.uuid}/elections/mandate-duration',
          options: Options(extra: _setupAuth),
        )).data?['months']
        as int?;
  }

  /// Define quantos meses duram os novos mandatos eleitos pelo CA.
  Future<void> saveMandateDuration(UuidValue center, int months) async {
    _requireHttps();
    await _dio.put<void>(
      '/academic-centers/${center.uuid}/elections/mandate-duration',
      data: {'months': months},
      options: Options(extra: _setupAuth),
    );
  }

  /// Consulta inscrições de chave e contribuições pendentes da própria conta.
  Future<List<Map<String, dynamic>>> pendingAuthorityWork() async {
    _requireHttps();
    final response = await _dio.get<List<dynamic>>(
      '/elections/authority-tasks',
      options: Options(extra: _setupAuth),
    );
    return response.data?.cast<Map<String, dynamic>>() ?? const [];
  }

  static const _setupAuth = {'firebaseAuth': true, 'firebaseAppCheck': true};

  void _requireHttps() {
    if (!Uri.parse(_dio.options.baseUrl).isScheme('https')) {
      throw StateError('A votação exige HTTPS');
    }
  }

  /// Lista as eleições que a conta pode abrir no Centro Acadêmico selecionado.
  Future<List<ElectionCatalogResponse>> listForAcademicCenter(
    UuidValue center,
  ) async {
    _requireHttps();
    final response = await _dio.get<List<dynamic>>(
      '/academic-centers/${center.uuid}/elections',
      options: Options(
        extra: const {'firebaseAuth': true, 'firebaseAppCheck': true},
      ),
    );

    final rows = response.data;
    if (rows == null) {
      throw const FormatException('Catálogo eleitoral inválido');
    }
    return rows.map((row) {
      if (row case {
        'id': final String id,
        'startsAt': final String start,
        'endsAt': final String end,
        'status': final String status,
      }) {
        return (
          id: UuidValue.withFormatValidation(id),
          startsAt: DateTime.parse(start),
          endsAt: DateTime.parse(end),
          status: status,
        );
      }
      throw const FormatException('Eleição inválida no catálogo');
    }).toList();
  }

  Future<Map<String, dynamic>> board(UuidValue id) async {
    _requireHttps();
    final response = await _dio.get<Map<String, dynamic>>(
      '/elections/${id.uuid}/board',
      options: Options(
        followRedirects: false,
        responseDecoder: _decodeEvidence,
      ),
    );
    return response.data ?? (throw const FormatException('Quadro vazio'));
  }

  /// Lê as contribuições públicas e o resultado confirmado da eleição.
  Future<Map<String, dynamic>> tally(UuidValue id) async {
    _requireHttps();
    final response = await _dio.get<Map<String, dynamic>>(
      '/elections/${id.uuid}/tally',
      options: Options(
        followRedirects: false,
        responseDecoder: _decodeEvidence,
      ),
    );
    return response.data ?? (throw const FormatException('Apuração ausente'));
  }

  Future<RecordedBallotDto> submit(
    UuidValue id,
    BallotSubmissionDto envelope,
    void Function() guard,
  ) async {
    _requireHttps();
    guard();
    final response = await _dio.post<Map<String, dynamic>>(
      '/elections/${id.uuid}/ballots',
      data: jsonEncode(envelope.toJson()),
      options: _authenticated(guard),
    );
    guard();
    final data = RecordedBallotDto.fromJson(response.data);
    if ((response.statusCode != 201 && response.statusCode != 200) ||
        data.recovered != (response.statusCode == 200)) {
      throw const FormatException('Confirmação de voto inválida');
    }
    return data;
  }

  Future<Map<String, dynamic>> receipt(
    UuidValue id,
    void Function() guard,
  ) async {
    _requireHttps();
    guard();
    final response = await _dio.get<Map<String, dynamic>>(
      '/elections/${id.uuid}/receipts/me',
      options: _authenticated(guard),
    );
    guard();
    return response.data ?? (throw const FormatException('Recibo vazio'));
  }

  /// Consulta a designação de autoridade da conta autenticada.
  Future<Map<String, dynamic>> authority(
    UuidValue id,
    void Function() guard,
  ) async {
    _requireHttps();
    guard();
    final response = await _dio.get<Map<String, dynamic>>(
      '/elections/${id.uuid}/authority/me',
      options: _authenticated(guard),
    );
    guard();
    return response.data ?? (throw const FormatException('Designação ausente'));
  }

  /// Cadastra a credencial criptográfica da autoridade designada.
  Future<Map<String, dynamic>> registerAuthority(
    UuidValue id,
    String envelope,
    void Function() guard,
  ) => _submitAuthority('/elections/${id.uuid}/authority/me', envelope, guard);

  /// Publica o manifesto a pedido da comissão desta eleição.
  Future<Map<String, dynamic>> publishManifest(
    UuidValue id,
    void Function() guard,
  ) => _submitAuthority('/elections/${id.uuid}/manifest', null, guard);

  /// Atualiza o período vigente pela conta que representa a comissão.
  Future<void> reschedule(
    UuidValue id,
    DateTime startsAt,
    DateTime endsAt,
    String reason,
    void Function() guard,
  ) async {
    await _submitAuthority(
      '/elections/${id.uuid}/period',
      jsonEncode({
        'startsAt': startsAt.toUtc().toIso8601String().replaceFirst(
          '.000Z',
          'Z',
        ),
        'endsAt': endsAt.toUtc().toIso8601String().replaceFirst('.000Z', 'Z'),
        'reason': reason,
      }),
      guard,
    );
  }

  /// Registra o motivo do cancelamento pela comissão.
  Future<void> cancel(
    UuidValue id,
    String reason,
    void Function() guard,
  ) async {
    await _submitAuthority(
      '/elections/${id.uuid}/cancellation',
      jsonEncode({'reason': reason}),
      guard,
    );
  }

  /// Entrega a contribuição assinada para o termo de encerramento.
  Future<Map<String, dynamic>> contribute(
    UuidValue id,
    UuidValue authority,
    String envelope,
    void Function() guard,
  ) => _submitAuthority(
    '/elections/${id.uuid}/tally/shares/${authority.uuid}',
    envelope,
    guard,
  );

  Future<Map<String, dynamic>> _submitAuthority(
    String path,
    String? envelope,
    void Function() guard,
  ) async {
    _requireHttps();
    guard();
    final response = await _dio.put<Map<String, dynamic>>(
      path,
      data: envelope,
      options: _authenticated(guard),
    );
    guard();
    return response.data ??
        (throw const FormatException('Confirmação de autoridade ausente'));
  }

  Options _authenticated(void Function() guard) => Options(
    contentType: Headers.jsonContentType,
    followRedirects: false,
    responseDecoder: _decodeEvidence,
    extra: {
      'firebaseAuth': true,
      'firebaseAppCheck': true,
      'firebaseAuthGuard': guard,
    },
  );
}
