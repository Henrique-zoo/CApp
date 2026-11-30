// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'program_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ProgramResponseCWProxy {
  ProgramResponse id(UuidValue id);

  ProgramResponse caId(UuidValue caId);

  ProgramResponse createdById(UuidValue createdById);

  ProgramResponse name(String name);

  ProgramResponse status(String status);

  ProgramResponse matchingStrategy(String matchingStrategy);

  ProgramResponse mentorsPerMentee(int mentorsPerMentee);

  ProgramResponse allowOtherCourses(bool allowOtherCourses);

  ProgramResponse startsAt(DateTime startsAt);

  ProgramResponse endsAt(DateTime? endsAt);

  ProgramResponse enabledStrategies(List<String> enabledStrategies);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ProgramResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ProgramResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  ProgramResponse call({
    UuidValue id,
    UuidValue caId,
    UuidValue createdById,
    String name,
    String status,
    String matchingStrategy,
    int mentorsPerMentee,
    bool allowOtherCourses,
    DateTime startsAt,
    DateTime? endsAt,
    List<String> enabledStrategies,
  });
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfProgramResponse.copyWith(...)` or call `instanceOfProgramResponse.copyWith.fieldName(value)` for a single field.
class _$ProgramResponseCWProxyImpl implements _$ProgramResponseCWProxy {
  const _$ProgramResponseCWProxyImpl(this._value);

  final ProgramResponse _value;

  @override
  ProgramResponse id(UuidValue id) => call(id: id);

  @override
  ProgramResponse caId(UuidValue caId) => call(caId: caId);

  @override
  ProgramResponse createdById(UuidValue createdById) =>
      call(createdById: createdById);

  @override
  ProgramResponse name(String name) => call(name: name);

  @override
  ProgramResponse status(String status) => call(status: status);

  @override
  ProgramResponse matchingStrategy(String matchingStrategy) =>
      call(matchingStrategy: matchingStrategy);

  @override
  ProgramResponse mentorsPerMentee(int mentorsPerMentee) =>
      call(mentorsPerMentee: mentorsPerMentee);

  @override
  ProgramResponse allowOtherCourses(bool allowOtherCourses) =>
      call(allowOtherCourses: allowOtherCourses);

  @override
  ProgramResponse startsAt(DateTime startsAt) => call(startsAt: startsAt);

  @override
  ProgramResponse endsAt(DateTime? endsAt) => call(endsAt: endsAt);

  @override
  ProgramResponse enabledStrategies(List<String> enabledStrategies) =>
      call(enabledStrategies: enabledStrategies);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ProgramResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ProgramResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  ProgramResponse call({
    Object? id = const $CopyWithPlaceholder(),
    Object? caId = const $CopyWithPlaceholder(),
    Object? createdById = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
    Object? status = const $CopyWithPlaceholder(),
    Object? matchingStrategy = const $CopyWithPlaceholder(),
    Object? mentorsPerMentee = const $CopyWithPlaceholder(),
    Object? allowOtherCourses = const $CopyWithPlaceholder(),
    Object? startsAt = const $CopyWithPlaceholder(),
    Object? endsAt = const $CopyWithPlaceholder(),
    Object? enabledStrategies = const $CopyWithPlaceholder(),
  }) {
    return ProgramResponse(
      id: id == const $CopyWithPlaceholder() || id == null
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as UuidValue,
      caId: caId == const $CopyWithPlaceholder() || caId == null
          ? _value.caId
          // ignore: cast_nullable_to_non_nullable
          : caId as UuidValue,
      createdById:
          createdById == const $CopyWithPlaceholder() || createdById == null
          ? _value.createdById
          // ignore: cast_nullable_to_non_nullable
          : createdById as UuidValue,
      name: name == const $CopyWithPlaceholder() || name == null
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String,
      status: status == const $CopyWithPlaceholder() || status == null
          ? _value.status
          // ignore: cast_nullable_to_non_nullable
          : status as String,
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
      enabledStrategies:
          enabledStrategies == const $CopyWithPlaceholder() ||
              enabledStrategies == null
          ? _value.enabledStrategies
          // ignore: cast_nullable_to_non_nullable
          : enabledStrategies as List<String>,
    );
  }
}

extension $ProgramResponseCopyWith on ProgramResponse {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfProgramResponse.copyWith(...)` or `instanceOfProgramResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ProgramResponseCWProxy get copyWith => _$ProgramResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProgramResponse _$ProgramResponseFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('ProgramResponse', json, ($checkedConvert) {
  $checkKeys(
    json,
    requiredKeys: const [
      'id',
      'caId',
      'createdById',
      'name',
      'status',
      'matchingStrategy',
      'mentorsPerMentee',
      'allowOtherCourses',
      'startsAt',
      'endsAt',
      'enabledStrategies',
    ],
  );
  final val = ProgramResponse(
    id: $checkedConvert(
      'id',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
    caId: $checkedConvert(
      'caId',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
    createdById: $checkedConvert(
      'createdById',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
    name: $checkedConvert('name', (v) => v as String),
    status: $checkedConvert('status', (v) => v as String),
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
    enabledStrategies: $checkedConvert(
      'enabledStrategies',
      (v) => (v as List<dynamic>).map((e) => e as String).toList(),
    ),
  );
  return val;
});

Map<String, dynamic> _$ProgramResponseToJson(ProgramResponse instance) =>
    <String, dynamic>{
      'id': const UuidValueConverter().toJson(instance.id),
      'caId': const UuidValueConverter().toJson(instance.caId),
      'createdById': const UuidValueConverter().toJson(instance.createdById),
      'name': instance.name,
      'status': instance.status,
      'matchingStrategy': instance.matchingStrategy,
      'mentorsPerMentee': instance.mentorsPerMentee,
      'allowOtherCourses': instance.allowOtherCourses,
      'startsAt': instance.startsAt.toIso8601String(),
      'endsAt': instance.endsAt?.toIso8601String(),
      'enabledStrategies': instance.enabledStrategies,
    };
