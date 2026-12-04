// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'enrollment_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$EnrollmentRequestCWProxy {
  EnrollmentRequest role(String role);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `EnrollmentRequest(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// EnrollmentRequest(...).copyWith(id: 12, name: "My name")
  /// ```
  EnrollmentRequest call({String role});
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfEnrollmentRequest.copyWith(...)` or call `instanceOfEnrollmentRequest.copyWith.fieldName(value)` for a single field.
class _$EnrollmentRequestCWProxyImpl implements _$EnrollmentRequestCWProxy {
  const _$EnrollmentRequestCWProxyImpl(this._value);

  final EnrollmentRequest _value;

  @override
  EnrollmentRequest role(String role) => call(role: role);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `EnrollmentRequest(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// EnrollmentRequest(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  EnrollmentRequest call({Object? role = const $CopyWithPlaceholder()}) {
    return EnrollmentRequest(
      role: role == const $CopyWithPlaceholder() || role == null
          ? _value.role
          // ignore: cast_nullable_to_non_nullable
          : role as String,
    );
  }
}

extension $EnrollmentRequestCopyWith on EnrollmentRequest {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfEnrollmentRequest.copyWith(...)` or `instanceOfEnrollmentRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$EnrollmentRequestCWProxy get copyWith =>
      _$EnrollmentRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EnrollmentRequest _$EnrollmentRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('EnrollmentRequest', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['role']);
      final val = EnrollmentRequest(
        role: $checkedConvert('role', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$EnrollmentRequestToJson(EnrollmentRequest instance) =>
    <String, dynamic>{'role': instance.role};
