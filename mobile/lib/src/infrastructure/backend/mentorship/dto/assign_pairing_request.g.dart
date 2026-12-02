// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'assign_pairing_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$AssignPairingRequestCWProxy {
  AssignPairingRequest mentorId(UuidValue mentorId);

  AssignPairingRequest menteeId(UuidValue menteeId);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `AssignPairingRequest(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// AssignPairingRequest(...).copyWith(id: 12, name: "My name")
  /// ```
  AssignPairingRequest call({UuidValue mentorId, UuidValue menteeId});
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfAssignPairingRequest.copyWith(...)` or call `instanceOfAssignPairingRequest.copyWith.fieldName(value)` for a single field.
class _$AssignPairingRequestCWProxyImpl
    implements _$AssignPairingRequestCWProxy {
  const _$AssignPairingRequestCWProxyImpl(this._value);

  final AssignPairingRequest _value;

  @override
  AssignPairingRequest mentorId(UuidValue mentorId) => call(mentorId: mentorId);

  @override
  AssignPairingRequest menteeId(UuidValue menteeId) => call(menteeId: menteeId);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `AssignPairingRequest(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// AssignPairingRequest(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  AssignPairingRequest call({
    Object? mentorId = const $CopyWithPlaceholder(),
    Object? menteeId = const $CopyWithPlaceholder(),
  }) {
    return AssignPairingRequest(
      mentorId: mentorId == const $CopyWithPlaceholder() || mentorId == null
          ? _value.mentorId
          // ignore: cast_nullable_to_non_nullable
          : mentorId as UuidValue,
      menteeId: menteeId == const $CopyWithPlaceholder() || menteeId == null
          ? _value.menteeId
          // ignore: cast_nullable_to_non_nullable
          : menteeId as UuidValue,
    );
  }
}

extension $AssignPairingRequestCopyWith on AssignPairingRequest {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfAssignPairingRequest.copyWith(...)` or `instanceOfAssignPairingRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$AssignPairingRequestCWProxy get copyWith =>
      _$AssignPairingRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AssignPairingRequest _$AssignPairingRequestFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('AssignPairingRequest', json, ($checkedConvert) {
  $checkKeys(json, requiredKeys: const ['mentorId', 'menteeId']);
  final val = AssignPairingRequest(
    mentorId: $checkedConvert(
      'mentorId',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
    menteeId: $checkedConvert(
      'menteeId',
      (v) => const UuidValueConverter().fromJson(v as String),
    ),
  );
  return val;
});

Map<String, dynamic> _$AssignPairingRequestToJson(
  AssignPairingRequest instance,
) => <String, dynamic>{
  'mentorId': const UuidValueConverter().toJson(instance.mentorId),
  'menteeId': const UuidValueConverter().toJson(instance.menteeId),
};
