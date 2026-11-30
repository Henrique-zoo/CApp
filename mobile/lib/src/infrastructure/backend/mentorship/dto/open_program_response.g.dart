// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'open_program_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$OpenProgramResponseCWProxy {
  OpenProgramResponse id(UuidValue id);

  OpenProgramResponse caId(UuidValue caId);

  OpenProgramResponse name(String name);

  OpenProgramResponse mentorsPerMentee(int mentorsPerMentee);

  OpenProgramResponse allowOtherCourses(bool allowOtherCourses);

  OpenProgramResponse startsAt(DateTime startsAt);

  OpenProgramResponse endsAt(DateTime? endsAt);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `OpenProgramResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// OpenProgramResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  OpenProgramResponse call({
    UuidValue id,
    UuidValue caId,
    String name,
    int mentorsPerMentee,
    bool allowOtherCourses,
    DateTime startsAt,
    DateTime? endsAt,
  });
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfOpenProgramResponse.copyWith(...)` or call `instanceOfOpenProgramResponse.copyWith.fieldName(value)` for a single field.
class _$OpenProgramResponseCWProxyImpl implements _$OpenProgramResponseCWProxy {
  const _$OpenProgramResponseCWProxyImpl(this._value);

  final OpenProgramResponse _value;

  @override
  OpenProgramResponse id(UuidValue id) => call(id: id);

  @override
  OpenProgramResponse caId(UuidValue caId) => call(caId: caId);

  @override
  OpenProgramResponse name(String name) => call(name: name);

  @override
  OpenProgramResponse mentorsPerMentee(int mentorsPerMentee) =>
      call(mentorsPerMentee: mentorsPerMentee);

  @override
  OpenProgramResponse allowOtherCourses(bool allowOtherCourses) =>
      call(allowOtherCourses: allowOtherCourses);

  @override
  OpenProgramResponse startsAt(DateTime startsAt) => call(startsAt: startsAt);

  @override
  OpenProgramResponse endsAt(DateTime? endsAt) => call(endsAt: endsAt);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `OpenProgramResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// OpenProgramResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  OpenProgramResponse call({
    Object? id = const $CopyWithPlaceholder(),
    Object? caId = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
    Object? mentorsPerMentee = const $CopyWithPlaceholder(),
    Object? allowOtherCourses = const $CopyWithPlaceholder(),
    Object? startsAt = const $CopyWithPlaceholder(),
    Object? endsAt = const $CopyWithPlaceholder(),
  }) {
    return OpenProgramResponse(
      id: id == const $CopyWithPlaceholder() || id == null
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as UuidValue,
      caId: caId == const $CopyWithPlaceholder() || caId == null
          ? _value.caId
          // ignore: cast_nullable_to_non_nullable
          : caId as UuidValue,
      name: name == const $CopyWithPlaceholder() || name == null
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String,
      mentorsPerMentee:
          mentorsPerMentee == const $CopyWithPlaceholder() ||
              mentorsPerMentee == null
          ? _value.mentorsPerMentee
          // ignore: cast_nullable_to_non_nullable
          : mentorsPerMentee as int,
      allowOtherCourses:
          allowOtherCourses == const $CopyWithPlaceholder() ||
              allowOtherCourses == null
          ? _value.allowOtherCourses
          // ignore: cast_nullable_to_non_nullable
          : allowOtherCourses as bool,
      startsAt: startsAt == const $CopyWithPlaceholder() || startsAt == null
          ? _value.startsAt
          // ignore: cast_nullable_to_non_nullable
          : startsAt as DateTime,
      endsAt: endsAt == const $CopyWithPlaceholder()
          ? _value.endsAt
          // ignore: cast_nullable_to_non_nullable
          : endsAt as DateTime?,
    );
  }
}

extension $OpenProgramResponseCopyWith on OpenProgramResponse {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfOpenProgramResponse.copyWith(...)` or `instanceOfOpenProgramResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$OpenProgramResponseCWProxy get copyWith =>
      _$OpenProgramResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

OpenProgramResponse _$OpenProgramResponseFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('OpenProgramResponse', json, ($checkedConvert) {
  $checkKeys(
    json,
    requiredKeys: const [
      'id',
      'caId',
      'name',
      'mentorsPerMentee',
      'allowOtherCourses',
      'startsAt',
      'endsAt',
    ],
  );
  final val = OpenProgramResponse(
    id: $checkedConvert(
      'id',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
    caId: $checkedConvert(
      'caId',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
    name: $checkedConvert('name', (v) => v as String),
    mentorsPerMentee: $checkedConvert(
      'mentorsPerMentee',
      (v) => (v as num).toInt(),
    ),
    allowOtherCourses: $checkedConvert('allowOtherCourses', (v) => v as bool),
    startsAt: $checkedConvert('startsAt', (v) => DateTime.parse(v as String)),
    endsAt: $checkedConvert(
      'endsAt',
      (v) => v == null ? null : DateTime.parse(v as String),
    ),
  );
  return val;
});

Map<String, dynamic> _$OpenProgramResponseToJson(
  OpenProgramResponse instance,
) => <String, dynamic>{
  'id': const UuidValueConverter().toJson(instance.id),
  'caId': const UuidValueConverter().toJson(instance.caId),
  'name': instance.name,
  'mentorsPerMentee': instance.mentorsPerMentee,
  'allowOtherCourses': instance.allowOtherCourses,
  'startsAt': instance.startsAt.toIso8601String(),
  'endsAt': instance.endsAt?.toIso8601String(),
};
