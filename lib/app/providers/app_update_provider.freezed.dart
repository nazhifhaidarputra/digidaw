// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'app_update_provider.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$AppUpdateState {

/// The newer release, once one was found.
 AppRelease? get release;/// Version of this copy.
 ReleaseVersion? get current;/// How this copy was installed.
 AppDistributionInfo? get distribution; UpdatePhase get phase;/// Bytes downloaded so far, and the total when known.
 int get received; int? get total;/// Why the last attempt failed.
 String? get error;
/// Create a copy of AppUpdateState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$AppUpdateStateCopyWith<AppUpdateState> get copyWith => _$AppUpdateStateCopyWithImpl<AppUpdateState>(this as AppUpdateState, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is AppUpdateState&&(identical(other.release, release) || other.release == release)&&(identical(other.current, current) || other.current == current)&&(identical(other.distribution, distribution) || other.distribution == distribution)&&(identical(other.phase, phase) || other.phase == phase)&&(identical(other.received, received) || other.received == received)&&(identical(other.total, total) || other.total == total)&&(identical(other.error, error) || other.error == error));
}


@override
int get hashCode => Object.hash(runtimeType,release,current,distribution,phase,received,total,error);

@override
String toString() {
  return 'AppUpdateState(release: $release, current: $current, distribution: $distribution, phase: $phase, received: $received, total: $total, error: $error)';
}


}

/// @nodoc
abstract mixin class $AppUpdateStateCopyWith<$Res>  {
  factory $AppUpdateStateCopyWith(AppUpdateState value, $Res Function(AppUpdateState) _then) = _$AppUpdateStateCopyWithImpl;
@useResult
$Res call({
 AppRelease? release, ReleaseVersion? current, AppDistributionInfo? distribution, UpdatePhase phase, int received, int? total, String? error
});


$AppReleaseCopyWith<$Res>? get release;$ReleaseVersionCopyWith<$Res>? get current;

}
/// @nodoc
class _$AppUpdateStateCopyWithImpl<$Res>
    implements $AppUpdateStateCopyWith<$Res> {
  _$AppUpdateStateCopyWithImpl(this._self, this._then);

  final AppUpdateState _self;
  final $Res Function(AppUpdateState) _then;

/// Create a copy of AppUpdateState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? release = freezed,Object? current = freezed,Object? distribution = freezed,Object? phase = null,Object? received = null,Object? total = freezed,Object? error = freezed,}) {
  return _then(_self.copyWith(
release: freezed == release ? _self.release : release // ignore: cast_nullable_to_non_nullable
as AppRelease?,current: freezed == current ? _self.current : current // ignore: cast_nullable_to_non_nullable
as ReleaseVersion?,distribution: freezed == distribution ? _self.distribution : distribution // ignore: cast_nullable_to_non_nullable
as AppDistributionInfo?,phase: null == phase ? _self.phase : phase // ignore: cast_nullable_to_non_nullable
as UpdatePhase,received: null == received ? _self.received : received // ignore: cast_nullable_to_non_nullable
as int,total: freezed == total ? _self.total : total // ignore: cast_nullable_to_non_nullable
as int?,error: freezed == error ? _self.error : error // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}
/// Create a copy of AppUpdateState
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$AppReleaseCopyWith<$Res>? get release {
    if (_self.release == null) {
    return null;
  }

  return $AppReleaseCopyWith<$Res>(_self.release!, (value) {
    return _then(_self.copyWith(release: value));
  });
}/// Create a copy of AppUpdateState
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$ReleaseVersionCopyWith<$Res>? get current {
    if (_self.current == null) {
    return null;
  }

  return $ReleaseVersionCopyWith<$Res>(_self.current!, (value) {
    return _then(_self.copyWith(current: value));
  });
}
}


/// Adds pattern-matching-related methods to [AppUpdateState].
extension AppUpdateStatePatterns on AppUpdateState {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _AppUpdateState value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _AppUpdateState() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _AppUpdateState value)  $default,){
final _that = this;
switch (_that) {
case _AppUpdateState():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _AppUpdateState value)?  $default,){
final _that = this;
switch (_that) {
case _AppUpdateState() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( AppRelease? release,  ReleaseVersion? current,  AppDistributionInfo? distribution,  UpdatePhase phase,  int received,  int? total,  String? error)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _AppUpdateState() when $default != null:
return $default(_that.release,_that.current,_that.distribution,_that.phase,_that.received,_that.total,_that.error);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( AppRelease? release,  ReleaseVersion? current,  AppDistributionInfo? distribution,  UpdatePhase phase,  int received,  int? total,  String? error)  $default,) {final _that = this;
switch (_that) {
case _AppUpdateState():
return $default(_that.release,_that.current,_that.distribution,_that.phase,_that.received,_that.total,_that.error);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( AppRelease? release,  ReleaseVersion? current,  AppDistributionInfo? distribution,  UpdatePhase phase,  int received,  int? total,  String? error)?  $default,) {final _that = this;
switch (_that) {
case _AppUpdateState() when $default != null:
return $default(_that.release,_that.current,_that.distribution,_that.phase,_that.received,_that.total,_that.error);case _:
  return null;

}
}

}

/// @nodoc


class _AppUpdateState extends AppUpdateState {
  const _AppUpdateState({this.release, this.current, this.distribution, this.phase = UpdatePhase.idle, this.received = 0, this.total, this.error}): super._();
  

/// The newer release, once one was found.
@override final  AppRelease? release;
/// Version of this copy.
@override final  ReleaseVersion? current;
/// How this copy was installed.
@override final  AppDistributionInfo? distribution;
@override@JsonKey() final  UpdatePhase phase;
/// Bytes downloaded so far, and the total when known.
@override@JsonKey() final  int received;
@override final  int? total;
/// Why the last attempt failed.
@override final  String? error;

/// Create a copy of AppUpdateState
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$AppUpdateStateCopyWith<_AppUpdateState> get copyWith => __$AppUpdateStateCopyWithImpl<_AppUpdateState>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _AppUpdateState&&(identical(other.release, release) || other.release == release)&&(identical(other.current, current) || other.current == current)&&(identical(other.distribution, distribution) || other.distribution == distribution)&&(identical(other.phase, phase) || other.phase == phase)&&(identical(other.received, received) || other.received == received)&&(identical(other.total, total) || other.total == total)&&(identical(other.error, error) || other.error == error));
}


@override
int get hashCode => Object.hash(runtimeType,release,current,distribution,phase,received,total,error);

@override
String toString() {
  return 'AppUpdateState(release: $release, current: $current, distribution: $distribution, phase: $phase, received: $received, total: $total, error: $error)';
}


}

/// @nodoc
abstract mixin class _$AppUpdateStateCopyWith<$Res> implements $AppUpdateStateCopyWith<$Res> {
  factory _$AppUpdateStateCopyWith(_AppUpdateState value, $Res Function(_AppUpdateState) _then) = __$AppUpdateStateCopyWithImpl;
@override @useResult
$Res call({
 AppRelease? release, ReleaseVersion? current, AppDistributionInfo? distribution, UpdatePhase phase, int received, int? total, String? error
});


@override $AppReleaseCopyWith<$Res>? get release;@override $ReleaseVersionCopyWith<$Res>? get current;

}
/// @nodoc
class __$AppUpdateStateCopyWithImpl<$Res>
    implements _$AppUpdateStateCopyWith<$Res> {
  __$AppUpdateStateCopyWithImpl(this._self, this._then);

  final _AppUpdateState _self;
  final $Res Function(_AppUpdateState) _then;

/// Create a copy of AppUpdateState
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? release = freezed,Object? current = freezed,Object? distribution = freezed,Object? phase = null,Object? received = null,Object? total = freezed,Object? error = freezed,}) {
  return _then(_AppUpdateState(
release: freezed == release ? _self.release : release // ignore: cast_nullable_to_non_nullable
as AppRelease?,current: freezed == current ? _self.current : current // ignore: cast_nullable_to_non_nullable
as ReleaseVersion?,distribution: freezed == distribution ? _self.distribution : distribution // ignore: cast_nullable_to_non_nullable
as AppDistributionInfo?,phase: null == phase ? _self.phase : phase // ignore: cast_nullable_to_non_nullable
as UpdatePhase,received: null == received ? _self.received : received // ignore: cast_nullable_to_non_nullable
as int,total: freezed == total ? _self.total : total // ignore: cast_nullable_to_non_nullable
as int?,error: freezed == error ? _self.error : error // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

/// Create a copy of AppUpdateState
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$AppReleaseCopyWith<$Res>? get release {
    if (_self.release == null) {
    return null;
  }

  return $AppReleaseCopyWith<$Res>(_self.release!, (value) {
    return _then(_self.copyWith(release: value));
  });
}/// Create a copy of AppUpdateState
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$ReleaseVersionCopyWith<$Res>? get current {
    if (_self.current == null) {
    return null;
  }

  return $ReleaseVersionCopyWith<$Res>(_self.current!, (value) {
    return _then(_self.copyWith(current: value));
  });
}
}

// dart format on
