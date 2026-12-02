// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'pairing_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$PairingResponseCWProxy {
  PairingResponse id(UuidValue id);

  PairingResponse programId(UuidValue programId);

  PairingResponse mentorId(UuidValue mentorId);

  PairingResponse menteeId(UuidValue menteeId);

  PairingResponse suggestionId(String? suggestionId);

  PairingResponse confirmedById(UuidValue confirmedById);

  PairingResponse status(String status);

  PairingResponse startsAt(DateTime startsAt);

  PairingResponse endsAt(DateTime? endsAt);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `PairingResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// PairingResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  PairingResponse call({
    UuidValue id,
    UuidValue programId,
    UuidValue mentorId,
    UuidValue menteeId,
    String? suggestionId,
    UuidValue confirmedById,
    String status,
    DateTime startsAt,
    DateTime? endsAt,
  });
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfPairingResponse.copyWith(...)` or call `instanceOfPairingResponse.copyWith.fieldName(value)` for a single field.
class _$PairingResponseCWProxyImpl implements _$PairingResponseCWProxy {
  const _$PairingResponseCWProxyImpl(this._value);

  final PairingResponse _value;

  @override
  PairingResponse id(UuidValue id) => call(id: id);

  @override
  PairingResponse programId(UuidValue programId) => call(programId: programId);

  @override
  PairingResponse mentorId(UuidValue mentorId) => call(mentorId: mentorId);

  @override
  PairingResponse menteeId(UuidValue menteeId) => call(menteeId: menteeId);

  @override
  PairingResponse suggestionId(String? suggestionId) =>
      call(suggestionId: suggestionId);

  @override
  PairingResponse confirmedById(UuidValue confirmedById) =>
      call(confirmedById: confirmedById);

  @override
  PairingResponse status(String status) => call(status: status);

  @override
  PairingResponse startsAt(DateTime startsAt) => call(startsAt: startsAt);

  @override
  PairingResponse endsAt(DateTime? endsAt) => call(endsAt: endsAt);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `PairingResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// PairingResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  PairingResponse call({
    Object? id = const $CopyWithPlaceholder(),
    Object? programId = const $CopyWithPlaceholder(),
    Object? mentorId = const $CopyWithPlaceholder(),
    Object? menteeId = const $CopyWithPlaceholder(),
    Object? suggestionId = const $CopyWithPlaceholder(),
    Object? confirmedById = const $CopyWithPlaceholder(),
    Object? status = const $CopyWithPlaceholder(),
    Object? startsAt = const $CopyWithPlaceholder(),
    Object? endsAt = const $CopyWithPlaceholder(),
  }) {
    return PairingResponse(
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
    );
  }
}

extension $PairingResponseCopyWith on PairingResponse {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfPairingResponse.copyWith(...)` or `instanceOfPairingResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$PairingResponseCWProxy get copyWith => _$PairingResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PairingResponse _$PairingResponseFromJson(Map<String, dynamic> json) =>
    $checkedCreate('PairingResponse', json, ($checkedConvert) {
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
        ],
      );
      final val = PairingResponse(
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
        startsAt: $checkedConvert(
          'startsAt',
          (v) => DateTime.parse(v as String),
        ),
        endsAt: $checkedConvert(
          'endsAt',
          (v) => v == null ? null : DateTime.parse(v as String),
        ),
      );
      return val;
    });

Map<String, dynamic> _$PairingResponseToJson(
  PairingResponse instance,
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
};
