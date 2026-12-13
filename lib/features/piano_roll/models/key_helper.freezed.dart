// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'key_helper.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$KeyHelper {

/// The base key and scale, with the pitch classes Rust computed for them.
 UiKeyHelper get helper;/// Whether the piano roll shades the rows of the scale's notes.
 bool get visible;
/// Create a copy of KeyHelper
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$KeyHelperCopyWith<KeyHelper> get copyWith => _$KeyHelperCopyWithImpl<KeyHelper>(this as KeyHelper, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is KeyHelper&&(identical(other.helper, helper) || other.helper == helper)&&(identical(other.visible, visible) || other.visible == visible));
}


@override
int get hashCode => Object.hash(runtimeType,helper,visible);

@override
String toString() {
  return 'KeyHelper(helper: $helper, visible: $visible)';
}


}

/// @nodoc
abstract mixin class $KeyHelperCopyWith<$Res>  {
  factory $KeyHelperCopyWith(KeyHelper value, $Res Function(KeyHelper) _then) = _$KeyHelperCopyWithImpl;
@useResult
$Res call({
 UiKeyHelper helper, bool visible
});


$UiKeyHelperCopyWith<$Res> get helper;

}
/// @nodoc
class _$KeyHelperCopyWithImpl<$Res>
    implements $KeyHelperCopyWith<$Res> {
  _$KeyHelperCopyWithImpl(this._self, this._then);

  final KeyHelper _self;
  final $Res Function(KeyHelper) _then;

/// Create a copy of KeyHelper
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? helper = null,Object? visible = null,}) {
  return _then(_self.copyWith(
helper: null == helper ? _self.helper : helper // ignore: cast_nullable_to_non_nullable
as UiKeyHelper,visible: null == visible ? _self.visible : visible // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}
/// Create a copy of KeyHelper
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$UiKeyHelperCopyWith<$Res> get helper {
  
  return $UiKeyHelperCopyWith<$Res>(_self.helper, (value) {
    return _then(_self.copyWith(helper: value));
  });
}
}


/// Adds pattern-matching-related methods to [KeyHelper].
extension KeyHelperPatterns on KeyHelper {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _KeyHelper value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _KeyHelper() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _KeyHelper value)  $default,){
final _that = this;
switch (_that) {
case _KeyHelper():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _KeyHelper value)?  $default,){
final _that = this;
switch (_that) {
case _KeyHelper() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( UiKeyHelper helper,  bool visible)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _KeyHelper() when $default != null:
return $default(_that.helper,_that.visible);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( UiKeyHelper helper,  bool visible)  $default,) {final _that = this;
switch (_that) {
case _KeyHelper():
return $default(_that.helper,_that.visible);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( UiKeyHelper helper,  bool visible)?  $default,) {final _that = this;
switch (_that) {
case _KeyHelper() when $default != null:
return $default(_that.helper,_that.visible);case _:
  return null;

}
}

}

/// @nodoc


class _KeyHelper extends KeyHelper {
  const _KeyHelper({required this.helper, this.visible = true}): super._();
  

/// The base key and scale, with the pitch classes Rust computed for them.
@override final  UiKeyHelper helper;
/// Whether the piano roll shades the rows of the scale's notes.
@override@JsonKey() final  bool visible;

/// Create a copy of KeyHelper
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$KeyHelperCopyWith<_KeyHelper> get copyWith => __$KeyHelperCopyWithImpl<_KeyHelper>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _KeyHelper&&(identical(other.helper, helper) || other.helper == helper)&&(identical(other.visible, visible) || other.visible == visible));
}


@override
int get hashCode => Object.hash(runtimeType,helper,visible);

@override
String toString() {
  return 'KeyHelper(helper: $helper, visible: $visible)';
}


}

/// @nodoc
abstract mixin class _$KeyHelperCopyWith<$Res> implements $KeyHelperCopyWith<$Res> {
  factory _$KeyHelperCopyWith(_KeyHelper value, $Res Function(_KeyHelper) _then) = __$KeyHelperCopyWithImpl;
@override @useResult
$Res call({
 UiKeyHelper helper, bool visible
});


@override $UiKeyHelperCopyWith<$Res> get helper;

}
/// @nodoc
class __$KeyHelperCopyWithImpl<$Res>
    implements _$KeyHelperCopyWith<$Res> {
  __$KeyHelperCopyWithImpl(this._self, this._then);

  final _KeyHelper _self;
  final $Res Function(_KeyHelper) _then;

/// Create a copy of KeyHelper
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? helper = null,Object? visible = null,}) {
  return _then(_KeyHelper(
helper: null == helper ? _self.helper : helper // ignore: cast_nullable_to_non_nullable
as UiKeyHelper,visible: null == visible ? _self.visible : visible // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}

/// Create a copy of KeyHelper
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$UiKeyHelperCopyWith<$Res> get helper {
  
  return $UiKeyHelperCopyWith<$Res>(_self.helper, (value) {
    return _then(_self.copyWith(helper: value));
  });
}
}

// dart format on
