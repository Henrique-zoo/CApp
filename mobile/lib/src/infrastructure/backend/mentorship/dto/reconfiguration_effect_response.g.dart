// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'reconfiguration_effect_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ReconfigurationEffectResponseCWProxy {
  ReconfigurationEffectResponse previousStrategy(String previousStrategy);

  ReconfigurationEffectResponse strategyChanged(bool strategyChanged);

  ReconfigurationEffectResponse previousMentorsPerMentee(
    int previousMentorsPerMentee,
  );

  ReconfigurationEffectResponse mentorsPerMenteeReduced(
    bool mentorsPerMenteeReduced,
  );

  ReconfigurationEffectResponse otherCoursesDisabled(bool otherCoursesDisabled);

  ReconfigurationEffectResponse requiresExistingReview(
    bool requiresExistingReview,
  );

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ReconfigurationEffectResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ReconfigurationEffectResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  ReconfigurationEffectResponse call({
    String previousStrategy,
    bool strategyChanged,
    int previousMentorsPerMentee,
    bool mentorsPerMenteeReduced,
    bool otherCoursesDisabled,
    bool requiresExistingReview,
  });
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfReconfigurationEffectResponse.copyWith(...)` or call `instanceOfReconfigurationEffectResponse.copyWith.fieldName(value)` for a single field.
class _$ReconfigurationEffectResponseCWProxyImpl
    implements _$ReconfigurationEffectResponseCWProxy {
  const _$ReconfigurationEffectResponseCWProxyImpl(this._value);

  final ReconfigurationEffectResponse _value;

  @override
  ReconfigurationEffectResponse previousStrategy(String previousStrategy) =>
      call(previousStrategy: previousStrategy);

  @override
  ReconfigurationEffectResponse strategyChanged(bool strategyChanged) =>
      call(strategyChanged: strategyChanged);

  @override
  ReconfigurationEffectResponse previousMentorsPerMentee(
    int previousMentorsPerMentee,
  ) => call(previousMentorsPerMentee: previousMentorsPerMentee);

  @override
  ReconfigurationEffectResponse mentorsPerMenteeReduced(
    bool mentorsPerMenteeReduced,
  ) => call(mentorsPerMenteeReduced: mentorsPerMenteeReduced);

  @override
  ReconfigurationEffectResponse otherCoursesDisabled(
    bool otherCoursesDisabled,
  ) => call(otherCoursesDisabled: otherCoursesDisabled);

  @override
  ReconfigurationEffectResponse requiresExistingReview(
    bool requiresExistingReview,
  ) => call(requiresExistingReview: requiresExistingReview);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ReconfigurationEffectResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ReconfigurationEffectResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  ReconfigurationEffectResponse call({
    Object? previousStrategy = const $CopyWithPlaceholder(),
    Object? strategyChanged = const $CopyWithPlaceholder(),
    Object? previousMentorsPerMentee = const $CopyWithPlaceholder(),
    Object? mentorsPerMenteeReduced = const $CopyWithPlaceholder(),
    Object? otherCoursesDisabled = const $CopyWithPlaceholder(),
    Object? requiresExistingReview = const $CopyWithPlaceholder(),
  }) {
    return ReconfigurationEffectResponse(
      previousStrategy:
          previousStrategy == const $CopyWithPlaceholder() ||
              previousStrategy == null
          ? _value.previousStrategy
          // ignore: cast_nullable_to_non_nullable
          : previousStrategy as String,
      strategyChanged:
          strategyChanged == const $CopyWithPlaceholder() ||
              strategyChanged == null
          ? _value.strategyChanged
          // ignore: cast_nullable_to_non_nullable
          : strategyChanged as bool,
      previousMentorsPerMentee:
          previousMentorsPerMentee == const $CopyWithPlaceholder() ||
              previousMentorsPerMentee == null
          ? _value.previousMentorsPerMentee
          // ignore: cast_nullable_to_non_nullable
          : previousMentorsPerMentee as int,
      mentorsPerMenteeReduced:
          mentorsPerMenteeReduced == const $CopyWithPlaceholder() ||
              mentorsPerMenteeReduced == null
          ? _value.mentorsPerMenteeReduced
          // ignore: cast_nullable_to_non_nullable
          : mentorsPerMenteeReduced as bool,
      otherCoursesDisabled:
          otherCoursesDisabled == const $CopyWithPlaceholder() ||
              otherCoursesDisabled == null
          ? _value.otherCoursesDisabled
          // ignore: cast_nullable_to_non_nullable
          : otherCoursesDisabled as bool,
      requiresExistingReview:
          requiresExistingReview == const $CopyWithPlaceholder() ||
              requiresExistingReview == null
          ? _value.requiresExistingReview
          // ignore: cast_nullable_to_non_nullable
          : requiresExistingReview as bool,
    );
  }
}

extension $ReconfigurationEffectResponseCopyWith
    on ReconfigurationEffectResponse {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfReconfigurationEffectResponse.copyWith(...)` or `instanceOfReconfigurationEffectResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ReconfigurationEffectResponseCWProxy get copyWith =>
      _$ReconfigurationEffectResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReconfigurationEffectResponse _$ReconfigurationEffectResponseFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('ReconfigurationEffectResponse', json, ($checkedConvert) {
  $checkKeys(
    json,
    requiredKeys: const [
      'previousStrategy',
      'strategyChanged',
      'previousMentorsPerMentee',
      'mentorsPerMenteeReduced',
      'otherCoursesDisabled',
      'requiresExistingReview',
    ],
  );
  final val = ReconfigurationEffectResponse(
    previousStrategy: $checkedConvert('previousStrategy', (v) => v as String),
    strategyChanged: $checkedConvert('strategyChanged', (v) => v as bool),
    previousMentorsPerMentee: $checkedConvert(
      'previousMentorsPerMentee',
      (v) => (v as num).toInt(),
    ),
    mentorsPerMenteeReduced: $checkedConvert(
      'mentorsPerMenteeReduced',
      (v) => v as bool,
    ),
    otherCoursesDisabled: $checkedConvert(
      'otherCoursesDisabled',
      (v) => v as bool,
    ),
    requiresExistingReview: $checkedConvert(
      'requiresExistingReview',
      (v) => v as bool,
    ),
  );
  return val;
});

Map<String, dynamic> _$ReconfigurationEffectResponseToJson(
  ReconfigurationEffectResponse instance,
) => <String, dynamic>{
  'previousStrategy': instance.previousStrategy,
  'strategyChanged': instance.strategyChanged,
  'previousMentorsPerMentee': instance.previousMentorsPerMentee,
  'mentorsPerMenteeReduced': instance.mentorsPerMenteeReduced,
  'otherCoursesDisabled': instance.otherCoursesDisabled,
  'requiresExistingReview': instance.requiresExistingReview,
};
