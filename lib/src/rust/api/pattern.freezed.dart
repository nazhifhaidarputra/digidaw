// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'pattern.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$UiControllerInfo {

 double get neutral; bool get isSwitch;
/// Create a copy of UiControllerInfo
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiControllerInfoCopyWith<UiControllerInfo> get copyWith => _$UiControllerInfoCopyWithImpl<UiControllerInfo>(this as UiControllerInfo, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiControllerInfo&&(identical(other.neutral, neutral) || other.neutral == neutral)&&(identical(other.isSwitch, isSwitch) || other.isSwitch == isSwitch));
}


@override
int get hashCode => Object.hash(runtimeType,neutral,isSwitch);

@override
String toString() {
  return 'UiControllerInfo(neutral: $neutral, isSwitch: $isSwitch)';
}


}

/// @nodoc
abstract mixin class $UiControllerInfoCopyWith<$Res>  {
  factory $UiControllerInfoCopyWith(UiControllerInfo value, $Res Function(UiControllerInfo) _then) = _$UiControllerInfoCopyWithImpl;
@useResult
$Res call({
 double neutral, bool isSwitch
});




}
/// @nodoc
class _$UiControllerInfoCopyWithImpl<$Res>
    implements $UiControllerInfoCopyWith<$Res> {
  _$UiControllerInfoCopyWithImpl(this._self, this._then);

  final UiControllerInfo _self;
  final $Res Function(UiControllerInfo) _then;

/// Create a copy of UiControllerInfo
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? neutral = null,Object? isSwitch = null,}) {
  return _then(_self.copyWith(
neutral: null == neutral ? _self.neutral : neutral // ignore: cast_nullable_to_non_nullable
as double,isSwitch: null == isSwitch ? _self.isSwitch : isSwitch // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}

}


/// Adds pattern-matching-related methods to [UiControllerInfo].
extension UiControllerInfoPatterns on UiControllerInfo {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiControllerInfo value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiControllerInfo() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiControllerInfo value)  $default,){
final _that = this;
switch (_that) {
case _UiControllerInfo():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiControllerInfo value)?  $default,){
final _that = this;
switch (_that) {
case _UiControllerInfo() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( double neutral,  bool isSwitch)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiControllerInfo() when $default != null:
return $default(_that.neutral,_that.isSwitch);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( double neutral,  bool isSwitch)  $default,) {final _that = this;
switch (_that) {
case _UiControllerInfo():
return $default(_that.neutral,_that.isSwitch);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( double neutral,  bool isSwitch)?  $default,) {final _that = this;
switch (_that) {
case _UiControllerInfo() when $default != null:
return $default(_that.neutral,_that.isSwitch);case _:
  return null;

}
}

}

/// @nodoc


class _UiControllerInfo implements UiControllerInfo {
  const _UiControllerInfo({required this.neutral, required this.isSwitch});
  

@override final  double neutral;
@override final  bool isSwitch;

/// Create a copy of UiControllerInfo
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiControllerInfoCopyWith<_UiControllerInfo> get copyWith => __$UiControllerInfoCopyWithImpl<_UiControllerInfo>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiControllerInfo&&(identical(other.neutral, neutral) || other.neutral == neutral)&&(identical(other.isSwitch, isSwitch) || other.isSwitch == isSwitch));
}


@override
int get hashCode => Object.hash(runtimeType,neutral,isSwitch);

@override
String toString() {
  return 'UiControllerInfo(neutral: $neutral, isSwitch: $isSwitch)';
}


}

/// @nodoc
abstract mixin class _$UiControllerInfoCopyWith<$Res> implements $UiControllerInfoCopyWith<$Res> {
  factory _$UiControllerInfoCopyWith(_UiControllerInfo value, $Res Function(_UiControllerInfo) _then) = __$UiControllerInfoCopyWithImpl;
@override @useResult
$Res call({
 double neutral, bool isSwitch
});




}
/// @nodoc
class __$UiControllerInfoCopyWithImpl<$Res>
    implements _$UiControllerInfoCopyWith<$Res> {
  __$UiControllerInfoCopyWithImpl(this._self, this._then);

  final _UiControllerInfo _self;
  final $Res Function(_UiControllerInfo) _then;

/// Create a copy of UiControllerInfo
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? neutral = null,Object? isSwitch = null,}) {
  return _then(_UiControllerInfo(
neutral: null == neutral ? _self.neutral : neutral // ignore: cast_nullable_to_non_nullable
as double,isSwitch: null == isSwitch ? _self.isSwitch : isSwitch // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

/// @nodoc
mixin _$UiControllerLane {

 UiControllerTarget get target; List<UiControllerPoint> get points;
/// Create a copy of UiControllerLane
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiControllerLaneCopyWith<UiControllerLane> get copyWith => _$UiControllerLaneCopyWithImpl<UiControllerLane>(this as UiControllerLane, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiControllerLane&&(identical(other.target, target) || other.target == target)&&const DeepCollectionEquality().equals(other.points, points));
}


@override
int get hashCode => Object.hash(runtimeType,target,const DeepCollectionEquality().hash(points));

@override
String toString() {
  return 'UiControllerLane(target: $target, points: $points)';
}


}

/// @nodoc
abstract mixin class $UiControllerLaneCopyWith<$Res>  {
  factory $UiControllerLaneCopyWith(UiControllerLane value, $Res Function(UiControllerLane) _then) = _$UiControllerLaneCopyWithImpl;
@useResult
$Res call({
 UiControllerTarget target, List<UiControllerPoint> points
});


$UiControllerTargetCopyWith<$Res> get target;

}
/// @nodoc
class _$UiControllerLaneCopyWithImpl<$Res>
    implements $UiControllerLaneCopyWith<$Res> {
  _$UiControllerLaneCopyWithImpl(this._self, this._then);

  final UiControllerLane _self;
  final $Res Function(UiControllerLane) _then;

/// Create a copy of UiControllerLane
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? target = null,Object? points = null,}) {
  return _then(_self.copyWith(
target: null == target ? _self.target : target // ignore: cast_nullable_to_non_nullable
as UiControllerTarget,points: null == points ? _self.points : points // ignore: cast_nullable_to_non_nullable
as List<UiControllerPoint>,
  ));
}
/// Create a copy of UiControllerLane
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$UiControllerTargetCopyWith<$Res> get target {
  
  return $UiControllerTargetCopyWith<$Res>(_self.target, (value) {
    return _then(_self.copyWith(target: value));
  });
}
}


/// Adds pattern-matching-related methods to [UiControllerLane].
extension UiControllerLanePatterns on UiControllerLane {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiControllerLane value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiControllerLane() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiControllerLane value)  $default,){
final _that = this;
switch (_that) {
case _UiControllerLane():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiControllerLane value)?  $default,){
final _that = this;
switch (_that) {
case _UiControllerLane() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( UiControllerTarget target,  List<UiControllerPoint> points)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiControllerLane() when $default != null:
return $default(_that.target,_that.points);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( UiControllerTarget target,  List<UiControllerPoint> points)  $default,) {final _that = this;
switch (_that) {
case _UiControllerLane():
return $default(_that.target,_that.points);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( UiControllerTarget target,  List<UiControllerPoint> points)?  $default,) {final _that = this;
switch (_that) {
case _UiControllerLane() when $default != null:
return $default(_that.target,_that.points);case _:
  return null;

}
}

}

/// @nodoc


class _UiControllerLane implements UiControllerLane {
  const _UiControllerLane({required this.target, required final  List<UiControllerPoint> points}): _points = points;
  

@override final  UiControllerTarget target;
 final  List<UiControllerPoint> _points;
@override List<UiControllerPoint> get points {
  if (_points is EqualUnmodifiableListView) return _points;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_points);
}


/// Create a copy of UiControllerLane
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiControllerLaneCopyWith<_UiControllerLane> get copyWith => __$UiControllerLaneCopyWithImpl<_UiControllerLane>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiControllerLane&&(identical(other.target, target) || other.target == target)&&const DeepCollectionEquality().equals(other._points, _points));
}


@override
int get hashCode => Object.hash(runtimeType,target,const DeepCollectionEquality().hash(_points));

@override
String toString() {
  return 'UiControllerLane(target: $target, points: $points)';
}


}

/// @nodoc
abstract mixin class _$UiControllerLaneCopyWith<$Res> implements $UiControllerLaneCopyWith<$Res> {
  factory _$UiControllerLaneCopyWith(_UiControllerLane value, $Res Function(_UiControllerLane) _then) = __$UiControllerLaneCopyWithImpl;
@override @useResult
$Res call({
 UiControllerTarget target, List<UiControllerPoint> points
});


@override $UiControllerTargetCopyWith<$Res> get target;

}
/// @nodoc
class __$UiControllerLaneCopyWithImpl<$Res>
    implements _$UiControllerLaneCopyWith<$Res> {
  __$UiControllerLaneCopyWithImpl(this._self, this._then);

  final _UiControllerLane _self;
  final $Res Function(_UiControllerLane) _then;

/// Create a copy of UiControllerLane
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? target = null,Object? points = null,}) {
  return _then(_UiControllerLane(
target: null == target ? _self.target : target // ignore: cast_nullable_to_non_nullable
as UiControllerTarget,points: null == points ? _self._points : points // ignore: cast_nullable_to_non_nullable
as List<UiControllerPoint>,
  ));
}

/// Create a copy of UiControllerLane
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$UiControllerTargetCopyWith<$Res> get target {
  
  return $UiControllerTargetCopyWith<$Res>(_self.target, (value) {
    return _then(_self.copyWith(target: value));
  });
}
}

/// @nodoc
mixin _$UiControllerPoint {

 int get tick; double get value; bool get ramp;
/// Create a copy of UiControllerPoint
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiControllerPointCopyWith<UiControllerPoint> get copyWith => _$UiControllerPointCopyWithImpl<UiControllerPoint>(this as UiControllerPoint, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiControllerPoint&&(identical(other.tick, tick) || other.tick == tick)&&(identical(other.value, value) || other.value == value)&&(identical(other.ramp, ramp) || other.ramp == ramp));
}


@override
int get hashCode => Object.hash(runtimeType,tick,value,ramp);

@override
String toString() {
  return 'UiControllerPoint(tick: $tick, value: $value, ramp: $ramp)';
}


}

/// @nodoc
abstract mixin class $UiControllerPointCopyWith<$Res>  {
  factory $UiControllerPointCopyWith(UiControllerPoint value, $Res Function(UiControllerPoint) _then) = _$UiControllerPointCopyWithImpl;
@useResult
$Res call({
 int tick, double value, bool ramp
});




}
/// @nodoc
class _$UiControllerPointCopyWithImpl<$Res>
    implements $UiControllerPointCopyWith<$Res> {
  _$UiControllerPointCopyWithImpl(this._self, this._then);

  final UiControllerPoint _self;
  final $Res Function(UiControllerPoint) _then;

/// Create a copy of UiControllerPoint
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? tick = null,Object? value = null,Object? ramp = null,}) {
  return _then(_self.copyWith(
tick: null == tick ? _self.tick : tick // ignore: cast_nullable_to_non_nullable
as int,value: null == value ? _self.value : value // ignore: cast_nullable_to_non_nullable
as double,ramp: null == ramp ? _self.ramp : ramp // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}

}


/// Adds pattern-matching-related methods to [UiControllerPoint].
extension UiControllerPointPatterns on UiControllerPoint {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiControllerPoint value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiControllerPoint() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiControllerPoint value)  $default,){
final _that = this;
switch (_that) {
case _UiControllerPoint():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiControllerPoint value)?  $default,){
final _that = this;
switch (_that) {
case _UiControllerPoint() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int tick,  double value,  bool ramp)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiControllerPoint() when $default != null:
return $default(_that.tick,_that.value,_that.ramp);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int tick,  double value,  bool ramp)  $default,) {final _that = this;
switch (_that) {
case _UiControllerPoint():
return $default(_that.tick,_that.value,_that.ramp);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int tick,  double value,  bool ramp)?  $default,) {final _that = this;
switch (_that) {
case _UiControllerPoint() when $default != null:
return $default(_that.tick,_that.value,_that.ramp);case _:
  return null;

}
}

}

/// @nodoc


class _UiControllerPoint implements UiControllerPoint {
  const _UiControllerPoint({required this.tick, required this.value, required this.ramp});
  

@override final  int tick;
@override final  double value;
@override final  bool ramp;

/// Create a copy of UiControllerPoint
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiControllerPointCopyWith<_UiControllerPoint> get copyWith => __$UiControllerPointCopyWithImpl<_UiControllerPoint>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiControllerPoint&&(identical(other.tick, tick) || other.tick == tick)&&(identical(other.value, value) || other.value == value)&&(identical(other.ramp, ramp) || other.ramp == ramp));
}


@override
int get hashCode => Object.hash(runtimeType,tick,value,ramp);

@override
String toString() {
  return 'UiControllerPoint(tick: $tick, value: $value, ramp: $ramp)';
}


}

/// @nodoc
abstract mixin class _$UiControllerPointCopyWith<$Res> implements $UiControllerPointCopyWith<$Res> {
  factory _$UiControllerPointCopyWith(_UiControllerPoint value, $Res Function(_UiControllerPoint) _then) = __$UiControllerPointCopyWithImpl;
@override @useResult
$Res call({
 int tick, double value, bool ramp
});




}
/// @nodoc
class __$UiControllerPointCopyWithImpl<$Res>
    implements _$UiControllerPointCopyWith<$Res> {
  __$UiControllerPointCopyWithImpl(this._self, this._then);

  final _UiControllerPoint _self;
  final $Res Function(_UiControllerPoint) _then;

/// Create a copy of UiControllerPoint
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? tick = null,Object? value = null,Object? ramp = null,}) {
  return _then(_UiControllerPoint(
tick: null == tick ? _self.tick : tick // ignore: cast_nullable_to_non_nullable
as int,value: null == value ? _self.value : value // ignore: cast_nullable_to_non_nullable
as double,ramp: null == ramp ? _self.ramp : ramp // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

/// @nodoc
mixin _$UiControllerTarget {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiControllerTarget);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'UiControllerTarget()';
}


}

/// @nodoc
class $UiControllerTargetCopyWith<$Res>  {
$UiControllerTargetCopyWith(UiControllerTarget _, $Res Function(UiControllerTarget) __);
}


/// Adds pattern-matching-related methods to [UiControllerTarget].
extension UiControllerTargetPatterns on UiControllerTarget {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( UiControllerTarget_PitchBend value)?  pitchBend,TResult Function( UiControllerTarget_Control value)?  control,required TResult orElse(),}){
final _that = this;
switch (_that) {
case UiControllerTarget_PitchBend() when pitchBend != null:
return pitchBend(_that);case UiControllerTarget_Control() when control != null:
return control(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( UiControllerTarget_PitchBend value)  pitchBend,required TResult Function( UiControllerTarget_Control value)  control,}){
final _that = this;
switch (_that) {
case UiControllerTarget_PitchBend():
return pitchBend(_that);case UiControllerTarget_Control():
return control(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( UiControllerTarget_PitchBend value)?  pitchBend,TResult? Function( UiControllerTarget_Control value)?  control,}){
final _that = this;
switch (_that) {
case UiControllerTarget_PitchBend() when pitchBend != null:
return pitchBend(_that);case UiControllerTarget_Control() when control != null:
return control(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  pitchBend,TResult Function( int number)?  control,required TResult orElse(),}) {final _that = this;
switch (_that) {
case UiControllerTarget_PitchBend() when pitchBend != null:
return pitchBend();case UiControllerTarget_Control() when control != null:
return control(_that.number);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  pitchBend,required TResult Function( int number)  control,}) {final _that = this;
switch (_that) {
case UiControllerTarget_PitchBend():
return pitchBend();case UiControllerTarget_Control():
return control(_that.number);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  pitchBend,TResult? Function( int number)?  control,}) {final _that = this;
switch (_that) {
case UiControllerTarget_PitchBend() when pitchBend != null:
return pitchBend();case UiControllerTarget_Control() when control != null:
return control(_that.number);case _:
  return null;

}
}

}

/// @nodoc


class UiControllerTarget_PitchBend extends UiControllerTarget {
  const UiControllerTarget_PitchBend(): super._();
  






@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiControllerTarget_PitchBend);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'UiControllerTarget.pitchBend()';
}


}




/// @nodoc


class UiControllerTarget_Control extends UiControllerTarget {
  const UiControllerTarget_Control({required this.number}): super._();
  

 final  int number;

/// Create a copy of UiControllerTarget
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiControllerTarget_ControlCopyWith<UiControllerTarget_Control> get copyWith => _$UiControllerTarget_ControlCopyWithImpl<UiControllerTarget_Control>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiControllerTarget_Control&&(identical(other.number, number) || other.number == number));
}


@override
int get hashCode => Object.hash(runtimeType,number);

@override
String toString() {
  return 'UiControllerTarget.control(number: $number)';
}


}

/// @nodoc
abstract mixin class $UiControllerTarget_ControlCopyWith<$Res> implements $UiControllerTargetCopyWith<$Res> {
  factory $UiControllerTarget_ControlCopyWith(UiControllerTarget_Control value, $Res Function(UiControllerTarget_Control) _then) = _$UiControllerTarget_ControlCopyWithImpl;
@useResult
$Res call({
 int number
});




}
/// @nodoc
class _$UiControllerTarget_ControlCopyWithImpl<$Res>
    implements $UiControllerTarget_ControlCopyWith<$Res> {
  _$UiControllerTarget_ControlCopyWithImpl(this._self, this._then);

  final UiControllerTarget_Control _self;
  final $Res Function(UiControllerTarget_Control) _then;

/// Create a copy of UiControllerTarget
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? number = null,}) {
  return _then(UiControllerTarget_Control(
number: null == number ? _self.number : number // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc
mixin _$UiNote {

 int get id; int get startTick; int get duration; int get key; int get velocity; double get probability; int get microOffset; bool get mute; double get pan; double get pitch;
/// Create a copy of UiNote
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiNoteCopyWith<UiNote> get copyWith => _$UiNoteCopyWithImpl<UiNote>(this as UiNote, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiNote&&(identical(other.id, id) || other.id == id)&&(identical(other.startTick, startTick) || other.startTick == startTick)&&(identical(other.duration, duration) || other.duration == duration)&&(identical(other.key, key) || other.key == key)&&(identical(other.velocity, velocity) || other.velocity == velocity)&&(identical(other.probability, probability) || other.probability == probability)&&(identical(other.microOffset, microOffset) || other.microOffset == microOffset)&&(identical(other.mute, mute) || other.mute == mute)&&(identical(other.pan, pan) || other.pan == pan)&&(identical(other.pitch, pitch) || other.pitch == pitch));
}


@override
int get hashCode => Object.hash(runtimeType,id,startTick,duration,key,velocity,probability,microOffset,mute,pan,pitch);

@override
String toString() {
  return 'UiNote(id: $id, startTick: $startTick, duration: $duration, key: $key, velocity: $velocity, probability: $probability, microOffset: $microOffset, mute: $mute, pan: $pan, pitch: $pitch)';
}


}

/// @nodoc
abstract mixin class $UiNoteCopyWith<$Res>  {
  factory $UiNoteCopyWith(UiNote value, $Res Function(UiNote) _then) = _$UiNoteCopyWithImpl;
@useResult
$Res call({
 int id, int startTick, int duration, int key, int velocity, double probability, int microOffset, bool mute, double pan, double pitch
});




}
/// @nodoc
class _$UiNoteCopyWithImpl<$Res>
    implements $UiNoteCopyWith<$Res> {
  _$UiNoteCopyWithImpl(this._self, this._then);

  final UiNote _self;
  final $Res Function(UiNote) _then;

/// Create a copy of UiNote
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? startTick = null,Object? duration = null,Object? key = null,Object? velocity = null,Object? probability = null,Object? microOffset = null,Object? mute = null,Object? pan = null,Object? pitch = null,}) {
  return _then(_self.copyWith(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,startTick: null == startTick ? _self.startTick : startTick // ignore: cast_nullable_to_non_nullable
as int,duration: null == duration ? _self.duration : duration // ignore: cast_nullable_to_non_nullable
as int,key: null == key ? _self.key : key // ignore: cast_nullable_to_non_nullable
as int,velocity: null == velocity ? _self.velocity : velocity // ignore: cast_nullable_to_non_nullable
as int,probability: null == probability ? _self.probability : probability // ignore: cast_nullable_to_non_nullable
as double,microOffset: null == microOffset ? _self.microOffset : microOffset // ignore: cast_nullable_to_non_nullable
as int,mute: null == mute ? _self.mute : mute // ignore: cast_nullable_to_non_nullable
as bool,pan: null == pan ? _self.pan : pan // ignore: cast_nullable_to_non_nullable
as double,pitch: null == pitch ? _self.pitch : pitch // ignore: cast_nullable_to_non_nullable
as double,
  ));
}

}


/// Adds pattern-matching-related methods to [UiNote].
extension UiNotePatterns on UiNote {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiNote value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiNote() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiNote value)  $default,){
final _that = this;
switch (_that) {
case _UiNote():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiNote value)?  $default,){
final _that = this;
switch (_that) {
case _UiNote() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int id,  int startTick,  int duration,  int key,  int velocity,  double probability,  int microOffset,  bool mute,  double pan,  double pitch)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiNote() when $default != null:
return $default(_that.id,_that.startTick,_that.duration,_that.key,_that.velocity,_that.probability,_that.microOffset,_that.mute,_that.pan,_that.pitch);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int id,  int startTick,  int duration,  int key,  int velocity,  double probability,  int microOffset,  bool mute,  double pan,  double pitch)  $default,) {final _that = this;
switch (_that) {
case _UiNote():
return $default(_that.id,_that.startTick,_that.duration,_that.key,_that.velocity,_that.probability,_that.microOffset,_that.mute,_that.pan,_that.pitch);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int id,  int startTick,  int duration,  int key,  int velocity,  double probability,  int microOffset,  bool mute,  double pan,  double pitch)?  $default,) {final _that = this;
switch (_that) {
case _UiNote() when $default != null:
return $default(_that.id,_that.startTick,_that.duration,_that.key,_that.velocity,_that.probability,_that.microOffset,_that.mute,_that.pan,_that.pitch);case _:
  return null;

}
}

}

/// @nodoc


class _UiNote implements UiNote {
  const _UiNote({required this.id, required this.startTick, required this.duration, required this.key, required this.velocity, required this.probability, required this.microOffset, required this.mute, required this.pan, required this.pitch});
  

@override final  int id;
@override final  int startTick;
@override final  int duration;
@override final  int key;
@override final  int velocity;
@override final  double probability;
@override final  int microOffset;
@override final  bool mute;
@override final  double pan;
@override final  double pitch;

/// Create a copy of UiNote
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiNoteCopyWith<_UiNote> get copyWith => __$UiNoteCopyWithImpl<_UiNote>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiNote&&(identical(other.id, id) || other.id == id)&&(identical(other.startTick, startTick) || other.startTick == startTick)&&(identical(other.duration, duration) || other.duration == duration)&&(identical(other.key, key) || other.key == key)&&(identical(other.velocity, velocity) || other.velocity == velocity)&&(identical(other.probability, probability) || other.probability == probability)&&(identical(other.microOffset, microOffset) || other.microOffset == microOffset)&&(identical(other.mute, mute) || other.mute == mute)&&(identical(other.pan, pan) || other.pan == pan)&&(identical(other.pitch, pitch) || other.pitch == pitch));
}


@override
int get hashCode => Object.hash(runtimeType,id,startTick,duration,key,velocity,probability,microOffset,mute,pan,pitch);

@override
String toString() {
  return 'UiNote(id: $id, startTick: $startTick, duration: $duration, key: $key, velocity: $velocity, probability: $probability, microOffset: $microOffset, mute: $mute, pan: $pan, pitch: $pitch)';
}


}

/// @nodoc
abstract mixin class _$UiNoteCopyWith<$Res> implements $UiNoteCopyWith<$Res> {
  factory _$UiNoteCopyWith(_UiNote value, $Res Function(_UiNote) _then) = __$UiNoteCopyWithImpl;
@override @useResult
$Res call({
 int id, int startTick, int duration, int key, int velocity, double probability, int microOffset, bool mute, double pan, double pitch
});




}
/// @nodoc
class __$UiNoteCopyWithImpl<$Res>
    implements _$UiNoteCopyWith<$Res> {
  __$UiNoteCopyWithImpl(this._self, this._then);

  final _UiNote _self;
  final $Res Function(_UiNote) _then;

/// Create a copy of UiNote
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? startTick = null,Object? duration = null,Object? key = null,Object? velocity = null,Object? probability = null,Object? microOffset = null,Object? mute = null,Object? pan = null,Object? pitch = null,}) {
  return _then(_UiNote(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,startTick: null == startTick ? _self.startTick : startTick // ignore: cast_nullable_to_non_nullable
as int,duration: null == duration ? _self.duration : duration // ignore: cast_nullable_to_non_nullable
as int,key: null == key ? _self.key : key // ignore: cast_nullable_to_non_nullable
as int,velocity: null == velocity ? _self.velocity : velocity // ignore: cast_nullable_to_non_nullable
as int,probability: null == probability ? _self.probability : probability // ignore: cast_nullable_to_non_nullable
as double,microOffset: null == microOffset ? _self.microOffset : microOffset // ignore: cast_nullable_to_non_nullable
as int,mute: null == mute ? _self.mute : mute // ignore: cast_nullable_to_non_nullable
as bool,pan: null == pan ? _self.pan : pan // ignore: cast_nullable_to_non_nullable
as double,pitch: null == pitch ? _self.pitch : pitch // ignore: cast_nullable_to_non_nullable
as double,
  ));
}


}

/// @nodoc
mixin _$UiNoteDraft {

 int get key; int get startTick; int get duration; int get velocity; double get pan; double get pitch;
/// Create a copy of UiNoteDraft
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiNoteDraftCopyWith<UiNoteDraft> get copyWith => _$UiNoteDraftCopyWithImpl<UiNoteDraft>(this as UiNoteDraft, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiNoteDraft&&(identical(other.key, key) || other.key == key)&&(identical(other.startTick, startTick) || other.startTick == startTick)&&(identical(other.duration, duration) || other.duration == duration)&&(identical(other.velocity, velocity) || other.velocity == velocity)&&(identical(other.pan, pan) || other.pan == pan)&&(identical(other.pitch, pitch) || other.pitch == pitch));
}


@override
int get hashCode => Object.hash(runtimeType,key,startTick,duration,velocity,pan,pitch);

@override
String toString() {
  return 'UiNoteDraft(key: $key, startTick: $startTick, duration: $duration, velocity: $velocity, pan: $pan, pitch: $pitch)';
}


}

/// @nodoc
abstract mixin class $UiNoteDraftCopyWith<$Res>  {
  factory $UiNoteDraftCopyWith(UiNoteDraft value, $Res Function(UiNoteDraft) _then) = _$UiNoteDraftCopyWithImpl;
@useResult
$Res call({
 int key, int startTick, int duration, int velocity, double pan, double pitch
});




}
/// @nodoc
class _$UiNoteDraftCopyWithImpl<$Res>
    implements $UiNoteDraftCopyWith<$Res> {
  _$UiNoteDraftCopyWithImpl(this._self, this._then);

  final UiNoteDraft _self;
  final $Res Function(UiNoteDraft) _then;

/// Create a copy of UiNoteDraft
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? key = null,Object? startTick = null,Object? duration = null,Object? velocity = null,Object? pan = null,Object? pitch = null,}) {
  return _then(_self.copyWith(
key: null == key ? _self.key : key // ignore: cast_nullable_to_non_nullable
as int,startTick: null == startTick ? _self.startTick : startTick // ignore: cast_nullable_to_non_nullable
as int,duration: null == duration ? _self.duration : duration // ignore: cast_nullable_to_non_nullable
as int,velocity: null == velocity ? _self.velocity : velocity // ignore: cast_nullable_to_non_nullable
as int,pan: null == pan ? _self.pan : pan // ignore: cast_nullable_to_non_nullable
as double,pitch: null == pitch ? _self.pitch : pitch // ignore: cast_nullable_to_non_nullable
as double,
  ));
}

}


/// Adds pattern-matching-related methods to [UiNoteDraft].
extension UiNoteDraftPatterns on UiNoteDraft {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiNoteDraft value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiNoteDraft() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiNoteDraft value)  $default,){
final _that = this;
switch (_that) {
case _UiNoteDraft():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiNoteDraft value)?  $default,){
final _that = this;
switch (_that) {
case _UiNoteDraft() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int key,  int startTick,  int duration,  int velocity,  double pan,  double pitch)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiNoteDraft() when $default != null:
return $default(_that.key,_that.startTick,_that.duration,_that.velocity,_that.pan,_that.pitch);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int key,  int startTick,  int duration,  int velocity,  double pan,  double pitch)  $default,) {final _that = this;
switch (_that) {
case _UiNoteDraft():
return $default(_that.key,_that.startTick,_that.duration,_that.velocity,_that.pan,_that.pitch);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int key,  int startTick,  int duration,  int velocity,  double pan,  double pitch)?  $default,) {final _that = this;
switch (_that) {
case _UiNoteDraft() when $default != null:
return $default(_that.key,_that.startTick,_that.duration,_that.velocity,_that.pan,_that.pitch);case _:
  return null;

}
}

}

/// @nodoc


class _UiNoteDraft implements UiNoteDraft {
  const _UiNoteDraft({required this.key, required this.startTick, required this.duration, required this.velocity, required this.pan, required this.pitch});
  

@override final  int key;
@override final  int startTick;
@override final  int duration;
@override final  int velocity;
@override final  double pan;
@override final  double pitch;

/// Create a copy of UiNoteDraft
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiNoteDraftCopyWith<_UiNoteDraft> get copyWith => __$UiNoteDraftCopyWithImpl<_UiNoteDraft>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiNoteDraft&&(identical(other.key, key) || other.key == key)&&(identical(other.startTick, startTick) || other.startTick == startTick)&&(identical(other.duration, duration) || other.duration == duration)&&(identical(other.velocity, velocity) || other.velocity == velocity)&&(identical(other.pan, pan) || other.pan == pan)&&(identical(other.pitch, pitch) || other.pitch == pitch));
}


@override
int get hashCode => Object.hash(runtimeType,key,startTick,duration,velocity,pan,pitch);

@override
String toString() {
  return 'UiNoteDraft(key: $key, startTick: $startTick, duration: $duration, velocity: $velocity, pan: $pan, pitch: $pitch)';
}


}

/// @nodoc
abstract mixin class _$UiNoteDraftCopyWith<$Res> implements $UiNoteDraftCopyWith<$Res> {
  factory _$UiNoteDraftCopyWith(_UiNoteDraft value, $Res Function(_UiNoteDraft) _then) = __$UiNoteDraftCopyWithImpl;
@override @useResult
$Res call({
 int key, int startTick, int duration, int velocity, double pan, double pitch
});




}
/// @nodoc
class __$UiNoteDraftCopyWithImpl<$Res>
    implements _$UiNoteDraftCopyWith<$Res> {
  __$UiNoteDraftCopyWithImpl(this._self, this._then);

  final _UiNoteDraft _self;
  final $Res Function(_UiNoteDraft) _then;

/// Create a copy of UiNoteDraft
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? key = null,Object? startTick = null,Object? duration = null,Object? velocity = null,Object? pan = null,Object? pitch = null,}) {
  return _then(_UiNoteDraft(
key: null == key ? _self.key : key // ignore: cast_nullable_to_non_nullable
as int,startTick: null == startTick ? _self.startTick : startTick // ignore: cast_nullable_to_non_nullable
as int,duration: null == duration ? _self.duration : duration // ignore: cast_nullable_to_non_nullable
as int,velocity: null == velocity ? _self.velocity : velocity // ignore: cast_nullable_to_non_nullable
as int,pan: null == pan ? _self.pan : pan // ignore: cast_nullable_to_non_nullable
as double,pitch: null == pitch ? _self.pitch : pitch // ignore: cast_nullable_to_non_nullable
as double,
  ));
}


}

/// @nodoc
mixin _$UiNoteParamUpdate {

 int get noteId; int? get velocity; double? get pan; double? get pitch;
/// Create a copy of UiNoteParamUpdate
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiNoteParamUpdateCopyWith<UiNoteParamUpdate> get copyWith => _$UiNoteParamUpdateCopyWithImpl<UiNoteParamUpdate>(this as UiNoteParamUpdate, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiNoteParamUpdate&&(identical(other.noteId, noteId) || other.noteId == noteId)&&(identical(other.velocity, velocity) || other.velocity == velocity)&&(identical(other.pan, pan) || other.pan == pan)&&(identical(other.pitch, pitch) || other.pitch == pitch));
}


@override
int get hashCode => Object.hash(runtimeType,noteId,velocity,pan,pitch);

@override
String toString() {
  return 'UiNoteParamUpdate(noteId: $noteId, velocity: $velocity, pan: $pan, pitch: $pitch)';
}


}

/// @nodoc
abstract mixin class $UiNoteParamUpdateCopyWith<$Res>  {
  factory $UiNoteParamUpdateCopyWith(UiNoteParamUpdate value, $Res Function(UiNoteParamUpdate) _then) = _$UiNoteParamUpdateCopyWithImpl;
@useResult
$Res call({
 int noteId, int? velocity, double? pan, double? pitch
});




}
/// @nodoc
class _$UiNoteParamUpdateCopyWithImpl<$Res>
    implements $UiNoteParamUpdateCopyWith<$Res> {
  _$UiNoteParamUpdateCopyWithImpl(this._self, this._then);

  final UiNoteParamUpdate _self;
  final $Res Function(UiNoteParamUpdate) _then;

/// Create a copy of UiNoteParamUpdate
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? noteId = null,Object? velocity = freezed,Object? pan = freezed,Object? pitch = freezed,}) {
  return _then(_self.copyWith(
noteId: null == noteId ? _self.noteId : noteId // ignore: cast_nullable_to_non_nullable
as int,velocity: freezed == velocity ? _self.velocity : velocity // ignore: cast_nullable_to_non_nullable
as int?,pan: freezed == pan ? _self.pan : pan // ignore: cast_nullable_to_non_nullable
as double?,pitch: freezed == pitch ? _self.pitch : pitch // ignore: cast_nullable_to_non_nullable
as double?,
  ));
}

}


/// Adds pattern-matching-related methods to [UiNoteParamUpdate].
extension UiNoteParamUpdatePatterns on UiNoteParamUpdate {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiNoteParamUpdate value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiNoteParamUpdate() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiNoteParamUpdate value)  $default,){
final _that = this;
switch (_that) {
case _UiNoteParamUpdate():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiNoteParamUpdate value)?  $default,){
final _that = this;
switch (_that) {
case _UiNoteParamUpdate() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int noteId,  int? velocity,  double? pan,  double? pitch)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiNoteParamUpdate() when $default != null:
return $default(_that.noteId,_that.velocity,_that.pan,_that.pitch);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int noteId,  int? velocity,  double? pan,  double? pitch)  $default,) {final _that = this;
switch (_that) {
case _UiNoteParamUpdate():
return $default(_that.noteId,_that.velocity,_that.pan,_that.pitch);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int noteId,  int? velocity,  double? pan,  double? pitch)?  $default,) {final _that = this;
switch (_that) {
case _UiNoteParamUpdate() when $default != null:
return $default(_that.noteId,_that.velocity,_that.pan,_that.pitch);case _:
  return null;

}
}

}

/// @nodoc


class _UiNoteParamUpdate implements UiNoteParamUpdate {
  const _UiNoteParamUpdate({required this.noteId, this.velocity, this.pan, this.pitch});
  

@override final  int noteId;
@override final  int? velocity;
@override final  double? pan;
@override final  double? pitch;

/// Create a copy of UiNoteParamUpdate
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiNoteParamUpdateCopyWith<_UiNoteParamUpdate> get copyWith => __$UiNoteParamUpdateCopyWithImpl<_UiNoteParamUpdate>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiNoteParamUpdate&&(identical(other.noteId, noteId) || other.noteId == noteId)&&(identical(other.velocity, velocity) || other.velocity == velocity)&&(identical(other.pan, pan) || other.pan == pan)&&(identical(other.pitch, pitch) || other.pitch == pitch));
}


@override
int get hashCode => Object.hash(runtimeType,noteId,velocity,pan,pitch);

@override
String toString() {
  return 'UiNoteParamUpdate(noteId: $noteId, velocity: $velocity, pan: $pan, pitch: $pitch)';
}


}

/// @nodoc
abstract mixin class _$UiNoteParamUpdateCopyWith<$Res> implements $UiNoteParamUpdateCopyWith<$Res> {
  factory _$UiNoteParamUpdateCopyWith(_UiNoteParamUpdate value, $Res Function(_UiNoteParamUpdate) _then) = __$UiNoteParamUpdateCopyWithImpl;
@override @useResult
$Res call({
 int noteId, int? velocity, double? pan, double? pitch
});




}
/// @nodoc
class __$UiNoteParamUpdateCopyWithImpl<$Res>
    implements _$UiNoteParamUpdateCopyWith<$Res> {
  __$UiNoteParamUpdateCopyWithImpl(this._self, this._then);

  final _UiNoteParamUpdate _self;
  final $Res Function(_UiNoteParamUpdate) _then;

/// Create a copy of UiNoteParamUpdate
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? noteId = null,Object? velocity = freezed,Object? pan = freezed,Object? pitch = freezed,}) {
  return _then(_UiNoteParamUpdate(
noteId: null == noteId ? _self.noteId : noteId // ignore: cast_nullable_to_non_nullable
as int,velocity: freezed == velocity ? _self.velocity : velocity // ignore: cast_nullable_to_non_nullable
as int?,pan: freezed == pan ? _self.pan : pan // ignore: cast_nullable_to_non_nullable
as double?,pitch: freezed == pitch ? _self.pitch : pitch // ignore: cast_nullable_to_non_nullable
as double?,
  ));
}


}

/// @nodoc
mixin _$UiPattern {

 int get id; String get name; int get lengthTicks; List<UiNote> get notes; List<UiControllerLane> get controllerLanes;
/// Create a copy of UiPattern
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiPatternCopyWith<UiPattern> get copyWith => _$UiPatternCopyWithImpl<UiPattern>(this as UiPattern, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiPattern&&(identical(other.id, id) || other.id == id)&&(identical(other.name, name) || other.name == name)&&(identical(other.lengthTicks, lengthTicks) || other.lengthTicks == lengthTicks)&&const DeepCollectionEquality().equals(other.notes, notes)&&const DeepCollectionEquality().equals(other.controllerLanes, controllerLanes));
}


@override
int get hashCode => Object.hash(runtimeType,id,name,lengthTicks,const DeepCollectionEquality().hash(notes),const DeepCollectionEquality().hash(controllerLanes));

@override
String toString() {
  return 'UiPattern(id: $id, name: $name, lengthTicks: $lengthTicks, notes: $notes, controllerLanes: $controllerLanes)';
}


}

/// @nodoc
abstract mixin class $UiPatternCopyWith<$Res>  {
  factory $UiPatternCopyWith(UiPattern value, $Res Function(UiPattern) _then) = _$UiPatternCopyWithImpl;
@useResult
$Res call({
 int id, String name, int lengthTicks, List<UiNote> notes, List<UiControllerLane> controllerLanes
});




}
/// @nodoc
class _$UiPatternCopyWithImpl<$Res>
    implements $UiPatternCopyWith<$Res> {
  _$UiPatternCopyWithImpl(this._self, this._then);

  final UiPattern _self;
  final $Res Function(UiPattern) _then;

/// Create a copy of UiPattern
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? name = null,Object? lengthTicks = null,Object? notes = null,Object? controllerLanes = null,}) {
  return _then(_self.copyWith(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,lengthTicks: null == lengthTicks ? _self.lengthTicks : lengthTicks // ignore: cast_nullable_to_non_nullable
as int,notes: null == notes ? _self.notes : notes // ignore: cast_nullable_to_non_nullable
as List<UiNote>,controllerLanes: null == controllerLanes ? _self.controllerLanes : controllerLanes // ignore: cast_nullable_to_non_nullable
as List<UiControllerLane>,
  ));
}

}


/// Adds pattern-matching-related methods to [UiPattern].
extension UiPatternPatterns on UiPattern {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiPattern value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiPattern() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiPattern value)  $default,){
final _that = this;
switch (_that) {
case _UiPattern():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiPattern value)?  $default,){
final _that = this;
switch (_that) {
case _UiPattern() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int id,  String name,  int lengthTicks,  List<UiNote> notes,  List<UiControllerLane> controllerLanes)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiPattern() when $default != null:
return $default(_that.id,_that.name,_that.lengthTicks,_that.notes,_that.controllerLanes);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int id,  String name,  int lengthTicks,  List<UiNote> notes,  List<UiControllerLane> controllerLanes)  $default,) {final _that = this;
switch (_that) {
case _UiPattern():
return $default(_that.id,_that.name,_that.lengthTicks,_that.notes,_that.controllerLanes);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int id,  String name,  int lengthTicks,  List<UiNote> notes,  List<UiControllerLane> controllerLanes)?  $default,) {final _that = this;
switch (_that) {
case _UiPattern() when $default != null:
return $default(_that.id,_that.name,_that.lengthTicks,_that.notes,_that.controllerLanes);case _:
  return null;

}
}

}

/// @nodoc


class _UiPattern implements UiPattern {
  const _UiPattern({required this.id, required this.name, required this.lengthTicks, required final  List<UiNote> notes, required final  List<UiControllerLane> controllerLanes}): _notes = notes,_controllerLanes = controllerLanes;
  

@override final  int id;
@override final  String name;
@override final  int lengthTicks;
 final  List<UiNote> _notes;
@override List<UiNote> get notes {
  if (_notes is EqualUnmodifiableListView) return _notes;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_notes);
}

 final  List<UiControllerLane> _controllerLanes;
@override List<UiControllerLane> get controllerLanes {
  if (_controllerLanes is EqualUnmodifiableListView) return _controllerLanes;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_controllerLanes);
}


/// Create a copy of UiPattern
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiPatternCopyWith<_UiPattern> get copyWith => __$UiPatternCopyWithImpl<_UiPattern>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiPattern&&(identical(other.id, id) || other.id == id)&&(identical(other.name, name) || other.name == name)&&(identical(other.lengthTicks, lengthTicks) || other.lengthTicks == lengthTicks)&&const DeepCollectionEquality().equals(other._notes, _notes)&&const DeepCollectionEquality().equals(other._controllerLanes, _controllerLanes));
}


@override
int get hashCode => Object.hash(runtimeType,id,name,lengthTicks,const DeepCollectionEquality().hash(_notes),const DeepCollectionEquality().hash(_controllerLanes));

@override
String toString() {
  return 'UiPattern(id: $id, name: $name, lengthTicks: $lengthTicks, notes: $notes, controllerLanes: $controllerLanes)';
}


}

/// @nodoc
abstract mixin class _$UiPatternCopyWith<$Res> implements $UiPatternCopyWith<$Res> {
  factory _$UiPatternCopyWith(_UiPattern value, $Res Function(_UiPattern) _then) = __$UiPatternCopyWithImpl;
@override @useResult
$Res call({
 int id, String name, int lengthTicks, List<UiNote> notes, List<UiControllerLane> controllerLanes
});




}
/// @nodoc
class __$UiPatternCopyWithImpl<$Res>
    implements _$UiPatternCopyWith<$Res> {
  __$UiPatternCopyWithImpl(this._self, this._then);

  final _UiPattern _self;
  final $Res Function(_UiPattern) _then;

/// Create a copy of UiPattern
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? name = null,Object? lengthTicks = null,Object? notes = null,Object? controllerLanes = null,}) {
  return _then(_UiPattern(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,lengthTicks: null == lengthTicks ? _self.lengthTicks : lengthTicks // ignore: cast_nullable_to_non_nullable
as int,notes: null == notes ? _self._notes : notes // ignore: cast_nullable_to_non_nullable
as List<UiNote>,controllerLanes: null == controllerLanes ? _self._controllerLanes : controllerLanes // ignore: cast_nullable_to_non_nullable
as List<UiControllerLane>,
  ));
}


}

// dart format on
