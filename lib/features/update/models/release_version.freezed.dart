// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'release_version.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$ReleaseVersion {

 int get major; int get minor; int get patch;/// Dot-separated prerelease identifiers; empty for a final release.
 IList<String> get prerelease;
/// Create a copy of ReleaseVersion
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ReleaseVersionCopyWith<ReleaseVersion> get copyWith => _$ReleaseVersionCopyWithImpl<ReleaseVersion>(this as ReleaseVersion, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is ReleaseVersion&&(identical(other.major, major) || other.major == major)&&(identical(other.minor, minor) || other.minor == minor)&&(identical(other.patch, patch) || other.patch == patch)&&const DeepCollectionEquality().equals(other.prerelease, prerelease));
}


@override
int get hashCode => Object.hash(runtimeType,major,minor,patch,const DeepCollectionEquality().hash(prerelease));



}

/// @nodoc
abstract mixin class $ReleaseVersionCopyWith<$Res>  {
  factory $ReleaseVersionCopyWith(ReleaseVersion value, $Res Function(ReleaseVersion) _then) = _$ReleaseVersionCopyWithImpl;
@useResult
$Res call({
 int major, int minor, int patch, IList<String> prerelease
});




}
/// @nodoc
class _$ReleaseVersionCopyWithImpl<$Res>
    implements $ReleaseVersionCopyWith<$Res> {
  _$ReleaseVersionCopyWithImpl(this._self, this._then);

  final ReleaseVersion _self;
  final $Res Function(ReleaseVersion) _then;

/// Create a copy of ReleaseVersion
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? major = null,Object? minor = null,Object? patch = null,Object? prerelease = null,}) {
  return _then(_self.copyWith(
major: null == major ? _self.major : major // ignore: cast_nullable_to_non_nullable
as int,minor: null == minor ? _self.minor : minor // ignore: cast_nullable_to_non_nullable
as int,patch: null == patch ? _self.patch : patch // ignore: cast_nullable_to_non_nullable
as int,prerelease: null == prerelease ? _self.prerelease : prerelease // ignore: cast_nullable_to_non_nullable
as IList<String>,
  ));
}

}


/// Adds pattern-matching-related methods to [ReleaseVersion].
extension ReleaseVersionPatterns on ReleaseVersion {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _ReleaseVersion value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _ReleaseVersion() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _ReleaseVersion value)  $default,){
final _that = this;
switch (_that) {
case _ReleaseVersion():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _ReleaseVersion value)?  $default,){
final _that = this;
switch (_that) {
case _ReleaseVersion() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int major,  int minor,  int patch,  IList<String> prerelease)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _ReleaseVersion() when $default != null:
return $default(_that.major,_that.minor,_that.patch,_that.prerelease);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int major,  int minor,  int patch,  IList<String> prerelease)  $default,) {final _that = this;
switch (_that) {
case _ReleaseVersion():
return $default(_that.major,_that.minor,_that.patch,_that.prerelease);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int major,  int minor,  int patch,  IList<String> prerelease)?  $default,) {final _that = this;
switch (_that) {
case _ReleaseVersion() when $default != null:
return $default(_that.major,_that.minor,_that.patch,_that.prerelease);case _:
  return null;

}
}

}

/// @nodoc


class _ReleaseVersion extends ReleaseVersion {
  const _ReleaseVersion({required this.major, required this.minor, required this.patch, this.prerelease = const IListConst([])}): super._();
  

@override final  int major;
@override final  int minor;
@override final  int patch;
/// Dot-separated prerelease identifiers; empty for a final release.
@override@JsonKey() final  IList<String> prerelease;

/// Create a copy of ReleaseVersion
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$ReleaseVersionCopyWith<_ReleaseVersion> get copyWith => __$ReleaseVersionCopyWithImpl<_ReleaseVersion>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _ReleaseVersion&&(identical(other.major, major) || other.major == major)&&(identical(other.minor, minor) || other.minor == minor)&&(identical(other.patch, patch) || other.patch == patch)&&const DeepCollectionEquality().equals(other.prerelease, prerelease));
}


@override
int get hashCode => Object.hash(runtimeType,major,minor,patch,const DeepCollectionEquality().hash(prerelease));



}

/// @nodoc
abstract mixin class _$ReleaseVersionCopyWith<$Res> implements $ReleaseVersionCopyWith<$Res> {
  factory _$ReleaseVersionCopyWith(_ReleaseVersion value, $Res Function(_ReleaseVersion) _then) = __$ReleaseVersionCopyWithImpl;
@override @useResult
$Res call({
 int major, int minor, int patch, IList<String> prerelease
});




}
/// @nodoc
class __$ReleaseVersionCopyWithImpl<$Res>
    implements _$ReleaseVersionCopyWith<$Res> {
  __$ReleaseVersionCopyWithImpl(this._self, this._then);

  final _ReleaseVersion _self;
  final $Res Function(_ReleaseVersion) _then;

/// Create a copy of ReleaseVersion
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? major = null,Object? minor = null,Object? patch = null,Object? prerelease = null,}) {
  return _then(_ReleaseVersion(
major: null == major ? _self.major : major // ignore: cast_nullable_to_non_nullable
as int,minor: null == minor ? _self.minor : minor // ignore: cast_nullable_to_non_nullable
as int,patch: null == patch ? _self.patch : patch // ignore: cast_nullable_to_non_nullable
as int,prerelease: null == prerelease ? _self.prerelease : prerelease // ignore: cast_nullable_to_non_nullable
as IList<String>,
  ));
}


}

// dart format on
