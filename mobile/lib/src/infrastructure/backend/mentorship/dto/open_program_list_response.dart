/// Resposta da listagem de programas abertos do CA.
library;

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

import 'open_program_response.dart';

part 'open_program_list_response.g.dart';

/// Envelope `{ "programs": [...] }` da listagem.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class OpenProgramListResponse {
  /// Recebe a lista já interpretada.
  OpenProgramListResponse({required this.programs});

  /// Programas que aceitam inscrição agora.
  @JsonKey(name: r'programs', required: true, includeIfNull: false)
  final List<OpenProgramResponse> programs;

  /// Compara as listas elemento a elemento.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is OpenProgramListResponse && _same(other.programs);

  bool _same(List<OpenProgramResponse> other) {
    if (other.length != programs.length) return false;
    for (var i = 0; i < other.length; i++) {
      if (other[i] != programs[i]) return false;
    }
    return true;
  }

  /// Hash dos mesmos elementos usados pela igualdade.
  @override
  int get hashCode => Object.hashAll(programs);

  /// Lê o objeto; propriedade ausente ou elemento inválido falham na leitura.
  factory OpenProgramListResponse.fromJson(Map<String, dynamic> json) =>
      _$OpenProgramListResponseFromJson(json);

  /// Serializa para o formato do contrato.
  Map<String, dynamic> toJson() => _$OpenProgramListResponseToJson(this);

  @override
  String toString() => toJson().toString();
}
