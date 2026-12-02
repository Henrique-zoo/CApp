/// Programa aberto à inscrição como retornado pelo backend.
///
/// Corresponde a `OpenProgramResponse`: só o que o estudante precisa para
/// escolher o papel, sem dados de gestão.
library;

// ignore_for_file: unused_element
import 'package:capp/src/infrastructure/backend/converters/uuid_value_converter.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';
import 'package:uuid/uuid.dart';

part 'open_program_response.g.dart';

/// Programa aberto com nome, limite de padrinhos, alcance e vigência.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class OpenProgramResponse {
  /// Recebe os dados já interpretados, sem revalidar valores.
  OpenProgramResponse({
    required this.id,
    required this.caId,
    required this.name,
    required this.mentorsPerMentee,
    required this.allowOtherCourses,
    required this.startsAt,
    required this.endsAt,
  });

  /// Identificador do programa.
  @UuidValueConverter()
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final UuidValue id;

  /// Centro acadêmico dono do programa.
  @UuidValueConverter()
  @JsonKey(name: r'caId', required: true, includeIfNull: false)
  final UuidValue caId;

  /// Nome apresentado do programa.
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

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

  /// Compara todos os campos por valor.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is OpenProgramResponse &&
          other.id == id &&
          other.caId == caId &&
          other.name == name &&
          other.mentorsPerMentee == mentorsPerMentee &&
          other.allowOtherCourses == allowOtherCourses &&
          other.startsAt == startsAt &&
          other.endsAt == endsAt;

  /// Hash dos mesmos campos usados pela igualdade.
  @override
  int get hashCode => Object.hash(
    id,
    caId,
    name,
    mentorsPerMentee,
    allowOtherCourses,
    startsAt,
    endsAt,
  );

  /// Lê o objeto; propriedade ausente, UUID malformado ou tipo errado falham.
  factory OpenProgramResponse.fromJson(Map<String, dynamic> json) =>
      _$OpenProgramResponseFromJson(json);

  /// Serializa para o formato do contrato.
  Map<String, dynamic> toJson() => _$OpenProgramResponseToJson(this);

  @override
  String toString() => toJson().toString();
}
