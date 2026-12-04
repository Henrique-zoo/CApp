// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'open_program_list_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$OpenProgramListResponseCWProxy {
  OpenProgramListResponse programs(List<OpenProgramResponse> programs);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `OpenProgramListResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// OpenProgramListResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  OpenProgramListResponse call({List<OpenProgramResponse> programs});
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfOpenProgramListResponse.copyWith(...)` or call `instanceOfOpenProgramListResponse.copyWith.fieldName(value)` for a single field.
class _$OpenProgramListResponseCWProxyImpl
    implements _$OpenProgramListResponseCWProxy {
  const _$OpenProgramListResponseCWProxyImpl(this._value);

  final OpenProgramListResponse _value;

  @override
  OpenProgramListResponse programs(List<OpenProgramResponse> programs) =>
      call(programs: programs);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `OpenProgramListResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// OpenProgramListResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  OpenProgramListResponse call({
    Object? programs = const $CopyWithPlaceholder(),
  }) {
    return OpenProgramListResponse(
      programs: programs == const $CopyWithPlaceholder() || programs == null
          ? _value.programs
          // ignore: cast_nullable_to_non_nullable
          : programs as List<OpenProgramResponse>,
    );
  }
}

extension $OpenProgramListResponseCopyWith on OpenProgramListResponse {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfOpenProgramListResponse.copyWith(...)` or `instanceOfOpenProgramListResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$OpenProgramListResponseCWProxy get copyWith =>
      _$OpenProgramListResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

OpenProgramListResponse _$OpenProgramListResponseFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('OpenProgramListResponse', json, ($checkedConvert) {
  $checkKeys(json, requiredKeys: const ['programs']);
  final val = OpenProgramListResponse(
    programs: $checkedConvert(
      'programs',
      (v) => (v as List<dynamic>)
          .map((e) => OpenProgramResponse.fromJson(e as Map<String, dynamic>))
          .toList(),
    ),
  );
  return val;
});

Map<String, dynamic> _$OpenProgramListResponseToJson(
  OpenProgramListResponse instance,
) => <String, dynamic>{
  'programs': instance.programs.map((e) => e.toJson()).toList(),
};
