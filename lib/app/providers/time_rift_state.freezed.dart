// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'time_rift_state.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$TimeRift {

 int get at; int get length;
/// Create a copy of TimeRift
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TimeRiftCopyWith<TimeRift> get copyWith => _$TimeRiftCopyWithImpl<TimeRift>(this as TimeRift, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is TimeRift&&(identical(other.at, at) || other.at == at)&&(identical(other.length, length) || other.length == length));
}


@override
int get hashCode => Object.hash(runtimeType,at,length);

@override
String toString() {
  return 'TimeRift(at: $at, length: $length)';
}


}

/// @nodoc
abstract mixin class $TimeRiftCopyWith<$Res>  {
  factory $TimeRiftCopyWith(TimeRift value, $Res Function(TimeRift) _then) = _$TimeRiftCopyWithImpl;
@useResult
$Res call({
 int at, int length
});




}
/// @nodoc
class _$TimeRiftCopyWithImpl<$Res>
    implements $TimeRiftCopyWith<$Res> {
  _$TimeRiftCopyWithImpl(this._self, this._then);

  final TimeRift _self;
  final $Res Function(TimeRift) _then;

/// Create a copy of TimeRift
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? at = null,Object? length = null,}) {
  return _then(_self.copyWith(
at: null == at ? _self.at : at // ignore: cast_nullable_to_non_nullable
as int,length: null == length ? _self.length : length // ignore: cast_nullable_to_non_nullable
as int,
  ));
}

}


/// Adds pattern-matching-related methods to [TimeRift].
extension TimeRiftPatterns on TimeRift {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _TimeRift value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _TimeRift() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _TimeRift value)  $default,){
final _that = this;
switch (_that) {
case _TimeRift():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _TimeRift value)?  $default,){
final _that = this;
switch (_that) {
case _TimeRift() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int at,  int length)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _TimeRift() when $default != null:
return $default(_that.at,_that.length);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int at,  int length)  $default,) {final _that = this;
switch (_that) {
case _TimeRift():
return $default(_that.at,_that.length);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int at,  int length)?  $default,) {final _that = this;
switch (_that) {
case _TimeRift() when $default != null:
return $default(_that.at,_that.length);case _:
  return null;

}
}

}

/// @nodoc


class _TimeRift extends TimeRift {
  const _TimeRift({required this.at, this.length = 0}): super._();
  

@override final  int at;
@override@JsonKey() final  int length;

/// Create a copy of TimeRift
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$TimeRiftCopyWith<_TimeRift> get copyWith => __$TimeRiftCopyWithImpl<_TimeRift>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _TimeRift&&(identical(other.at, at) || other.at == at)&&(identical(other.length, length) || other.length == length));
}


@override
int get hashCode => Object.hash(runtimeType,at,length);

@override
String toString() {
  return 'TimeRift(at: $at, length: $length)';
}


}

/// @nodoc
abstract mixin class _$TimeRiftCopyWith<$Res> implements $TimeRiftCopyWith<$Res> {
  factory _$TimeRiftCopyWith(_TimeRift value, $Res Function(_TimeRift) _then) = __$TimeRiftCopyWithImpl;
@override @useResult
$Res call({
 int at, int length
});




}
/// @nodoc
class __$TimeRiftCopyWithImpl<$Res>
    implements _$TimeRiftCopyWith<$Res> {
  __$TimeRiftCopyWithImpl(this._self, this._then);

  final _TimeRift _self;
  final $Res Function(_TimeRift) _then;

/// Create a copy of TimeRift
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? at = null,Object? length = null,}) {
  return _then(_TimeRift(
at: null == at ? _self.at : at // ignore: cast_nullable_to_non_nullable
as int,length: null == length ? _self.length : length // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

// dart format on
