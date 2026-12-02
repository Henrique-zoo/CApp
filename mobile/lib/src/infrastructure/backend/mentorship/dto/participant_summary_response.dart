/// Linha da listagem de participantes do gestor.
///
/// Corresponde a `ParticipantSummaryResponse`: os campos da inscrição vêm no
/// mesmo nível do nome de exibição e do curso, sem objeto aninhado.
library;

// ignore_for_file: unused_element
import 'package:capp/src/infrastructure/backend/converters/uuid_value_converter.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';
import 'package:uuid/uuid.dart';

part 'participant_summary_response.g.dart';

/// Inscrição com nome de exibição e curso do participante.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ParticipantSummaryResponse {
  /// Recebe os dados já interpretados, sem revalidar valores.
  ParticipantSummaryResponse({
    required this.id,
    required this.programId,
    required this.userId,
    required this.role,
    required this.status,
    required this.includeOtherCoursesInQuiz,
    required this.joinedAt,
    required this.leftAt,
    required this.displayName,
    required this.courseName,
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

  /// Apelido ou nome do participante.
  @JsonKey(name: r'displayName', required: true, includeIfNull: false)
  final String displayName;

  /// Curso verificado do participante.
  @JsonKey(name: r'courseName', required: true, includeIfNull: false)
  final String courseName;

  /// Compara todos os campos por valor.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ParticipantSummaryResponse &&
          other.id == id &&
          other.programId == programId &&
          other.userId == userId &&
          other.role == role &&
          other.status == status &&
          other.includeOtherCoursesInQuiz == includeOtherCoursesInQuiz &&
          other.joinedAt == joinedAt &&
          other.leftAt == leftAt &&
          other.displayName == displayName &&
          other.courseName == courseName;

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
    displayName,
    courseName,
  );

  /// Lê o objeto; propriedade ausente, UUID malformado ou tipo errado falham.
  factory ParticipantSummaryResponse.fromJson(Map<String, dynamic> json) =>
      _$ParticipantSummaryResponseFromJson(json);

  /// Serializa para o formato do contrato.
  Map<String, dynamic> toJson() => _$ParticipantSummaryResponseToJson(this);

  @override
  String toString() => toJson().toString();
}
