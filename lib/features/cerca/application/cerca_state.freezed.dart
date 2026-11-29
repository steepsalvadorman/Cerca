// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'cerca_state.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$CercaState {

 Set<String> get techCategories; int get coverageKm; Set<String> get techDistricts; Set<String> get availableDays; SortBy get sortBy; int get rating; int get selectedTechId;
/// Create a copy of CercaState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CercaStateCopyWith<CercaState> get copyWith => _$CercaStateCopyWithImpl<CercaState>(this as CercaState, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CercaState&&const DeepCollectionEquality().equals(other.techCategories, techCategories)&&(identical(other.coverageKm, coverageKm) || other.coverageKm == coverageKm)&&const DeepCollectionEquality().equals(other.techDistricts, techDistricts)&&const DeepCollectionEquality().equals(other.availableDays, availableDays)&&(identical(other.sortBy, sortBy) || other.sortBy == sortBy)&&(identical(other.rating, rating) || other.rating == rating)&&(identical(other.selectedTechId, selectedTechId) || other.selectedTechId == selectedTechId));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(techCategories),coverageKm,const DeepCollectionEquality().hash(techDistricts),const DeepCollectionEquality().hash(availableDays),sortBy,rating,selectedTechId);

@override
String toString() {
  return 'CercaState(techCategories: $techCategories, coverageKm: $coverageKm, techDistricts: $techDistricts, availableDays: $availableDays, sortBy: $sortBy, rating: $rating, selectedTechId: $selectedTechId)';
}


}

/// @nodoc
abstract mixin class $CercaStateCopyWith<$Res>  {
  factory $CercaStateCopyWith(CercaState value, $Res Function(CercaState) _then) = _$CercaStateCopyWithImpl;
@useResult
$Res call({
 Set<String> techCategories, int coverageKm, Set<String> techDistricts, Set<String> availableDays, SortBy sortBy, int rating, int selectedTechId
});




}
/// @nodoc
class _$CercaStateCopyWithImpl<$Res>
    implements $CercaStateCopyWith<$Res> {
  _$CercaStateCopyWithImpl(this._self, this._then);

  final CercaState _self;
  final $Res Function(CercaState) _then;

/// Create a copy of CercaState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? techCategories = null,Object? coverageKm = null,Object? techDistricts = null,Object? availableDays = null,Object? sortBy = null,Object? rating = null,Object? selectedTechId = null,}) {
  return _then(_self.copyWith(
techCategories: null == techCategories ? _self.techCategories : techCategories // ignore: cast_nullable_to_non_nullable
as Set<String>,coverageKm: null == coverageKm ? _self.coverageKm : coverageKm // ignore: cast_nullable_to_non_nullable
as int,techDistricts: null == techDistricts ? _self.techDistricts : techDistricts // ignore: cast_nullable_to_non_nullable
as Set<String>,availableDays: null == availableDays ? _self.availableDays : availableDays // ignore: cast_nullable_to_non_nullable
as Set<String>,sortBy: null == sortBy ? _self.sortBy : sortBy // ignore: cast_nullable_to_non_nullable
as SortBy,rating: null == rating ? _self.rating : rating // ignore: cast_nullable_to_non_nullable
as int,selectedTechId: null == selectedTechId ? _self.selectedTechId : selectedTechId // ignore: cast_nullable_to_non_nullable
as int,
  ));
}

}


/// Adds pattern-matching-related methods to [CercaState].
extension CercaStatePatterns on CercaState {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _CercaState value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _CercaState() when $default != null:
return $default(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _CercaState value)  $default,){
final _that = this;
switch (_that) {
case _CercaState():
return $default(_that);case _:
  throw StateError('Unexpected subclass');

}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _CercaState value)?  $default,){
final _that = this;
switch (_that) {
case _CercaState() when $default != null:
return $default(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( Set<String> techCategories,  int coverageKm,  Set<String> techDistricts,  Set<String> availableDays,  SortBy sortBy,  int rating,  int selectedTechId)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _CercaState() when $default != null:
return $default(_that.techCategories,_that.coverageKm,_that.techDistricts,_that.availableDays,_that.sortBy,_that.rating,_that.selectedTechId);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( Set<String> techCategories,  int coverageKm,  Set<String> techDistricts,  Set<String> availableDays,  SortBy sortBy,  int rating,  int selectedTechId)  $default,) {final _that = this;
switch (_that) {
case _CercaState():
return $default(_that.techCategories,_that.coverageKm,_that.techDistricts,_that.availableDays,_that.sortBy,_that.rating,_that.selectedTechId);case _:
  throw StateError('Unexpected subclass');

}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( Set<String> techCategories,  int coverageKm,  Set<String> techDistricts,  Set<String> availableDays,  SortBy sortBy,  int rating,  int selectedTechId)?  $default,) {final _that = this;
switch (_that) {
case _CercaState() when $default != null:
return $default(_that.techCategories,_that.coverageKm,_that.techDistricts,_that.availableDays,_that.sortBy,_that.rating,_that.selectedTechId);case _:
  return null;

}
}

}

/// @nodoc


class _CercaState implements CercaState {
  const _CercaState({final  Set<String> techCategories = const {'gasfiteria', 'electrodomesticos'}, this.coverageKm = 8, final  Set<String> techDistricts = const <String>{}, final  Set<String> availableDays = const {'lun', 'mar', 'mie', 'jue', 'vie'}, this.sortBy = SortBy.price, this.rating = 0, this.selectedTechId = 1}): _techCategories = techCategories,_techDistricts = techDistricts,_availableDays = availableDays;
  

 final  Set<String> _techCategories;
@override@JsonKey() Set<String> get techCategories {
  if (_techCategories is EqualUnmodifiableSetView) return _techCategories;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableSetView(_techCategories);
}

@override@JsonKey() final  int coverageKm;
 final  Set<String> _techDistricts;
@override@JsonKey() Set<String> get techDistricts {
  if (_techDistricts is EqualUnmodifiableSetView) return _techDistricts;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableSetView(_techDistricts);
}

 final  Set<String> _availableDays;
@override@JsonKey() Set<String> get availableDays {
  if (_availableDays is EqualUnmodifiableSetView) return _availableDays;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableSetView(_availableDays);
}

@override@JsonKey() final  SortBy sortBy;
@override@JsonKey() final  int rating;
@override@JsonKey() final  int selectedTechId;

/// Create a copy of CercaState
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$CercaStateCopyWith<_CercaState> get copyWith => __$CercaStateCopyWithImpl<_CercaState>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _CercaState&&const DeepCollectionEquality().equals(other._techCategories, _techCategories)&&(identical(other.coverageKm, coverageKm) || other.coverageKm == coverageKm)&&const DeepCollectionEquality().equals(other._techDistricts, _techDistricts)&&const DeepCollectionEquality().equals(other._availableDays, _availableDays)&&(identical(other.sortBy, sortBy) || other.sortBy == sortBy)&&(identical(other.rating, rating) || other.rating == rating)&&(identical(other.selectedTechId, selectedTechId) || other.selectedTechId == selectedTechId));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(_techCategories),coverageKm,const DeepCollectionEquality().hash(_techDistricts),const DeepCollectionEquality().hash(_availableDays),sortBy,rating,selectedTechId);

@override
String toString() {
  return 'CercaState(techCategories: $techCategories, coverageKm: $coverageKm, techDistricts: $techDistricts, availableDays: $availableDays, sortBy: $sortBy, rating: $rating, selectedTechId: $selectedTechId)';
}


}

/// @nodoc
abstract mixin class _$CercaStateCopyWith<$Res> implements $CercaStateCopyWith<$Res> {
  factory _$CercaStateCopyWith(_CercaState value, $Res Function(_CercaState) _then) = __$CercaStateCopyWithImpl;
@override @useResult
$Res call({
 Set<String> techCategories, int coverageKm, Set<String> techDistricts, Set<String> availableDays, SortBy sortBy, int rating, int selectedTechId
});




}
/// @nodoc
class __$CercaStateCopyWithImpl<$Res>
    implements _$CercaStateCopyWith<$Res> {
  __$CercaStateCopyWithImpl(this._self, this._then);

  final _CercaState _self;
  final $Res Function(_CercaState) _then;

/// Create a copy of CercaState
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? techCategories = null,Object? coverageKm = null,Object? techDistricts = null,Object? availableDays = null,Object? sortBy = null,Object? rating = null,Object? selectedTechId = null,}) {
  return _then(_CercaState(
techCategories: null == techCategories ? _self._techCategories : techCategories // ignore: cast_nullable_to_non_nullable
as Set<String>,coverageKm: null == coverageKm ? _self.coverageKm : coverageKm // ignore: cast_nullable_to_non_nullable
as int,techDistricts: null == techDistricts ? _self._techDistricts : techDistricts // ignore: cast_nullable_to_non_nullable
as Set<String>,availableDays: null == availableDays ? _self._availableDays : availableDays // ignore: cast_nullable_to_non_nullable
as Set<String>,sortBy: null == sortBy ? _self.sortBy : sortBy // ignore: cast_nullable_to_non_nullable
as SortBy,rating: null == rating ? _self.rating : rating // ignore: cast_nullable_to_non_nullable
as int,selectedTechId: null == selectedTechId ? _self.selectedTechId : selectedTechId // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

// dart format on
