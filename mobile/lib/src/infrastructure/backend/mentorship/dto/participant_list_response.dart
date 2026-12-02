/// Resposta da listagem de participantes do gestor.
library;

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

import 'participant_summary_response.dart';

part 'participant_list_response.g.dart';

/// Envelope `{ "participants": [...] }` da listagem.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ParticipantListResponse {
  /// Recebe a lista já interpretada.
  ParticipantListResponse({required this.participants});

  /// Participantes que atendem aos filtros, na ordem do servidor.
  @JsonKey(name: r'participants', required: true, includeIfNull: false)
  final List<ParticipantSummaryResponse> participants;

  /// Compara as listas elemento a elemento.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ParticipantListResponse && _same(other.participants);

  bool _same(List<ParticipantSummaryResponse> other) {
    if (other.length != participants.length) return false;
    for (var i = 0; i < other.length; i++) {
      if (other[i] != participants[i]) return false;
    }
    return true;
  }

  /// Hash dos mesmos elementos usados pela igualdade.
  @override
  int get hashCode => Object.hashAll(participants);

  /// Lê o objeto; propriedade ausente ou elemento inválido falham na leitura.
  factory ParticipantListResponse.fromJson(Map<String, dynamic> json) =>
      _$ParticipantListResponseFromJson(json);

  /// Serializa para o formato do contrato.
  Map<String, dynamic> toJson() => _$ParticipantListResponseToJson(this);

  @override
  String toString() => toJson().toString();
}
