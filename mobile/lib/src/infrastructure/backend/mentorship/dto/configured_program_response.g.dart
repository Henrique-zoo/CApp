// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'configured_program_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ConfiguredProgramResponseCWProxy {
  ConfiguredProgramResponse program(ProgramResponse program);

  ConfiguredProgramResponse effect(ReconfigurationEffectResponse effect);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ConfiguredProgramResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ConfiguredProgramResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  ConfiguredProgramResponse call({
    ProgramResponse program,
    ReconfigurationEffectResponse effect,
  });
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfConfiguredProgramResponse.copyWith(...)` or call `instanceOfConfiguredProgramResponse.copyWith.fieldName(value)` for a single field.
class _$ConfiguredProgramResponseCWProxyImpl
    implements _$ConfiguredProgramResponseCWProxy {
  const _$ConfiguredProgramResponseCWProxyImpl(this._value);

  final ConfiguredProgramResponse _value;

  @override
  ConfiguredProgramResponse program(ProgramResponse program) =>
      call(program: program);

  @override
  ConfiguredProgramResponse effect(ReconfigurationEffectResponse effect) =>
      call(effect: effect);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ConfiguredProgramResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ConfiguredProgramResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  ConfiguredProgramResponse call({
    Object? program = const $CopyWithPlaceholder(),
    Object? effect = const $CopyWithPlaceholder(),
  }) {
    return ConfiguredProgramResponse(
      program: program == const $CopyWithPlaceholder() || program == null
          ? _value.program
          // ignore: cast_nullable_to_non_nullable
          : program as ProgramResponse,
      effect: effect == const $CopyWithPlaceholder() || effect == null
          ? _value.effect
          // ignore: cast_nullable_to_non_nullable
          : effect as ReconfigurationEffectResponse,
    );
  }
}

extension $ConfiguredProgramResponseCopyWith on ConfiguredProgramResponse {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfConfiguredProgramResponse.copyWith(...)` or `instanceOfConfiguredProgramResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ConfiguredProgramResponseCWProxy get copyWith =>
      _$ConfiguredProgramResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ConfiguredProgramResponse _$ConfiguredProgramResponseFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('ConfiguredProgramResponse', json, ($checkedConvert) {
  $checkKeys(json, requiredKeys: const ['program', 'effect']);
  final val = ConfiguredProgramResponse(
    program: $checkedConvert(
      'program',
      (v) => ProgramResponse.fromJson(v as Map<String, dynamic>),
    ),
    effect: $checkedConvert(
      'effect',
      (v) => ReconfigurationEffectResponse.fromJson(v as Map<String, dynamic>),
    ),
  );
  return val;
});

Map<String, dynamic> _$ConfiguredProgramResponseToJson(
  ConfiguredProgramResponse instance,
) => <String, dynamic>{
  'program': instance.program.toJson(),
  'effect': instance.effect.toJson(),
};
