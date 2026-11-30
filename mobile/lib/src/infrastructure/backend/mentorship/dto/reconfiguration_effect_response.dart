/// Efeito de uma reconfiguração sobre o que já existe no programa.
///
/// Corresponde a `ReconfigurationEffectResponse`. Nada disso retroage no
/// servidor: participantes e vínculos vigentes não são alterados; os indicadores
/// só informam ao gestor o que merece revisão.
library;

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'reconfiguration_effect_response.g.dart';

/// Diferença entre a configuração anterior e a gravada.
@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ReconfigurationEffectResponse {
  /// Recebe os dados já interpretados, sem revalidar valores.
  ReconfigurationEffectResponse({
    required this.previousStrategy,
    required this.strategyChanged,
    required this.previousMentorsPerMentee,
    required this.mentorsPerMenteeReduced,
    required this.otherCoursesDisabled,
    required this.requiresExistingReview,
  });

  /// Estratégia anterior, no rótulo do contrato.
  @JsonKey(name: r'previousStrategy', required: true, includeIfNull: false)
  final String previousStrategy;

  /// Se a estratégia mudou.
  @JsonKey(name: r'strategyChanged', required: true, includeIfNull: false)
  final bool strategyChanged;

  /// Limite de padrinhos por calouro antes da mudança.
  @JsonKey(
    name: r'previousMentorsPerMentee',
    required: true,
    includeIfNull: false,
  )
  final int previousMentorsPerMentee;

  /// Se o limite de padrinhos foi reduzido.
  @JsonKey(
    name: r'mentorsPerMenteeReduced',
    required: true,
    includeIfNull: false,
  )
  final bool mentorsPerMenteeReduced;

  /// Se o alcance multicurso foi desligado.
  @JsonKey(name: r'otherCoursesDisabled', required: true, includeIfNull: false)
  final bool otherCoursesDisabled;

  /// Se há participantes ou vínculos existentes que o gestor deve revisar.
  @JsonKey(
    name: r'requiresExistingReview',
    required: true,
    includeIfNull: false,
  )
  final bool requiresExistingReview;

  /// Compara todos os campos por valor.
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ReconfigurationEffectResponse &&
          other.previousStrategy == previousStrategy &&
          other.strategyChanged == strategyChanged &&
          other.previousMentorsPerMentee == previousMentorsPerMentee &&
          other.mentorsPerMenteeReduced == mentorsPerMenteeReduced &&
          other.otherCoursesDisabled == otherCoursesDisabled &&
          other.requiresExistingReview == requiresExistingReview;

  /// Hash dos mesmos campos usados pela igualdade.
  @override
  int get hashCode => Object.hash(
    previousStrategy,
    strategyChanged,
    previousMentorsPerMentee,
    mentorsPerMenteeReduced,
    otherCoursesDisabled,
    requiresExistingReview,
  );

  /// Lê o objeto; propriedade ausente ou de tipo errado falha na leitura.
  factory ReconfigurationEffectResponse.fromJson(Map<String, dynamic> json) =>
      _$ReconfigurationEffectResponseFromJson(json);

  /// Serializa para o formato do contrato.
  Map<String, dynamic> toJson() => _$ReconfigurationEffectResponseToJson(this);

  @override
  String toString() => toJson().toString();
}
