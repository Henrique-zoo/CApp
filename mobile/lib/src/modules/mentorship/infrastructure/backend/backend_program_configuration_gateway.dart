/// Adaptador HTTP da porta de configuração do programa de apadrinhamento.
///
/// Converte os DTOs de rede em modelos de aplicação e traduz o envelope
/// `ApiError` e as falhas de transporte em [ProgramConfigurationFailure]. Não
/// repete requisições nem guarda estado.
library;

import 'package:dio/dio.dart';
import 'package:json_annotation/json_annotation.dart'
    show CheckedFromJsonException;
import 'package:uuid/uuid.dart';

import '../../../../infrastructure/backend/mentorship/mentorship.dart';
import '../../application/models/matching_strategy.dart';
import '../../application/models/mentorship_program.dart';
import '../../application/models/program_configuration.dart';
import '../../application/models/program_status.dart';
import '../../application/models/reconfiguration_effect.dart';
import '../../application/ports/program_configuration_gateway.dart';
import '../../application/program_configuration_failure.dart';

/// Implementação de [ProgramConfigurationGateway] sobre [MentorshipApi].
final class BackendProgramConfigurationGateway
    implements ProgramConfigurationGateway {
  /// Cria o adaptador sobre o cliente HTTP já configurado.
  BackendProgramConfigurationGateway(this._api);

  final MentorshipApi _api;

  @override
  Future<List<MentorshipProgram>> listPrograms(String caId) => _request(
    () async {
      final programs = await _api.listPrograms(UuidValue.withValidation(caId));
      return programs.map(_toProgram).toList(growable: false);
    },
  );

  @override
  Future<MentorshipProgram> create(String caId, ProgramConfiguration config) =>
      _request(() async {
        final response = await _api.createProgram(
          UuidValue.withValidation(caId),
          _toRequest(config),
        );
        return _toProgram(response);
      });

  @override
  Future<MentorshipProgram> read(String programId) => _request(() async {
    final response = await _api.readConfiguration(_programId(programId));
    return _toProgram(response);
  });

  @override
  Future<ConfiguredProgram> configure(
    String programId,
    ProgramConfiguration config,
  ) => _request(() async {
    final response = await _api.configureProgram(
      _programId(programId),
      _toRequest(config),
    );
    return ConfiguredProgram(
      program: _toProgram(response.program),
      effect: _toEffect(response.effect),
    );
  });

  @override
  Future<MentorshipProgram> open(String programId) => _request(() async {
    final response = await _api.openProgram(_programId(programId));
    return _toProgram(response);
  });

  @override
  Future<MentorshipProgram> close(String programId) => _request(() async {
    final response = await _api.closeProgram(_programId(programId));
    return _toProgram(response);
  });

  static UuidValue _programId(String id) => UuidValue.withValidation(id);

  /// Traduz falhas de transporte, de contrato e do envelope de erro.
  ///
  /// Identificador local malformado (`FormatException` antes da rede) e corpo
  /// de sucesso fora do contrato viram `unexpectedResponse`; a distinção entre
  /// recusas do servidor vem do código público, não só do status HTTP.
  Future<T> _request<T>(Future<T> Function() call) async {
    try {
      return await call();
    } on ProgramConfigurationFailure {
      rethrow;
    } on DioException catch (error) {
      if (error.error is FormatException) {
        throw const ProgramConfigurationFailure(
          ProgramConfigurationFailureReason.unexpectedResponse,
        );
      }
      throw _classify(error);
    } on FormatException {
      throw const ProgramConfigurationFailure(
        ProgramConfigurationFailureReason.unexpectedResponse,
      );
    } on CheckedFromJsonException {
      throw const ProgramConfigurationFailure(
        ProgramConfigurationFailureReason.unexpectedResponse,
      );
    }
  }

  ProgramConfigurationFailure _classify(DioException error) {
    final status = error.response?.statusCode;
    final body = error.response?.data;
    final (code, details) = switch (body) {
      {
        'error': {'code': final String code, 'details': final Object? details},
      } =>
        (code, details),
      {'error': {'code': final String code}} => (code, null),
      _ => (null, null),
    };

    switch (code) {
      case 'invalid_program_configuration':
      case 'payload_too_large':
      case 'unsupported_media_type':
        return const ProgramConfigurationFailure(
          ProgramConfigurationFailureReason.invalidConfiguration,
        );
      case 'mentorship_forbidden':
        return const ProgramConfigurationFailure(
          ProgramConfigurationFailureReason.forbidden,
        );
      case 'mentorship_not_found':
        return const ProgramConfigurationFailure(
          ProgramConfigurationFailureReason.notFound,
        );
      case 'invalid_program_state':
        return const ProgramConfigurationFailure(
          ProgramConfigurationFailureReason.invalidState,
        );
      case 'matching_strategy_unavailable':
        final strategy = switch (details) {
          {'strategy': final String name} => MatchingStrategy.fromWireName(
            name,
          ),
          _ => null,
        };
        return ProgramConfigurationFailure(
          ProgramConfigurationFailureReason.strategyUnavailable,
          strategy: strategy,
        );
    }

    return ProgramConfigurationFailure(switch (status) {
      401 => ProgramConfigurationFailureReason.unauthorized,
      null ||
      408 ||
      429 ||
      >= 500 => ProgramConfigurationFailureReason.unavailable,
      _ => ProgramConfigurationFailureReason.unexpectedResponse,
    });
  }

  ProgramConfigurationRequest _toRequest(ProgramConfiguration config) =>
      ProgramConfigurationRequest(
        name: config.name.trim(),
        matchingStrategy: config.matchingStrategy.wireName,
        mentorsPerMentee: config.mentorsPerMentee,
        allowOtherCourses: config.allowOtherCourses,
        startsAt: config.startsAt.toUtc(),
        endsAt: config.endsAt?.toUtc(),
      );

  /// Rótulo desconhecido de estratégia ou estado atual é resposta fora do contrato.
  MentorshipProgram _toProgram(ProgramResponse response) {
    final strategy = MatchingStrategy.fromWireName(response.matchingStrategy);
    final status = ProgramStatus.fromWireName(response.status);
    if (strategy == null || status == null) {
      throw const FormatException('Estratégia ou estado desconhecido');
    }
    return MentorshipProgram(
      id: response.id.uuid,
      caId: response.caId.uuid,
      createdById: response.createdById.uuid,
      status: status,
      configuration: ProgramConfiguration(
        name: response.name,
        matchingStrategy: strategy,
        mentorsPerMentee: response.mentorsPerMentee,
        allowOtherCourses: response.allowOtherCourses,
        startsAt: response.startsAt,
        endsAt: response.endsAt,
      ),
      // Rótulos que este cliente não conhece ficam de fora: não dá para exibi-los.
      enabledStrategies: {
        for (final name in response.enabledStrategies)
          ?MatchingStrategy.fromWireName(name),
      },
    );
  }

  ReconfigurationEffect _toEffect(ReconfigurationEffectResponse response) {
    final previous = MatchingStrategy.fromWireName(response.previousStrategy);
    if (previous == null) {
      throw const FormatException('Estratégia anterior desconhecida');
    }
    return ReconfigurationEffect(
      previousStrategy: previous,
      strategyChanged: response.strategyChanged,
      previousMentorsPerMentee: response.previousMentorsPerMentee,
      mentorsPerMenteeReduced: response.mentorsPerMenteeReduced,
      otherCoursesDisabled: response.otherCoursesDisabled,
      requiresExistingReview: response.requiresExistingReview,
    );
  }
}
