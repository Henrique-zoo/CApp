/// Corpo JSON de criação e de reconfiguração do programa de apadrinhamento.
///
/// O backend usa o mesmo contrato para `POST /ca/{caId}/mentorship/programs` e
/// `PUT /mentorship/programs/{id}/configuration`. O PUT substitui a configuração
/// inteira: `endsAt` nulo remove o término, por isso a propriedade é sempre
/// enviada. O servidor recusa chaves desconhecidas, então este DTO não carrega
/// nenhum campo além dos do contrato.
///
/// A estratégia trafega como texto estável (`manual`, `criteria`, `secrets` ou
/// `neural`); o adaptador do módulo converte para o modelo de aplicação. As
/// regras de negócio (nome, limite positivo, janela de datas, estratégia
/// habilitada) pertencem ao servidor e à aplicação, não a este tipo.
library;

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'program_configuration_request.g.dart';

/// Configuração completa enviada ao servidor.
///
/// As datas devem chegar em UTC: a serialização usa ISO 8601 e só o instante
/// UTC carrega o sufixo `Z` aceito como RFC 3339 pelo servidor.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ProgramConfigurationRequest {
  /// Monta o corpo sem validar valores nem converter fusos horários.
  ProgramConfigurationRequest({
    required this.name,
    required this.matchingStrategy,
    required this.mentorsPerMentee,
    required this.allowOtherCourses,
    required this.startsAt,
    required this.endsAt,
  });

  /// Nome apresentado do programa.
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

  /// Estratégia ativa, no rótulo estável do contrato.
  @JsonKey(name: r'matchingStrategy', required: true, includeIfNull: false)
  final String matchingStrategy;

  /// Máximo de padrinhos vigentes por calouro.
  @JsonKey(name: r'mentorsPerMentee', required: true, includeIfNull: false)
  final int mentorsPerMentee;

  /// Se o programa aceita veteranos de outros cursos (§ 9.6).
  @JsonKey(name: r'allowOtherCourses', required: true, includeIfNull: false)
  final bool allowOtherCourses;

  /// Início da vigência.
  @JsonKey(name: r'startsAt', required: true, includeIfNull: false)
  final DateTime startsAt;

  /// Término da vigência; `null` significa sem término e é enviado como tal.
  @JsonKey(name: r'endsAt', required: true, includeIfNull: true)
  final DateTime? endsAt;

  /// Compara todos os campos por valor.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ProgramConfigurationRequest &&
          other.name == name &&
          other.matchingStrategy == matchingStrategy &&
          other.mentorsPerMentee == mentorsPerMentee &&
          other.allowOtherCourses == allowOtherCourses &&
          other.startsAt == startsAt &&
          other.endsAt == endsAt;

  /// Hash dos mesmos campos usados pela igualdade.
  @override
  int get hashCode => Object.hash(
    name,
    matchingStrategy,
    mentorsPerMentee,
    allowOtherCourses,
    startsAt,
    endsAt,
  );

  /// Lê o corpo; campo obrigatório ausente ou de tipo errado falha na leitura.
  factory ProgramConfigurationRequest.fromJson(Map<String, dynamic> json) =>
      _$ProgramConfigurationRequestFromJson(json);

  /// Serializa o corpo HTTP, incluindo `endsAt` mesmo quando nulo.
  Map<String, dynamic> toJson() => _$ProgramConfigurationRequestToJson(this);

  @override
  String toString() => toJson().toString();
}
