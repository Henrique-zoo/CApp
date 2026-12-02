// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'participant_summary_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ParticipantSummaryResponseCWProxy {
  ParticipantSummaryResponse id(UuidValue id);

  ParticipantSummaryResponse programId(UuidValue programId);

  ParticipantSummaryResponse userId(UuidValue userId);

  ParticipantSummaryResponse role(String role);

  ParticipantSummaryResponse status(String status);

  ParticipantSummaryResponse includeOtherCoursesInQuiz(
    bool includeOtherCoursesInQuiz,
  );

  ParticipantSummaryResponse joinedAt(DateTime joinedAt);

  ParticipantSummaryResponse leftAt(DateTime? leftAt);

  ParticipantSummaryResponse displayName(String displayName);

  ParticipantSummaryResponse courseName(String courseName);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ParticipantSummaryResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ParticipantSummaryResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  ParticipantSummaryResponse call({
    UuidValue id,
    UuidValue programId,
    UuidValue userId,
    String role,
    String status,
    bool includeOtherCoursesInQuiz,
    DateTime joinedAt,
    DateTime? leftAt,
    String displayName,
    String courseName,
  });
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfParticipantSummaryResponse.copyWith(...)` or call `instanceOfParticipantSummaryResponse.copyWith.fieldName(value)` for a single field.
class _$ParticipantSummaryResponseCWProxyImpl
    implements _$ParticipantSummaryResponseCWProxy {
  const _$ParticipantSummaryResponseCWProxyImpl(this._value);

  final ParticipantSummaryResponse _value;

  @override
  ParticipantSummaryResponse id(UuidValue id) => call(id: id);

  @override
  ParticipantSummaryResponse programId(UuidValue programId) =>
      call(programId: programId);

  @override
  ParticipantSummaryResponse userId(UuidValue userId) => call(userId: userId);

  @override
  ParticipantSummaryResponse role(String role) => call(role: role);

  @override
  ParticipantSummaryResponse status(String status) => call(status: status);

  @override
  ParticipantSummaryResponse includeOtherCoursesInQuiz(
    bool includeOtherCoursesInQuiz,
  ) => call(includeOtherCoursesInQuiz: includeOtherCoursesInQuiz);

  @override
  ParticipantSummaryResponse joinedAt(DateTime joinedAt) =>
      call(joinedAt: joinedAt);

  @override
  ParticipantSummaryResponse leftAt(DateTime? leftAt) => call(leftAt: leftAt);

  @override
  ParticipantSummaryResponse displayName(String displayName) =>
      call(displayName: displayName);

  @override
  ParticipantSummaryResponse courseName(String courseName) =>
      call(courseName: courseName);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ParticipantSummaryResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ParticipantSummaryResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  ParticipantSummaryResponse call({
    Object? id = const $CopyWithPlaceholder(),
    Object? programId = const $CopyWithPlaceholder(),
    Object? userId = const $CopyWithPlaceholder(),
    Object? role = const $CopyWithPlaceholder(),
    Object? status = const $CopyWithPlaceholder(),
    Object? includeOtherCoursesInQuiz = const $CopyWithPlaceholder(),
    Object? joinedAt = const $CopyWithPlaceholder(),
    Object? leftAt = const $CopyWithPlaceholder(),
    Object? displayName = const $CopyWithPlaceholder(),
    Object? courseName = const $CopyWithPlaceholder(),
  }) {
    return ParticipantSummaryResponse(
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
      displayName:
          displayName == const $CopyWithPlaceholder() || displayName == null
          ? _value.displayName
          // ignore: cast_nullable_to_non_nullable
          : displayName as String,
      courseName:
          courseName == const $CopyWithPlaceholder() || courseName == null
          ? _value.courseName
          // ignore: cast_nullable_to_non_nullable
          : courseName as String,
    );
  }
}

extension $ParticipantSummaryResponseCopyWith on ParticipantSummaryResponse {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfParticipantSummaryResponse.copyWith(...)` or `instanceOfParticipantSummaryResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ParticipantSummaryResponseCWProxy get copyWith =>
      _$ParticipantSummaryResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ParticipantSummaryResponse _$ParticipantSummaryResponseFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('ParticipantSummaryResponse', json, ($checkedConvert) {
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
      'displayName',
      'courseName',
    ],
  );
  final val = ParticipantSummaryResponse(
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
    joinedAt: $checkedConvert('joinedAt', (v) => DateTime.parse(v as String)),
    leftAt: $checkedConvert(
      'leftAt',
      (v) => v == null ? null : DateTime.parse(v as String),
    ),
    displayName: $checkedConvert('displayName', (v) => v as String),
    courseName: $checkedConvert('courseName', (v) => v as String),
  );
  return val;
});

Map<String, dynamic> _$ParticipantSummaryResponseToJson(
  ParticipantSummaryResponse instance,
) => <String, dynamic>{
  'id': const UuidValueConverter().toJson(instance.id),
  'programId': const UuidValueConverter().toJson(instance.programId),
  'userId': const UuidValueConverter().toJson(instance.userId),
  'role': instance.role,
  'status': instance.status,
  'includeOtherCoursesInQuiz': instance.includeOtherCoursesInQuiz,
  'joinedAt': instance.joinedAt.toIso8601String(),
  'leftAt': instance.leftAt?.toIso8601String(),
  'displayName': instance.displayName,
  'courseName': instance.courseName,
};
