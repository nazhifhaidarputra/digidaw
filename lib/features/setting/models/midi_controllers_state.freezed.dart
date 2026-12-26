// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'midi_controllers_state.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$MidiControllersState {

/// Controllers plugged in now.
 IList<UiMidiController> get controllers;/// Names of the controllers turned off, plugged in or not.
 ISet<String> get disabledNames;
/// Create a copy of MidiControllersState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$MidiControllersStateCopyWith<MidiControllersState> get copyWith => _$MidiControllersStateCopyWithImpl<MidiControllersState>(this as MidiControllersState, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is MidiControllersState&&const DeepCollectionEquality().equals(other.controllers, controllers)&&const DeepCollectionEquality().equals(other.disabledNames, disabledNames));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(controllers),const DeepCollectionEquality().hash(disabledNames));

@override
String toString() {
  return 'MidiControllersState(controllers: $controllers, disabledNames: $disabledNames)';
}


}

/// @nodoc
abstract mixin class $MidiControllersStateCopyWith<$Res>  {
  factory $MidiControllersStateCopyWith(MidiControllersState value, $Res Function(MidiControllersState) _then) = _$MidiControllersStateCopyWithImpl;
@useResult
$Res call({
 IList<UiMidiController> controllers, ISet<String> disabledNames
});




}
/// @nodoc
class _$MidiControllersStateCopyWithImpl<$Res>
    implements $MidiControllersStateCopyWith<$Res> {
  _$MidiControllersStateCopyWithImpl(this._self, this._then);

  final MidiControllersState _self;
  final $Res Function(MidiControllersState) _then;

/// Create a copy of MidiControllersState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? controllers = null,Object? disabledNames = null,}) {
  return _then(_self.copyWith(
controllers: null == controllers ? _self.controllers : controllers // ignore: cast_nullable_to_non_nullable
as IList<UiMidiController>,disabledNames: null == disabledNames ? _self.disabledNames : disabledNames // ignore: cast_nullable_to_non_nullable
as ISet<String>,
  ));
}

}


/// Adds pattern-matching-related methods to [MidiControllersState].
extension MidiControllersStatePatterns on MidiControllersState {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _MidiControllersState value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _MidiControllersState() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _MidiControllersState value)  $default,){
final _that = this;
switch (_that) {
case _MidiControllersState():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _MidiControllersState value)?  $default,){
final _that = this;
switch (_that) {
case _MidiControllersState() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( IList<UiMidiController> controllers,  ISet<String> disabledNames)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _MidiControllersState() when $default != null:
return $default(_that.controllers,_that.disabledNames);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( IList<UiMidiController> controllers,  ISet<String> disabledNames)  $default,) {final _that = this;
switch (_that) {
case _MidiControllersState():
return $default(_that.controllers,_that.disabledNames);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( IList<UiMidiController> controllers,  ISet<String> disabledNames)?  $default,) {final _that = this;
switch (_that) {
case _MidiControllersState() when $default != null:
return $default(_that.controllers,_that.disabledNames);case _:
  return null;

}
}

}

/// @nodoc


class _MidiControllersState implements MidiControllersState {
  const _MidiControllersState({this.controllers = const IListConst<UiMidiController>([]), this.disabledNames = const ISetConst<String>({})});
  

/// Controllers plugged in now.
@override@JsonKey() final  IList<UiMidiController> controllers;
/// Names of the controllers turned off, plugged in or not.
@override@JsonKey() final  ISet<String> disabledNames;

/// Create a copy of MidiControllersState
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$MidiControllersStateCopyWith<_MidiControllersState> get copyWith => __$MidiControllersStateCopyWithImpl<_MidiControllersState>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _MidiControllersState&&const DeepCollectionEquality().equals(other.controllers, controllers)&&const DeepCollectionEquality().equals(other.disabledNames, disabledNames));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(controllers),const DeepCollectionEquality().hash(disabledNames));

@override
String toString() {
  return 'MidiControllersState(controllers: $controllers, disabledNames: $disabledNames)';
}


}

/// @nodoc
abstract mixin class _$MidiControllersStateCopyWith<$Res> implements $MidiControllersStateCopyWith<$Res> {
  factory _$MidiControllersStateCopyWith(_MidiControllersState value, $Res Function(_MidiControllersState) _then) = __$MidiControllersStateCopyWithImpl;
@override @useResult
$Res call({
 IList<UiMidiController> controllers, ISet<String> disabledNames
});




}
/// @nodoc
class __$MidiControllersStateCopyWithImpl<$Res>
    implements _$MidiControllersStateCopyWith<$Res> {
  __$MidiControllersStateCopyWithImpl(this._self, this._then);

  final _MidiControllersState _self;
  final $Res Function(_MidiControllersState) _then;

/// Create a copy of MidiControllersState
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? controllers = null,Object? disabledNames = null,}) {
  return _then(_MidiControllersState(
controllers: null == controllers ? _self.controllers : controllers // ignore: cast_nullable_to_non_nullable
as IList<UiMidiController>,disabledNames: null == disabledNames ? _self.disabledNames : disabledNames // ignore: cast_nullable_to_non_nullable
as ISet<String>,
  ));
}


}

// dart format on
