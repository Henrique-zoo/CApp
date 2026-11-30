// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'participant_list_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ParticipantListResponseCWProxy {
  ParticipantListResponse participants(
    List<ParticipantSummaryResponse> participants,
  );

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ParticipantListResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ParticipantListResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  ParticipantListResponse call({List<ParticipantSummaryResponse> participants});
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfParticipantListResponse.copyWith(...)` or call `instanceOfParticipantListResponse.copyWith.fieldName(value)` for a single field.
class _$ParticipantListResponseCWProxyImpl
    implements _$ParticipantListResponseCWProxy {
  const _$ParticipantListResponseCWProxyImpl(this._value);

  final ParticipantListResponse _value;

  @override
  ParticipantListResponse participants(
    List<ParticipantSummaryResponse> participants,
  ) => call(participants: participants);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `ParticipantListResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// ParticipantListResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  ParticipantListResponse call({
    Object? participants = const $CopyWithPlaceholder(),
  }) {
    return ParticipantListResponse(
      participants:
          participants == const $CopyWithPlaceholder() || participants == null
          ? _value.participants
          // ignore: cast_nullable_to_non_nullable
          : participants as List<ParticipantSummaryResponse>,
    );
  }
}

extension $ParticipantListResponseCopyWith on ParticipantListResponse {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfParticipantListResponse.copyWith(...)` or `instanceOfParticipantListResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ParticipantListResponseCWProxy get copyWith =>
      _$ParticipantListResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ParticipantListResponse _$ParticipantListResponseFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('ParticipantListResponse', json, ($checkedConvert) {
  $checkKeys(json, requiredKeys: const ['participants']);
  final val = ParticipantListResponse(
    participants: $checkedConvert(
      'participants',
      (v) => (v as List<dynamic>)
          .map(
            (e) =>
                ParticipantSummaryResponse.fromJson(e as Map<String, dynamic>),
          )
          .toList(),
    ),
  );
  return val;
});

Map<String, dynamic> _$ParticipantListResponseToJson(
  ParticipantListResponse instance,
) => <String, dynamic>{
  'participants': instance.participants.map((e) => e.toJson()).toList(),
};
