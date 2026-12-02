/// Corpo JSON da inscrição em um programa de apadrinhamento.
///
/// Corresponde a `POST /mentorship/programs/{id}/participants`. O próprio
/// usuário declara o papel (`calouro` ou `veterano`); o servidor só valida a
/// elegibilidade e recusa chaves desconhecidas, então este DTO não carrega
/// nenhum campo além do contrato.
library;

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'enrollment_request.g.dart';

/// Papel declarado na inscrição, no rótulo estável do contrato.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class EnrollmentRequest {
  /// Monta o corpo sem validar o rótulo.
  EnrollmentRequest({required this.role});

  /// Papel declarado: `calouro` ou `veterano`.
  @JsonKey(name: r'role', required: true, includeIfNull: false)
  final String role;

  /// Compara o papel por valor.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is EnrollmentRequest && other.role == role;

  /// Hash do mesmo campo usado pela igualdade.
  @override
  int get hashCode => role.hashCode;

  /// Lê o corpo; campo obrigatório ausente ou de tipo errado falha na leitura.
  factory EnrollmentRequest.fromJson(Map<String, dynamic> json) =>
      _$EnrollmentRequestFromJson(json);

  /// Serializa o corpo HTTP.
  Map<String, dynamic> toJson() => _$EnrollmentRequestToJson(this);

  @override
  String toString() => toJson().toString();
}
