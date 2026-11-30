/// Programa de apadrinhamento como retornado pelo backend.
///
/// Corresponde a `ProgramResponse` do contrato: identificadores, nome, estado,
/// configuração vigente e `enabledStrategies`, a lista de estratégias que o
/// servidor aceita hoje. Estratégia e estado chegam como texto; o adaptador do
/// módulo os converte e decide o que fazer com rótulos desconhecidos.
///
/// `enabledStrategies` é lida como lista de textos para que um rótulo novo
/// habilitado no servidor não impeça a leitura de uma resposta que o cliente,
/// ainda desatualizado, consegue usar.
library;

// ignore_for_file: unused_element
import 'package:capp/src/infrastructure/backend/converters/uuid_value_converter.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';
import 'package:uuid/uuid.dart';

part 'program_response.g.dart';

/// Programa com configuração, estado e estratégias habilitadas.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ProgramResponse {
  /// Recebe os dados já interpretados, sem revalidar valores.
  ProgramResponse({
    required this.id,
    required this.caId,
    required this.createdById,
    required this.name,
    required this.status,
    required this.matchingStrategy,
    required this.mentorsPerMentee,
    required this.allowOtherCourses,
    required this.startsAt,
    required this.endsAt,
    required this.enabledStrategies,
  });

  /// Identificador do programa.
  @UuidValueConverter()
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final UuidValue id;

  /// Centro acadêmico dono do programa.
  @UuidValueConverter()
  @JsonKey(name: r'caId', required: true, includeIfNull: false)
  final UuidValue caId;

  /// Conta que criou o programa.
  @UuidValueConverter()
  @JsonKey(name: r'createdById', required: true, includeIfNull: false)
  final UuidValue createdById;

  /// Nome apresentado do programa.
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

  /// Estado do ciclo de vida: `draft`, `open` ou `closed`.
  @JsonKey(name: r'status', required: true, includeIfNull: false)
  final String status;

  /// Estratégia ativa.
  @JsonKey(name: r'matchingStrategy', required: true, includeIfNull: false)
  final String matchingStrategy;

  /// Máximo de padrinhos vigentes por calouro.
  @JsonKey(name: r'mentorsPerMentee', required: true, includeIfNull: false)
  final int mentorsPerMentee;

  /// Se aceita veteranos de outros cursos (§ 9.6).
  @JsonKey(name: r'allowOtherCourses', required: true, includeIfNull: false)
  final bool allowOtherCourses;

  /// Início da vigência, em UTC.
  @JsonKey(name: r'startsAt', required: true, includeIfNull: false)
  final DateTime startsAt;

  /// Término da vigência, ou `null` quando não há.
  @JsonKey(name: r'endsAt', required: true, includeIfNull: true)
  final DateTime? endsAt;

  /// Estratégias que o servidor aceita ativar hoje.
  @JsonKey(name: r'enabledStrategies', required: true, includeIfNull: false)
  final List<String> enabledStrategies;

  /// Compara todos os campos por valor.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ProgramResponse &&
          other.id == id &&
          other.caId == caId &&
          other.createdById == createdById &&
          other.name == name &&
          other.status == status &&
          other.matchingStrategy == matchingStrategy &&
          other.mentorsPerMentee == mentorsPerMentee &&
          other.allowOtherCourses == allowOtherCourses &&
          other.startsAt == startsAt &&
          other.endsAt == endsAt &&
          _sameStrategies(other.enabledStrategies);

  bool _sameStrategies(List<String> other) {
    if (other.length != enabledStrategies.length) return false;
    for (var i = 0; i < other.length; i++) {
      if (other[i] != enabledStrategies[i]) return false;
    }
    return true;
  }

  /// Hash dos mesmos campos usados pela igualdade.
  @override
  int get hashCode => Object.hash(
    id,
    caId,
    createdById,
    name,
    status,
    matchingStrategy,
    mentorsPerMentee,
    allowOtherCourses,
    startsAt,
    endsAt,
    Object.hashAll(enabledStrategies),
  );

  /// Lê o objeto; propriedade ausente, UUID malformado ou tipo errado falham.
  factory ProgramResponse.fromJson(Map<String, dynamic> json) =>
      _$ProgramResponseFromJson(json);

  /// Serializa para o formato do contrato.
  Map<String, dynamic> toJson() => _$ProgramResponseToJson(this);

  @override
  String toString() => toJson().toString();
}
