/// Vínculo entre padrinho e afilhado como retornado pelo backend.
///
/// Corresponde a `PairingResponse`. `mentorId` e `menteeId` são as inscrições
/// no programa, não as contas.
library;

// ignore_for_file: unused_element
import 'package:capp/src/infrastructure/backend/converters/uuid_value_converter.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';
import 'package:uuid/uuid.dart';

part 'pairing_response.g.dart';

/// Par confirmado, com situação e vigência.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class PairingResponse {
  /// Recebe os dados já interpretados, sem revalidar valores.
  PairingResponse({
    required this.id,
    required this.programId,
    required this.mentorId,
    required this.menteeId,
    required this.suggestionId,
    required this.confirmedById,
    required this.status,
    required this.startsAt,
    required this.endsAt,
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

  /// Compara todos os campos por valor.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PairingResponse &&
          other.id == id &&
          other.programId == programId &&
          other.mentorId == mentorId &&
          other.menteeId == menteeId &&
          other.suggestionId == suggestionId &&
          other.confirmedById == confirmedById &&
          other.status == status &&
          other.startsAt == startsAt &&
          other.endsAt == endsAt;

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
  );

  /// Lê o objeto; propriedade ausente, UUID malformado ou tipo errado falham.
  factory PairingResponse.fromJson(Map<String, dynamic> json) =>
      _$PairingResponseFromJson(json);

  /// Serializa para o formato do contrato.
  Map<String, dynamic> toJson() => _$PairingResponseToJson(this);

  @override
  String toString() => toJson().toString();
}
