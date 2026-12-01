// GENERATED CODE - DO NOT MODIFY BY HAND

// ignore_for_file: unnecessary_cast

part of 'pairing_list_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$PairingListResponseCWProxy {
  PairingListResponse pairings(List<PairingSummaryResponse> pairings);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `PairingListResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// PairingListResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  PairingListResponse call({List<PairingSummaryResponse> pairings});
}

/// Callable proxy for `copyWith` functionality.
/// Use as `instanceOfPairingListResponse.copyWith(...)` or call `instanceOfPairingListResponse.copyWith.fieldName(value)` for a single field.
class _$PairingListResponseCWProxyImpl implements _$PairingListResponseCWProxy {
  const _$PairingListResponseCWProxyImpl(this._value);

  final PairingListResponse _value;

  @override
  PairingListResponse pairings(List<PairingSummaryResponse> pairings) =>
      call(pairings: pairings);

  /// Creates a new instance with the provided field values.
  /// Omitted fields keep their values; explicit `null` clears nullable fields.
  /// The public API rejects `null` for non-nullable fields. To update a single field use `PairingListResponse(...).copyWith.fieldName(value)`.
  ///
  /// Example:
  /// ```dart
  /// PairingListResponse(...).copyWith(id: 12, name: "My name")
  /// ```
  @override
  PairingListResponse call({Object? pairings = const $CopyWithPlaceholder()}) {
    return PairingListResponse(
      pairings: pairings == const $CopyWithPlaceholder() || pairings == null
          ? _value.pairings
          // ignore: cast_nullable_to_non_nullable
          : pairings as List<PairingSummaryResponse>,
    );
  }
}

extension $PairingListResponseCopyWith on PairingListResponse {
  /// Returns a callable class used to build a new instance with modified fields.
  /// Example: `instanceOfPairingListResponse.copyWith(...)` or `instanceOfPairingListResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$PairingListResponseCWProxy get copyWith =>
      _$PairingListResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PairingListResponse _$PairingListResponseFromJson(Map<String, dynamic> json) =>
    $checkedCreate('PairingListResponse', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['pairings']);
      final val = PairingListResponse(
        pairings: $checkedConvert(
          'pairings',
          (v) => (v as List<dynamic>)
              .map(
                (e) =>
                    PairingSummaryResponse.fromJson(e as Map<String, dynamic>),
              )
              .toList(),
        ),
      );
      return val;
    });

Map<String, dynamic> _$PairingListResponseToJson(
  PairingListResponse instance,
) => <String, dynamic>{
  'pairings': instance.pairings.map((e) => e.toJson()).toList(),
};
