// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'pairing_summary_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$PairingSummaryResponseCWProxy {
  PairingSummaryResponse id(UuidValue id);

  PairingSummaryResponse programId(UuidValue programId);

  PairingSummaryResponse mentorId(UuidValue mentorId);

  PairingSummaryResponse menteeId(UuidValue menteeId);

  PairingSummaryResponse suggestionId(String? suggestionId);

  PairingSummaryResponse confirmedById(UuidValue confirmedById);

  PairingSummaryResponse status(String status);

  PairingSummaryResponse startsAt(DateTime startsAt);

  PairingSummaryResponse endsAt(DateTime? endsAt);

  PairingSummaryResponse mentorDisplayName(String mentorDisplayName);

  PairingSummaryResponse mentorCourseName(String mentorCourseName);

  PairingSummaryResponse menteeDisplayName(String menteeDisplayName);

  PairingSummaryResponse menteeCourseName(String menteeCourseName);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `PairingSummaryResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// PairingSummaryResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  PairingSummaryResponse call({
    UuidValue id,
    UuidValue programId,
    UuidValue mentorId,
    UuidValue menteeId,
    String? suggestionId,
    UuidValue confirmedById,
    String status,
    DateTime startsAt,
    DateTime? endsAt,
    String mentorDisplayName,
    String mentorCourseName,
    String menteeDisplayName,
    String menteeCourseName,
  });
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfPairingSummaryResponse.copyWith(...)` or call `instanceOfPairingSummaryResponse.copyWith.fieldName(value)` for a single field.
class _$PairingSummaryResponseCWProxyImpl
    implements _$PairingSummaryResponseCWProxy {
  const _$PairingSummaryResponseCWProxyImpl(this._value);

  final PairingSummaryResponse _value;

  @override
  PairingSummaryResponse id(UuidValue id) => call(id: id);

  @override
  PairingSummaryResponse programId(UuidValue programId) =>
      call(programId: programId);

  @override
  PairingSummaryResponse mentorId(UuidValue mentorId) =>
      call(mentorId: mentorId);

  @override
  PairingSummaryResponse menteeId(UuidValue menteeId) =>
      call(menteeId: menteeId);

  @override
  PairingSummaryResponse suggestionId(String? suggestionId) =>
      call(suggestionId: suggestionId);

  @override
  PairingSummaryResponse confirmedById(UuidValue confirmedById) =>
      call(confirmedById: confirmedById);

  @override
  PairingSummaryResponse status(String status) => call(status: status);

  @override
  PairingSummaryResponse startsAt(DateTime startsAt) =>
      call(startsAt: startsAt);

  @override
  PairingSummaryResponse endsAt(DateTime? endsAt) => call(endsAt: endsAt);

  @override
  PairingSummaryResponse mentorDisplayName(String mentorDisplayName) =>
      call(mentorDisplayName: mentorDisplayName);

  @override
  PairingSummaryResponse mentorCourseName(String mentorCourseName) =>
      call(mentorCourseName: mentorCourseName);

  @override
  PairingSummaryResponse menteeDisplayName(String menteeDisplayName) =>
      call(menteeDisplayName: menteeDisplayName);

  @override
  PairingSummaryResponse menteeCourseName(String menteeCourseName) =>
      call(menteeCourseName: menteeCourseName);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `PairingSummaryResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// PairingSummaryResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  PairingSummaryResponse call({
    Object? id = const $CopyWithPlaceholder(),
    Object? programId = const $CopyWithPlaceholder(),
    Object? mentorId = const $CopyWithPlaceholder(),
    Object? menteeId = const $CopyWithPlaceholder(),
    Object? suggestionId = const $CopyWithPlaceholder(),
    Object? confirmedById = const $CopyWithPlaceholder(),
    Object? status = const $CopyWithPlaceholder(),
    Object? startsAt = const $CopyWithPlaceholder(),
    Object? endsAt = const $CopyWithPlaceholder(),
    Object? mentorDisplayName = const $CopyWithPlaceholder(),
    Object? mentorCourseName = const $CopyWithPlaceholder(),
    Object? menteeDisplayName = const $CopyWithPlaceholder(),
    Object? menteeCourseName = const $CopyWithPlaceholder(),
  }) {
    return PairingSummaryResponse(
      id: id == const $CopyWithPlaceholder() || id == null
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as UuidValue,
      programId: programId == const $CopyWithPlaceholder() || programId == null
          ? _value.programId
          // ignore: cast_nullable_to_non_nullable
          : programId as UuidValue,
      mentorId: mentorId == const $CopyWithPlaceholder() || mentorId == null
          ? _value.mentorId
          // ignore: cast_nullable_to_non_nullable
          : mentorId as UuidValue,
      menteeId: menteeId == const $CopyWithPlaceholder() || menteeId == null
          ? _value.menteeId
          // ignore: cast_nullable_to_non_nullable
          : menteeId as UuidValue,
      suggestionId: suggestionId == const $CopyWithPlaceholder()
          ? _value.suggestionId
          // ignore: cast_nullable_to_non_nullable
          : suggestionId as String?,
      confirmedById:
          confirmedById == const $CopyWithPlaceholder() || confirmedById == null
          ? _value.confirmedById
          // ignore: cast_nullable_to_non_nullable
          : confirmedById as UuidValue,
      status: status == const $CopyWithPlaceholder() || status == null
          ? _value.status
          // ignore: cast_nullable_to_non_nullable
          : status as String,
      startsAt: startsAt == const $CopyWithPlaceholder() || startsAt == null
          ? _value.startsAt
          // ignore: cast_nullable_to_non_nullable
          : startsAt as DateTime,
      endsAt: endsAt == const $CopyWithPlaceholder()
          ? _value.endsAt
          // ignore: cast_nullable_to_non_nullable
          : endsAt as DateTime?,
      mentorDisplayName:
          mentorDisplayName == const $CopyWithPlaceholder() ||
              mentorDisplayName == null
          ? _value.mentorDisplayName
          // ignore: cast_nullable_to_non_nullable
          : mentorDisplayName as String,
      mentorCourseName:
          mentorCourseName == const $CopyWithPlaceholder() ||
              mentorCourseName == null
          ? _value.mentorCourseName
          // ignore: cast_nullable_to_non_nullable
          : mentorCourseName as String,
      menteeDisplayName:
          menteeDisplayName == const $CopyWithPlaceholder() ||
              menteeDisplayName == null
          ? _value.menteeDisplayName
          // ignore: cast_nullable_to_non_nullable
          : menteeDisplayName as String,
      menteeCourseName:
          menteeCourseName == const $CopyWithPlaceholder() ||
              menteeCourseName == null
          ? _value.menteeCourseName
          // ignore: cast_nullable_to_non_nullable
          : menteeCourseName as String,
    );
  }
}

extension $PairingSummaryResponseCopyWith on PairingSummaryResponse {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfPairingSummaryResponse.copyWith(...)` or `instanceOfPairingSummaryResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$PairingSummaryResponseCWProxy get copyWith =>
      _$PairingSummaryResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PairingSummaryResponse _$PairingSummaryResponseFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('PairingSummaryResponse', json, ($checkedConvert) {
  $checkKeys(
    json,
    requiredKeys: const [
      'id',
      'programId',
      'mentorId',
      'menteeId',
      'suggestionId',
      'confirmedById',
      'status',
      'startsAt',
      'endsAt',
      'mentorDisplayName',
      'mentorCourseName',
      'menteeDisplayName',
      'menteeCourseName',
    ],
  );
  final val = PairingSummaryResponse(
    id: $checkedConvert(
      'id',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
    programId: $checkedConvert(
      'programId',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
    mentorId: $checkedConvert(
      'mentorId',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
    menteeId: $checkedConvert(
      'menteeId',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
    suggestionId: $checkedConvert('suggestionId', (v) => v as String?),
    confirmedById: $checkedConvert(
      'confirmedById',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
    status: $checkedConvert('status', (v) => v as String),
    startsAt: $checkedConvert('startsAt', (v) => DateTime.parse(v as String)),
    endsAt: $checkedConvert(
      'endsAt',
      (v) => v == null ? null : DateTime.parse(v as String),
    ),
    mentorDisplayName: $checkedConvert('mentorDisplayName', (v) => v as String),
    mentorCourseName: $checkedConvert('mentorCourseName', (v) => v as String),
    menteeDisplayName: $checkedConvert('menteeDisplayName', (v) => v as String),
    menteeCourseName: $checkedConvert('menteeCourseName', (v) => v as String),
  );
  return val;
});

Map<String, dynamic> _$PairingSummaryResponseToJson(
  PairingSummaryResponse instance,
) => <String, dynamic>{
  'id': const UuidValueConverter().toJson(instance.id),
  'programId': const UuidValueConverter().toJson(instance.programId),
  'mentorId': const UuidValueConverter().toJson(instance.mentorId),
  'menteeId': const UuidValueConverter().toJson(instance.menteeId),
  'suggestionId': instance.suggestionId,
  'confirmedById': const UuidValueConverter().toJson(instance.confirmedById),
  'status': instance.status,
  'startsAt': instance.startsAt.toIso8601String(),
  'endsAt': instance.endsAt?.toIso8601String(),
  'mentorDisplayName': instance.mentorDisplayName,
  'mentorCourseName': instance.mentorCourseName,
  'menteeDisplayName': instance.menteeDisplayName,
  'menteeCourseName': instance.menteeCourseName,
};
