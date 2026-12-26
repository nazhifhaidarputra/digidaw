// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'track_group.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$UiTrackGroup {

 int get id; String get name; String get color; bool get mute; bool get solo;
/// Create a copy of UiTrackGroup
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiTrackGroupCopyWith<UiTrackGroup> get copyWith => _$UiTrackGroupCopyWithImpl<UiTrackGroup>(this as UiTrackGroup, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiTrackGroup&&(identical(other.id, id) || other.id == id)&&(identical(other.name, name) || other.name == name)&&(identical(other.color, color) || other.color == color)&&(identical(other.mute, mute) || other.mute == mute)&&(identical(other.solo, solo) || other.solo == solo));
}


@override
int get hashCode => Object.hash(runtimeType,id,name,color,mute,solo);

@override
String toString() {
  return 'UiTrackGroup(id: $id, name: $name, color: $color, mute: $mute, solo: $solo)';
}


}

/// @nodoc
abstract mixin class $UiTrackGroupCopyWith<$Res>  {
  factory $UiTrackGroupCopyWith(UiTrackGroup value, $Res Function(UiTrackGroup) _then) = _$UiTrackGroupCopyWithImpl;
@useResult
$Res call({
 int id, String name, String color, bool mute, bool solo
});




}
/// @nodoc
class _$UiTrackGroupCopyWithImpl<$Res>
    implements $UiTrackGroupCopyWith<$Res> {
  _$UiTrackGroupCopyWithImpl(this._self, this._then);

  final UiTrackGroup _self;
  final $Res Function(UiTrackGroup) _then;

/// Create a copy of UiTrackGroup
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? name = null,Object? color = null,Object? mute = null,Object? solo = null,}) {
  return _then(_self.copyWith(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,color: null == color ? _self.color : color // ignore: cast_nullable_to_non_nullable
as String,mute: null == mute ? _self.mute : mute // ignore: cast_nullable_to_non_nullable
as bool,solo: null == solo ? _self.solo : solo // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}

}


/// Adds pattern-matching-related methods to [UiTrackGroup].
extension UiTrackGroupPatterns on UiTrackGroup {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiTrackGroup value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiTrackGroup() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiTrackGroup value)  $default,){
final _that = this;
switch (_that) {
case _UiTrackGroup():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiTrackGroup value)?  $default,){
final _that = this;
switch (_that) {
case _UiTrackGroup() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int id,  String name,  String color,  bool mute,  bool solo)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiTrackGroup() when $default != null:
return $default(_that.id,_that.name,_that.color,_that.mute,_that.solo);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int id,  String name,  String color,  bool mute,  bool solo)  $default,) {final _that = this;
switch (_that) {
case _UiTrackGroup():
return $default(_that.id,_that.name,_that.color,_that.mute,_that.solo);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int id,  String name,  String color,  bool mute,  bool solo)?  $default,) {final _that = this;
switch (_that) {
case _UiTrackGroup() when $default != null:
return $default(_that.id,_that.name,_that.color,_that.mute,_that.solo);case _:
  return null;

}
}

}

/// @nodoc


class _UiTrackGroup implements UiTrackGroup {
  const _UiTrackGroup({required this.id, required this.name, required this.color, required this.mute, required this.solo});
  

@override final  int id;
@override final  String name;
@override final  String color;
@override final  bool mute;
@override final  bool solo;

/// Create a copy of UiTrackGroup
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiTrackGroupCopyWith<_UiTrackGroup> get copyWith => __$UiTrackGroupCopyWithImpl<_UiTrackGroup>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiTrackGroup&&(identical(other.id, id) || other.id == id)&&(identical(other.name, name) || other.name == name)&&(identical(other.color, color) || other.color == color)&&(identical(other.mute, mute) || other.mute == mute)&&(identical(other.solo, solo) || other.solo == solo));
}


@override
int get hashCode => Object.hash(runtimeType,id,name,color,mute,solo);

@override
String toString() {
  return 'UiTrackGroup(id: $id, name: $name, color: $color, mute: $mute, solo: $solo)';
}


}

/// @nodoc
abstract mixin class _$UiTrackGroupCopyWith<$Res> implements $UiTrackGroupCopyWith<$Res> {
  factory _$UiTrackGroupCopyWith(_UiTrackGroup value, $Res Function(_UiTrackGroup) _then) = __$UiTrackGroupCopyWithImpl;
@override @useResult
$Res call({
 int id, String name, String color, bool mute, bool solo
});




}
/// @nodoc
class __$UiTrackGroupCopyWithImpl<$Res>
    implements _$UiTrackGroupCopyWith<$Res> {
  __$UiTrackGroupCopyWithImpl(this._self, this._then);

  final _UiTrackGroup _self;
  final $Res Function(_UiTrackGroup) _then;

/// Create a copy of UiTrackGroup
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? name = null,Object? color = null,Object? mute = null,Object? solo = null,}) {
  return _then(_UiTrackGroup(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,color: null == color ? _self.color : color // ignore: cast_nullable_to_non_nullable
as String,mute: null == mute ? _self.mute : mute // ignore: cast_nullable_to_non_nullable
as bool,solo: null == solo ? _self.solo : solo // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

// dart format on
