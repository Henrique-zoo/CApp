// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'participant_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ParticipantResponseCWProxy {
  ParticipantResponse id(UuidValue id);

  ParticipantResponse programId(UuidValue programId);

  ParticipantResponse userId(UuidValue userId);

  ParticipantResponse role(String role);

  ParticipantResponse status(String status);

  ParticipantResponse includeOtherCoursesInQuiz(bool includeOtherCoursesInQuiz);

  ParticipantResponse joinedAt(DateTime joinedAt);

  ParticipantResponse leftAt(DateTime? leftAt);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ParticipantResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ParticipantResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  ParticipantResponse call({
    UuidValue id,
    UuidValue programId,
    UuidValue userId,
    String role,
    String status,
    bool includeOtherCoursesInQuiz,
    DateTime joinedAt,
    DateTime? leftAt,
  });
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfParticipantResponse.copyWith(...)` or call `instanceOfParticipantResponse.copyWith.fieldName(value)` for a single field.
class _$ParticipantResponseCWProxyImpl implements _$ParticipantResponseCWProxy {
  const _$ParticipantResponseCWProxyImpl(this._value);

  final ParticipantResponse _value;

  @override
  ParticipantResponse id(UuidValue id) => call(id: id);

  @override
  ParticipantResponse programId(UuidValue programId) =>
      call(programId: programId);

  @override
  ParticipantResponse userId(UuidValue userId) => call(userId: userId);

  @override
  ParticipantResponse role(String role) => call(role: role);

  @override
  ParticipantResponse status(String status) => call(status: status);

  @override
  ParticipantResponse includeOtherCoursesInQuiz(
    bool includeOtherCoursesInQuiz,
  ) => call(includeOtherCoursesInQuiz: includeOtherCoursesInQuiz);

  @override
  ParticipantResponse joinedAt(DateTime joinedAt) => call(joinedAt: joinedAt);

  @override
  ParticipantResponse leftAt(DateTime? leftAt) => call(leftAt: leftAt);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ParticipantResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ParticipantResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  ParticipantResponse call({
    Object? id = const $CopyWithPlaceholder(),
    Object? programId = const $CopyWithPlaceholder(),
    Object? userId = const $CopyWithPlaceholder(),
    Object? role = const $CopyWithPlaceholder(),
    Object? status = const $CopyWithPlaceholder(),
    Object? includeOtherCoursesInQuiz = const $CopyWithPlaceholder(),
    Object? joinedAt = const $CopyWithPlaceholder(),
    Object? leftAt = const $CopyWithPlaceholder(),
  }) {
    return ParticipantResponse(
      id: id == const $CopyWithPlaceholder() || id == null
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as UuidValue,
      programId: programId == const $CopyWithPlaceholder() || programId == null
          ? _value.programId
          // ignore: cast_nullable_to_non_nullable
          : programId as UuidValue,
      userId: userId == const $CopyWithPlaceholder() || userId == null
          ? _value.userId
          // ignore: cast_nullable_to_non_nullable
          : userId as UuidValue,
      role: role == const $CopyWithPlaceholder() || role == null
          ? _value.role
          // ignore: cast_nullable_to_non_nullable
          : role as String,
      status: status == const $CopyWithPlaceholder() || status == null
          ? _value.status
          // ignore: cast_nullable_to_non_nullable
          : status as String,
      includeOtherCoursesInQuiz:
          includeOtherCoursesInQuiz == const $CopyWithPlaceholder() ||
              includeOtherCoursesInQuiz == null
          ? _value.includeOtherCoursesInQuiz
          // ignore: cast_nullable_to_non_nullable
          : includeOtherCoursesInQuiz as bool,
      joinedAt: joinedAt == const $CopyWithPlaceholder() || joinedAt == null
          ? _value.joinedAt
          // ignore: cast_nullable_to_non_nullable
          : joinedAt as DateTime,
      leftAt: leftAt == const $CopyWithPlaceholder()
          ? _value.leftAt
          // ignore: cast_nullable_to_non_nullable
          : leftAt as DateTime?,
    );
  }
}

extension $ParticipantResponseCopyWith on ParticipantResponse {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfParticipantResponse.copyWith(...)` or `instanceOfParticipantResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ParticipantResponseCWProxy get copyWith =>
      _$ParticipantResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ParticipantResponse _$ParticipantResponseFromJson(Map<String, dynamic> json) =>
    $checkedCreate('ParticipantResponse', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const [
          'id',
          'programId',
          'userId',
          'role',
          'status',
          'includeOtherCoursesInQuiz',
          'joinedAt',
          'leftAt',
        ],
      );
      final val = ParticipantResponse(
        id: $checkedConvert(
          'id',
          (v) => const UuidValueConverter().fromJson(v as String),
        ),
        programId: $checkedConvert(
          'programId',
          (v) => const UuidValueConverter().fromJson(v as String),
        ),
        userId: $checkedConvert(
          'userId',
          (v) => const UuidValueConverter().fromJson(v as String),
        ),
        role: $checkedConvert('role', (v) => v as String),
        status: $checkedConvert('status', (v) => v as String),
        includeOtherCoursesInQuiz: $checkedConvert(
          'includeOtherCoursesInQuiz',
          (v) => v as bool,
        ),
        joinedAt: $checkedConvert(
          'joinedAt',
          (v) => DateTime.parse(v as String),
        ),
        leftAt: $checkedConvert(
          'leftAt',
          (v) => v == null ? null : DateTime.parse(v as String),
        ),
      );
      return val;
    });

Map<String, dynamic> _$ParticipantResponseToJson(
  ParticipantResponse instance,
) => <String, dynamic>{
  'id': const UuidValueConverter().toJson(instance.id),
  'programId': const UuidValueConverter().toJson(instance.programId),
  'userId': const UuidValueConverter().toJson(instance.userId),
  'role': instance.role,
  'status': instance.status,
  'includeOtherCoursesInQuiz': instance.includeOtherCoursesInQuiz,
  'joinedAt': instance.joinedAt.toIso8601String(),
  'leftAt': instance.leftAt?.toIso8601String(),
};
