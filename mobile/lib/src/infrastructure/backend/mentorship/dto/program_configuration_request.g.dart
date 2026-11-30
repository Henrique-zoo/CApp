// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'program_configuration_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ProgramConfigurationRequestCWProxy {
  ProgramConfigurationRequest name(String name);

  ProgramConfigurationRequest matchingStrategy(String matchingStrategy);

  ProgramConfigurationRequest mentorsPerMentee(int mentorsPerMentee);

  ProgramConfigurationRequest allowOtherCourses(bool allowOtherCourses);

  ProgramConfigurationRequest startsAt(DateTime startsAt);

  ProgramConfigurationRequest endsAt(DateTime? endsAt);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ProgramConfigurationRequest(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ProgramConfigurationRequest(...).copyWith(id: 12, name: "My name")
  /// ```
  ProgramConfigurationRequest call({
    String name,
    String matchingStrategy,
    int mentorsPerMentee,
    bool allowOtherCourses,
    DateTime startsAt,
    DateTime? endsAt,
  });
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfProgramConfigurationRequest.copyWith(...)` or call `instanceOfProgramConfigurationRequest.copyWith.fieldName(value)` for a single field.
class _$ProgramConfigurationRequestCWProxyImpl
    implements _$ProgramConfigurationRequestCWProxy {
  const _$ProgramConfigurationRequestCWProxyImpl(this._value);

  final ProgramConfigurationRequest _value;

  @override
  ProgramConfigurationRequest name(String name) => call(name: name);

  @override
  ProgramConfigurationRequest matchingStrategy(String matchingStrategy) =>
      call(matchingStrategy: matchingStrategy);

  @override
  ProgramConfigurationRequest mentorsPerMentee(int mentorsPerMentee) =>
      call(mentorsPerMentee: mentorsPerMentee);

  @override
  ProgramConfigurationRequest allowOtherCourses(bool allowOtherCourses) =>
      call(allowOtherCourses: allowOtherCourses);

  @override
  ProgramConfigurationRequest startsAt(DateTime startsAt) =>
      call(startsAt: startsAt);

  @override
  ProgramConfigurationRequest endsAt(DateTime? endsAt) => call(endsAt: endsAt);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ProgramConfigurationRequest(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ProgramConfigurationRequest(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  ProgramConfigurationRequest call({
    Object? name = const $CopyWithPlaceholder(),
    Object? matchingStrategy = const $CopyWithPlaceholder(),
    Object? mentorsPerMentee = const $CopyWithPlaceholder(),
    Object? allowOtherCourses = const $CopyWithPlaceholder(),
    Object? startsAt = const $CopyWithPlaceholder(),
    Object? endsAt = const $CopyWithPlaceholder(),
  }) {
    return ProgramConfigurationRequest(
      name: name == const $CopyWithPlaceholder() || name == null
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String,
      matchingStrategy:
          matchingStrategy == const $CopyWithPlaceholder() ||
              matchingStrategy == null
          ? _value.matchingStrategy
          // ignore: cast_nullable_to_non_nullable
          : matchingStrategy as String,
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

extension $ProgramConfigurationRequestCopyWith on ProgramConfigurationRequest {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfProgramConfigurationRequest.copyWith(...)` or `instanceOfProgramConfigurationRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ProgramConfigurationRequestCWProxy get copyWith =>
      _$ProgramConfigurationRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProgramConfigurationRequest _$ProgramConfigurationRequestFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('ProgramConfigurationRequest', json, ($checkedConvert) {
  $checkKeys(
    json,
    requiredKeys: const [
      'name',
      'matchingStrategy',
      'mentorsPerMentee',
      'allowOtherCourses',
      'startsAt',
      'endsAt',
    ],
  );
  final val = ProgramConfigurationRequest(
    name: $checkedConvert('name', (v) => v as String),
    matchingStrategy: $checkedConvert('matchingStrategy', (v) => v as String),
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

Map<String, dynamic> _$ProgramConfigurationRequestToJson(
  ProgramConfigurationRequest instance,
) => <String, dynamic>{
  'name': instance.name,
  'matchingStrategy': instance.matchingStrategy,
  'mentorsPerMentee': instance.mentorsPerMentee,
  'allowOtherCourses': instance.allowOtherCourses,
  'startsAt': instance.startsAt.toIso8601String(),
  'endsAt': instance.endsAt?.toIso8601String(),
};
