/// Inscrição de um usuário no programa como retornada pelo backend.
///
/// Corresponde a `ParticipantResponse` do contrato. Papel e situação chegam
/// como texto; o adaptador do módulo os converte e decide o que fazer com
/// rótulos desconhecidos. `leftAt` só vem preenchido depois da saída.
library;

// ignore_for_file: unused_element
import 'package:capp/src/infrastructure/backend/converters/uuid_value_converter.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';
import 'package:uuid/uuid.dart';

part 'participant_response.g.dart';

/// Inscrição com papel, situação e datas.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ParticipantResponse {
  /// Recebe os dados já interpretados, sem revalidar valores.
  ParticipantResponse({
    required this.id,
    required this.programId,
    required this.userId,
    required this.role,
    required this.status,
    required this.includeOtherCoursesInQuiz,
    required this.joinedAt,
    required this.leftAt,
  });

  /// Identificador da inscrição.
  @UuidValueConverter()
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final UuidValue id;

  /// Programa da inscrição.
  @UuidValueConverter()
  @JsonKey(name: r'programId', required: true, includeIfNull: false)
  final UuidValue programId;

  /// Conta inscrita.
  @UuidValueConverter()
  @JsonKey(name: r'userId', required: true, includeIfNull: false)
  final UuidValue userId;

  /// Papel: `calouro` ou `veterano`.
  @JsonKey(name: r'role', required: true, includeIfNull: false)
  final String role;

  /// Situação: `active` ou `inactive`.
  @JsonKey(name: r'status', required: true, includeIfNull: false)
  final String status;

  /// Preferência do quiz (pós-MVP).
  @JsonKey(
    name: r'includeOtherCoursesInQuiz',
    required: true,
    includeIfNull: false,
  )
  final bool includeOtherCoursesInQuiz;

  /// Instante da inscrição, em UTC.
  @JsonKey(name: r'joinedAt', required: true, includeIfNull: false)
  final DateTime joinedAt;

  /// Instante da saída, ou `null` enquanto a inscrição está ativa.
  @JsonKey(name: r'leftAt', required: true, includeIfNull: true)
  final DateTime? leftAt;

  /// Compara todos os campos por valor.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ParticipantResponse &&
          other.id == id &&
          other.programId == programId &&
          other.userId == userId &&
          other.role == role &&
          other.status == status &&
          other.includeOtherCoursesInQuiz == includeOtherCoursesInQuiz &&
          other.joinedAt == joinedAt &&
          other.leftAt == leftAt;

  /// Hash dos mesmos campos usados pela igualdade.
  @override
  int get hashCode => Object.hash(
    id,
    programId,
    userId,
    role,
    status,
    includeOtherCoursesInQuiz,
    joinedAt,
    leftAt,
  );

  /// Lê o objeto; propriedade ausente, UUID malformado ou tipo errado falham.
  factory ParticipantResponse.fromJson(Map<String, dynamic> json) =>
      _$ParticipantResponseFromJson(json);

  /// Serializa para o formato do contrato.
  Map<String, dynamic> toJson() => _$ParticipantResponseToJson(this);

  @override
  String toString() => toJson().toString();
}
