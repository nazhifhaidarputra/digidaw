// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'track_group_state.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$TrackGroupViewState {

/// Groups folded to their title row.
 ISet<int> get collapsedIds;/// The group whose title row was last clicked.
 int? get selectedId;
/// Create a copy of TrackGroupViewState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TrackGroupViewStateCopyWith<TrackGroupViewState> get copyWith => _$TrackGroupViewStateCopyWithImpl<TrackGroupViewState>(this as TrackGroupViewState, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is TrackGroupViewState&&const DeepCollectionEquality().equals(other.collapsedIds, collapsedIds)&&(identical(other.selectedId, selectedId) || other.selectedId == selectedId));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(collapsedIds),selectedId);

@override
String toString() {
  return 'TrackGroupViewState(collapsedIds: $collapsedIds, selectedId: $selectedId)';
}


}

/// @nodoc
abstract mixin class $TrackGroupViewStateCopyWith<$Res>  {
  factory $TrackGroupViewStateCopyWith(TrackGroupViewState value, $Res Function(TrackGroupViewState) _then) = _$TrackGroupViewStateCopyWithImpl;
@useResult
$Res call({
 ISet<int> collapsedIds, int? selectedId
});




}
/// @nodoc
class _$TrackGroupViewStateCopyWithImpl<$Res>
    implements $TrackGroupViewStateCopyWith<$Res> {
  _$TrackGroupViewStateCopyWithImpl(this._self, this._then);

  final TrackGroupViewState _self;
  final $Res Function(TrackGroupViewState) _then;

/// Create a copy of TrackGroupViewState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? collapsedIds = null,Object? selectedId = freezed,}) {
  return _then(_self.copyWith(
collapsedIds: null == collapsedIds ? _self.collapsedIds : collapsedIds // ignore: cast_nullable_to_non_nullable
as ISet<int>,selectedId: freezed == selectedId ? _self.selectedId : selectedId // ignore: cast_nullable_to_non_nullable
as int?,
  ));
}

}


/// Adds pattern-matching-related methods to [TrackGroupViewState].
extension TrackGroupViewStatePatterns on TrackGroupViewState {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _TrackGroupViewState value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _TrackGroupViewState() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _TrackGroupViewState value)  $default,){
final _that = this;
switch (_that) {
case _TrackGroupViewState():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _TrackGroupViewState value)?  $default,){
final _that = this;
switch (_that) {
case _TrackGroupViewState() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( ISet<int> collapsedIds,  int? selectedId)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _TrackGroupViewState() when $default != null:
return $default(_that.collapsedIds,_that.selectedId);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( ISet<int> collapsedIds,  int? selectedId)  $default,) {final _that = this;
switch (_that) {
case _TrackGroupViewState():
return $default(_that.collapsedIds,_that.selectedId);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( ISet<int> collapsedIds,  int? selectedId)?  $default,) {final _that = this;
switch (_that) {
case _TrackGroupViewState() when $default != null:
return $default(_that.collapsedIds,_that.selectedId);case _:
  return null;

}
}

}

/// @nodoc


class _TrackGroupViewState implements TrackGroupViewState {
  const _TrackGroupViewState({this.collapsedIds = const ISetConst<int>({}), this.selectedId});
  

/// Groups folded to their title row.
@override@JsonKey() final  ISet<int> collapsedIds;
/// The group whose title row was last clicked.
@override final  int? selectedId;

/// Create a copy of TrackGroupViewState
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$TrackGroupViewStateCopyWith<_TrackGroupViewState> get copyWith => __$TrackGroupViewStateCopyWithImpl<_TrackGroupViewState>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _TrackGroupViewState&&const DeepCollectionEquality().equals(other.collapsedIds, collapsedIds)&&(identical(other.selectedId, selectedId) || other.selectedId == selectedId));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(collapsedIds),selectedId);

@override
String toString() {
  return 'TrackGroupViewState(collapsedIds: $collapsedIds, selectedId: $selectedId)';
}


}

/// @nodoc
abstract mixin class _$TrackGroupViewStateCopyWith<$Res> implements $TrackGroupViewStateCopyWith<$Res> {
  factory _$TrackGroupViewStateCopyWith(_TrackGroupViewState value, $Res Function(_TrackGroupViewState) _then) = __$TrackGroupViewStateCopyWithImpl;
@override @useResult
$Res call({
 ISet<int> collapsedIds, int? selectedId
});




}
/// @nodoc
class __$TrackGroupViewStateCopyWithImpl<$Res>
    implements _$TrackGroupViewStateCopyWith<$Res> {
  __$TrackGroupViewStateCopyWithImpl(this._self, this._then);

  final _TrackGroupViewState _self;
  final $Res Function(_TrackGroupViewState) _then;

/// Create a copy of TrackGroupViewState
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? collapsedIds = null,Object? selectedId = freezed,}) {
  return _then(_TrackGroupViewState(
collapsedIds: null == collapsedIds ? _self.collapsedIds : collapsedIds // ignore: cast_nullable_to_non_nullable
as ISet<int>,selectedId: freezed == selectedId ? _self.selectedId : selectedId // ignore: cast_nullable_to_non_nullable
as int?,
  ));
}


}

// dart format on
