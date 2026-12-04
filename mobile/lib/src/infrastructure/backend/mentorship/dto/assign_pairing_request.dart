/// Corpo JSON do pareamento manual de padrinho e afilhado.
///
/// Corresponde a `POST /mentorship/programs/{id}/pairings`. Os identificadores
/// são das inscrições (participantes) no programa, não das contas. O servidor
/// recusa chaves desconhecidas, então este DTO não carrega nada além do
/// contrato.
library;

// ignore_for_file: unused_element
import 'package:capp/src/infrastructure/backend/converters/uuid_value_converter.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';
import 'package:uuid/uuid.dart';

part 'assign_pairing_request.g.dart';

/// Inscrições do padrinho e do afilhado que formam o par.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class AssignPairingRequest {
  /// Monta o corpo sem validar papéis nem situação dos participantes.
  AssignPairingRequest({required this.mentorId, required this.menteeId});

  /// Inscrição do padrinho (veterano).
  @UuidValueConverter()
  @JsonKey(name: r'mentorId', required: true, includeIfNull: false)
  final UuidValue mentorId;

  /// Inscrição do afilhado (calouro).
  @UuidValueConverter()
  @JsonKey(name: r'menteeId', required: true, includeIfNull: false)
  final UuidValue menteeId;

  /// Compara os dois identificadores por valor.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is AssignPairingRequest &&
          other.mentorId == mentorId &&
          other.menteeId == menteeId;

  /// Hash dos mesmos campos usados pela igualdade.
  @override
  int get hashCode => Object.hash(mentorId, menteeId);

  /// Lê o corpo; campo ausente ou UUID malformado falha na leitura.
  factory AssignPairingRequest.fromJson(Map<String, dynamic> json) =>
      _$AssignPairingRequestFromJson(json);

  /// Serializa o corpo HTTP.
  Map<String, dynamic> toJson() => _$AssignPairingRequestToJson(this);

  @override
  String toString() => toJson().toString();
}
