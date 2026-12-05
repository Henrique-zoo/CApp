/// Integra o cadastro do CA ao catálogo e à transação HTTP de criação.
///
/// Traduz os dados do formulário para o contrato da API. A camada de
/// apresentação recebe opções tipadas e mensagens públicas da operação.
library;

import 'package:dio/dio.dart';
import 'package:uuid/uuid.dart';

import '../../../infrastructure/backend/ca/academic_center_creation_api.dart';
import '../../../infrastructure/backend/error/api_error.dart';
import '../application/academic_center_creation.dart';

/// Adaptador para consultar opções e salvar o CA com a gestão inicial.
final class BackendAcademicCenterCreation
    implements AcademicCenterCreationGateway {
  const BackendAcademicCenterCreation(this._api);

  final AcademicCenterCreationApi _api;

  @override
  Future<AcademicCenterCreationOptions> options() async {
    final response = await _request(_api.options);
    final data = response.data!;

    return (
      courses: [
        for (final item
            in (data['courses'] as List).cast<Map<String, dynamic>>())
          (id: _uuid(item), name: item['name'] as String),
      ],
      roleTemplates: [
        for (final item
            in (data['templates'] as List).cast<Map<String, dynamic>>())
          (
            id: _uuid(item),
            name: item['name'] as String,
            required: item['required'] as bool,
          ),
      ],
      permissions: [
        for (final item
            in (data['permissions'] as List).cast<Map<String, dynamic>>())
          (id: item['id'] as String, label: item['name'] as String),
      ],
    );
  }

  @override
  Future<List<InitialMember>> findMembers(String search) async {
    final response = await _request(() => _api.findMembers(search));

    return [
      for (final item in response.data!.cast<Map<String, dynamic>>())
        (id: _uuid(item), nickname: item['nickname'] as String),
    ];
  }

  @override
  Future<UuidValue> create(AcademicCenterDraft draft) async {
    final response = await _request(
      () => _api.create({
        'name': draft.name,
        if (draft.acronym != null) 'acronym': draft.acronym,
        'description': draft.description,
        'courseIds': [for (final id in draft.courseIds) id.uuid],
        'initialMandate': {
          'startDate': draft.mandateStartDate,
          'endDate': draft.mandateEndDate,
        },
        'initialManagement': {
          'name': ?draft.managementName,
          'roles': [
            for (final role in draft.initialManagement)
              {
                'definition': switch (role) {
                  TemplateRole(:final template) => {
                    'kind': 'template',
                    'templateId': template.id.uuid,
                  },
                  CustomRole(
                    :final name,
                    :final permissions,
                    :final maxMembers,
                  ) =>
                    {
                      'kind': 'custom',
                      'name': name,
                      'maxMembers': maxMembers,
                      'permissions': [
                        for (final permission in permissions) permission.id,
                      ],
                    },
                },
                'userIds': [for (final member in role.members) member.id.uuid],
              },
          ],
        },
      }),
    );
    return _uuid(response.data!);
  }

  static UuidValue _uuid(Map<String, dynamic> item) =>
      UuidValue.withFormatValidation(item['id'] as String);

  static Future<T> _request<T>(Future<T> Function() send) async {
    try {
      return await send();
    } on DioException catch (failure) {
      final response = failure.response;
      final data = response?.data;
      if ((response?.statusCode ?? 500) < 500 && data is Map<String, dynamic>) {
        String? message;

        try {
          message = ApiError.fromJson(data).error.message;
        } on Exception {
          // Respostas com outro formato recebem a mensagem genérica.
        }

        if (message != null) throw AcademicCenterCreationFailure(message);
      }
      throw const AcademicCenterCreationFailure(
        'Não foi possível concluir a operação. Tente novamente.',
      );
    }
  }
}
