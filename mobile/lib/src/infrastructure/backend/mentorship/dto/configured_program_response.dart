/// Resposta do `PUT` de configuração: programa gravado e efeito da mudança.
library;

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

import 'program_response.dart';
import 'reconfiguration_effect_response.dart';

part 'configured_program_response.g.dart';

/// Programa depois da reconfiguração e o que a mudança alterou.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ConfiguredProgramResponse {
  /// Recebe os dois objetos já interpretados.
  ConfiguredProgramResponse({required this.program, required this.effect});

  /// Programa com a configuração gravada.
  @JsonKey(name: r'program', required: true, includeIfNull: false)
  final ProgramResponse program;

  /// Efeito da mudança sobre participantes e vínculos existentes.
  @JsonKey(name: r'effect', required: true, includeIfNull: false)
  final ReconfigurationEffectResponse effect;

  /// Compara programa e efeito por valor.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ConfiguredProgramResponse &&
          other.program == program &&
          other.effect == effect;

  /// Hash dos mesmos campos usados pela igualdade.
  @override
  int get hashCode => Object.hash(program, effect);

  /// Lê o objeto; propriedade ausente ou aninhado inválido falham na leitura.
  factory ConfiguredProgramResponse.fromJson(Map<String, dynamic> json) =>
      _$ConfiguredProgramResponseFromJson(json);

  /// Serializa para o formato do contrato.
  Map<String, dynamic> toJson() => _$ConfiguredProgramResponseToJson(this);

  @override
  String toString() => toJson().toString();
}
