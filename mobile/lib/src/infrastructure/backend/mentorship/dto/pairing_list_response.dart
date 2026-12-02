/// Resposta da listagem de pareamentos do gestor.
library;

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

import 'pairing_summary_response.dart';

part 'pairing_list_response.g.dart';

/// Envelope `{ "pairings": [...] }` da listagem.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class PairingListResponse {
  /// Recebe a lista já interpretada.
  PairingListResponse({required this.pairings});

  /// Vínculos que atendem ao filtro, na ordem do servidor.
  @JsonKey(name: r'pairings', required: true, includeIfNull: false)
  final List<PairingSummaryResponse> pairings;

  /// Compara as listas elemento a elemento.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PairingListResponse && _same(other.pairings);

  bool _same(List<PairingSummaryResponse> other) {
    if (other.length != pairings.length) return false;
    for (var i = 0; i < other.length; i++) {
      if (other[i] != pairings[i]) return false;
    }
    return true;
  }

  /// Hash dos mesmos elementos usados pela igualdade.
  @override
  int get hashCode => Object.hashAll(pairings);

  /// Lê o objeto; propriedade ausente ou elemento inválido falham na leitura.
  factory PairingListResponse.fromJson(Map<String, dynamic> json) =>
      _$PairingListResponseFromJson(json);

  /// Serializa para o formato do contrato.
  Map<String, dynamic> toJson() => _$PairingListResponseToJson(this);

  @override
  String toString() => toJson().toString();
}
