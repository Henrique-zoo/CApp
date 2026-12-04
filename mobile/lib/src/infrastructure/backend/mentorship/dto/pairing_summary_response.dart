/// Linha da listagem de pareamentos do gestor.
///
/// Corresponde a `PairingSummaryResponse`: os campos do vínculo vêm no mesmo
/// nível dos nomes e cursos de cada lado, sem objeto aninhado.
library;

// ignore_for_file: unused_element
import 'package:capp/src/infrastructure/backend/converters/uuid_value_converter.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';
import 'package:uuid/uuid.dart';

part 'pairing_summary_response.g.dart';

/// Vínculo com nome de exibição e curso do padrinho e do afilhado.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class PairingSummaryResponse {
  /// Recebe os dados já interpretados, sem revalidar valores.
  PairingSummaryResponse({
    required this.id,
    required this.programId,
    required this.mentorId,
    required this.menteeId,
    required this.suggestionId,
    required this.confirmedById,
    required this.status,
    required this.startsAt,
    required this.endsAt,
    required this.mentorDisplayName,
    required this.mentorCourseName,
    required this.menteeDisplayName,
    required this.menteeCourseName,
  });

  /// Identificador do vínculo.
  @UuidValueConverter()
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final UuidValue id;

  /// Programa do vínculo.
  @UuidValueConverter()
  @JsonKey(name: r'programId', required: true, includeIfNull: false)
  final UuidValue programId;

  /// Inscrição do padrinho.
  @UuidValueConverter()
  @JsonKey(name: r'mentorId', required: true, includeIfNull: false)
  final UuidValue mentorId;

  /// Inscrição do afilhado.
  @UuidValueConverter()
  @JsonKey(name: r'menteeId', required: true, includeIfNull: false)
  final UuidValue menteeId;

  /// Sugestão que originou o vínculo; `null` no pareamento manual.
  @JsonKey(name: r'suggestionId', required: true, includeIfNull: true)
  final String? suggestionId;

  /// Conta que confirmou o vínculo.
  @UuidValueConverter()
  @JsonKey(name: r'confirmedById', required: true, includeIfNull: false)
  final UuidValue confirmedById;

  /// Situação: `active` ou `ended`.
  @JsonKey(name: r'status', required: true, includeIfNull: false)
  final String status;

  /// Início do vínculo, em UTC.
  @JsonKey(name: r'startsAt', required: true, includeIfNull: false)
  final DateTime startsAt;

  /// Encerramento, ou `null` enquanto o vínculo está vigente.
  @JsonKey(name: r'endsAt', required: true, includeIfNull: true)
  final DateTime? endsAt;

  /// Apelido ou nome do padrinho.
  @JsonKey(name: r'mentorDisplayName', required: true, includeIfNull: false)
  final String mentorDisplayName;

  /// Curso verificado do padrinho.
  @JsonKey(name: r'mentorCourseName', required: true, includeIfNull: false)
  final String mentorCourseName;

  /// Apelido ou nome do afilhado.
  @JsonKey(name: r'menteeDisplayName', required: true, includeIfNull: false)
  final String menteeDisplayName;

  /// Curso verificado do afilhado.
  @JsonKey(name: r'menteeCourseName', required: true, includeIfNull: false)
  final String menteeCourseName;

  /// Compara todos os campos por valor.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PairingSummaryResponse &&
          other.id == id &&
          other.programId == programId &&
          other.mentorId == mentorId &&
          other.menteeId == menteeId &&
          other.suggestionId == suggestionId &&
          other.confirmedById == confirmedById &&
          other.status == status &&
          other.startsAt == startsAt &&
          other.endsAt == endsAt &&
          other.mentorDisplayName == mentorDisplayName &&
          other.mentorCourseName == mentorCourseName &&
          other.menteeDisplayName == menteeDisplayName &&
          other.menteeCourseName == menteeCourseName;

  /// Hash dos mesmos campos usados pela igualdade.
  @override
  int get hashCode => Object.hash(
    id,
    programId,
    mentorId,
    menteeId,
    suggestionId,
    confirmedById,
    status,
    startsAt,
    endsAt,
    mentorDisplayName,
    mentorCourseName,
    menteeDisplayName,
    menteeCourseName,
  );

  /// Lê o objeto; propriedade ausente, UUID malformado ou tipo errado falham.
  factory PairingSummaryResponse.fromJson(Map<String, dynamic> json) =>
      _$PairingSummaryResponseFromJson(json);

  /// Serializa para o formato do contrato.
  Map<String, dynamic> toJson() => _$PairingSummaryResponseToJson(this);

  @override
  String toString() => toJson().toString();
}
