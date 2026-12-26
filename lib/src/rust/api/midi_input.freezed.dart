// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'midi_input.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$UiMidiController {

 String get name; bool get enabled; bool get connected;
/// Create a copy of UiMidiController
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiMidiControllerCopyWith<UiMidiController> get copyWith => _$UiMidiControllerCopyWithImpl<UiMidiController>(this as UiMidiController, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiMidiController&&(identical(other.name, name) || other.name == name)&&(identical(other.enabled, enabled) || other.enabled == enabled)&&(identical(other.connected, connected) || other.connected == connected));
}


@override
int get hashCode => Object.hash(runtimeType,name,enabled,connected);

@override
String toString() {
  return 'UiMidiController(name: $name, enabled: $enabled, connected: $connected)';
}


}

/// @nodoc
abstract mixin class $UiMidiControllerCopyWith<$Res>  {
  factory $UiMidiControllerCopyWith(UiMidiController value, $Res Function(UiMidiController) _then) = _$UiMidiControllerCopyWithImpl;
@useResult
$Res call({
 String name, bool enabled, bool connected
});




}
/// @nodoc
class _$UiMidiControllerCopyWithImpl<$Res>
    implements $UiMidiControllerCopyWith<$Res> {
  _$UiMidiControllerCopyWithImpl(this._self, this._then);

  final UiMidiController _self;
  final $Res Function(UiMidiController) _then;

/// Create a copy of UiMidiController
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? name = null,Object? enabled = null,Object? connected = null,}) {
  return _then(_self.copyWith(
name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,enabled: null == enabled ? _self.enabled : enabled // ignore: cast_nullable_to_non_nullable
as bool,connected: null == connected ? _self.connected : connected // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}

}


/// Adds pattern-matching-related methods to [UiMidiController].
extension UiMidiControllerPatterns on UiMidiController {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiMidiController value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiMidiController() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiMidiController value)  $default,){
final _that = this;
switch (_that) {
case _UiMidiController():
return $default(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiMidiController value)?  $default,){
final _that = this;
switch (_that) {
case _UiMidiController() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String name,  bool enabled,  bool connected)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiMidiController() when $default != null:
return $default(_that.name,_that.enabled,_that.connected);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String name,  bool enabled,  bool connected)  $default,) {final _that = this;
switch (_that) {
case _UiMidiController():
return $default(_that.name,_that.enabled,_that.connected);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String name,  bool enabled,  bool connected)?  $default,) {final _that = this;
switch (_that) {
case _UiMidiController() when $default != null:
return $default(_that.name,_that.enabled,_that.connected);case _:
  return null;

}
}

}

/// @nodoc


class _UiMidiController implements UiMidiController {
  const _UiMidiController({required this.name, required this.enabled, required this.connected});
  

@override final  String name;
@override final  bool enabled;
@override final  bool connected;

/// Create a copy of UiMidiController
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiMidiControllerCopyWith<_UiMidiController> get copyWith => __$UiMidiControllerCopyWithImpl<_UiMidiController>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiMidiController&&(identical(other.name, name) || other.name == name)&&(identical(other.enabled, enabled) || other.enabled == enabled)&&(identical(other.connected, connected) || other.connected == connected));
}


@override
int get hashCode => Object.hash(runtimeType,name,enabled,connected);

@override
String toString() {
  return 'UiMidiController(name: $name, enabled: $enabled, connected: $connected)';
}


}

/// @nodoc
abstract mixin class _$UiMidiControllerCopyWith<$Res> implements $UiMidiControllerCopyWith<$Res> {
  factory _$UiMidiControllerCopyWith(_UiMidiController value, $Res Function(_UiMidiController) _then) = __$UiMidiControllerCopyWithImpl;
@override @useResult
$Res call({
 String name, bool enabled, bool connected
});




}
/// @nodoc
class __$UiMidiControllerCopyWithImpl<$Res>
    implements _$UiMidiControllerCopyWith<$Res> {
  __$UiMidiControllerCopyWithImpl(this._self, this._then);

  final _UiMidiController _self;
  final $Res Function(_UiMidiController) _then;

/// Create a copy of UiMidiController
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? name = null,Object? enabled = null,Object? connected = null,}) {
  return _then(_UiMidiController(
name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,enabled: null == enabled ? _self.enabled : enabled // ignore: cast_nullable_to_non_nullable
as bool,connected: null == connected ? _self.connected : connected // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

// dart format on
