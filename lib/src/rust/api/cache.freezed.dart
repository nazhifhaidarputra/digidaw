// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'cache.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$UiCacheUsage {

 int get totalBytes; int get clearableBytes;
/// Create a copy of UiCacheUsage
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiCacheUsageCopyWith<UiCacheUsage> get copyWith => _$UiCacheUsageCopyWithImpl<UiCacheUsage>(this as UiCacheUsage, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiCacheUsage&&(identical(other.totalBytes, totalBytes) || other.totalBytes == totalBytes)&&(identical(other.clearableBytes, clearableBytes) || other.clearableBytes == clearableBytes));
}


@override
int get hashCode => Object.hash(runtimeType,totalBytes,clearableBytes);

@override
String toString() {
  return 'UiCacheUsage(totalBytes: $totalBytes, clearableBytes: $clearableBytes)';
}


}

/// @nodoc
abstract mixin class $UiCacheUsageCopyWith<$Res>  {
  factory $UiCacheUsageCopyWith(UiCacheUsage value, $Res Function(UiCacheUsage) _then) = _$UiCacheUsageCopyWithImpl;
@useResult
$Res call({
 int totalBytes, int clearableBytes
});




}
/// @nodoc
class _$UiCacheUsageCopyWithImpl<$Res>
    implements $UiCacheUsageCopyWith<$Res> {
  _$UiCacheUsageCopyWithImpl(this._self, this._then);

  final UiCacheUsage _self;
  final $Res Function(UiCacheUsage) _then;

/// Create a copy of UiCacheUsage
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? totalBytes = null,Object? clearableBytes = null,}) {
  return _then(_self.copyWith(
totalBytes: null == totalBytes ? _self.totalBytes : totalBytes // ignore: cast_nullable_to_non_nullable
as int,clearableBytes: null == clearableBytes ? _self.clearableBytes : clearableBytes // ignore: cast_nullable_to_non_nullable
as int,
  ));
}

}


/// Adds pattern-matching-related methods to [UiCacheUsage].
extension UiCacheUsagePatterns on UiCacheUsage {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiCacheUsage value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiCacheUsage() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiCacheUsage value)  $default,){
final _that = this;
switch (_that) {
case _UiCacheUsage():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiCacheUsage value)?  $default,){
final _that = this;
switch (_that) {
case _UiCacheUsage() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int totalBytes,  int clearableBytes)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiCacheUsage() when $default != null:
return $default(_that.totalBytes,_that.clearableBytes);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int totalBytes,  int clearableBytes)  $default,) {final _that = this;
switch (_that) {
case _UiCacheUsage():
return $default(_that.totalBytes,_that.clearableBytes);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int totalBytes,  int clearableBytes)?  $default,) {final _that = this;
switch (_that) {
case _UiCacheUsage() when $default != null:
return $default(_that.totalBytes,_that.clearableBytes);case _:
  return null;

}
}

}

/// @nodoc


class _UiCacheUsage implements UiCacheUsage {
  const _UiCacheUsage({required this.totalBytes, required this.clearableBytes});
  

@override final  int totalBytes;
@override final  int clearableBytes;

/// Create a copy of UiCacheUsage
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiCacheUsageCopyWith<_UiCacheUsage> get copyWith => __$UiCacheUsageCopyWithImpl<_UiCacheUsage>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiCacheUsage&&(identical(other.totalBytes, totalBytes) || other.totalBytes == totalBytes)&&(identical(other.clearableBytes, clearableBytes) || other.clearableBytes == clearableBytes));
}


@override
int get hashCode => Object.hash(runtimeType,totalBytes,clearableBytes);

@override
String toString() {
  return 'UiCacheUsage(totalBytes: $totalBytes, clearableBytes: $clearableBytes)';
}


}

/// @nodoc
abstract mixin class _$UiCacheUsageCopyWith<$Res> implements $UiCacheUsageCopyWith<$Res> {
  factory _$UiCacheUsageCopyWith(_UiCacheUsage value, $Res Function(_UiCacheUsage) _then) = __$UiCacheUsageCopyWithImpl;
@override @useResult
$Res call({
 int totalBytes, int clearableBytes
});




}
/// @nodoc
class __$UiCacheUsageCopyWithImpl<$Res>
    implements _$UiCacheUsageCopyWith<$Res> {
  __$UiCacheUsageCopyWithImpl(this._self, this._then);

  final _UiCacheUsage _self;
  final $Res Function(_UiCacheUsage) _then;

/// Create a copy of UiCacheUsage
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? totalBytes = null,Object? clearableBytes = null,}) {
  return _then(_UiCacheUsage(
totalBytes: null == totalBytes ? _self.totalBytes : totalBytes // ignore: cast_nullable_to_non_nullable
as int,clearableBytes: null == clearableBytes ? _self.clearableBytes : clearableBytes // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

// dart format on
