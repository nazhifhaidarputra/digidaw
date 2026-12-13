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
mixin _$UiKeyHelper {

 UiNoteKey get root; String get scaleId; int get pitchClassMask;
/// Create a copy of UiKeyHelper
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiKeyHelperCopyWith<UiKeyHelper> get copyWith => _$UiKeyHelperCopyWithImpl<UiKeyHelper>(this as UiKeyHelper, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiKeyHelper&&(identical(other.root, root) || other.root == root)&&(identical(other.scaleId, scaleId) || other.scaleId == scaleId)&&(identical(other.pitchClassMask, pitchClassMask) || other.pitchClassMask == pitchClassMask));
}


@override
int get hashCode => Object.hash(runtimeType,root,scaleId,pitchClassMask);

@override
String toString() {
  return 'UiKeyHelper(root: $root, scaleId: $scaleId, pitchClassMask: $pitchClassMask)';
}


}

/// @nodoc
abstract mixin class $UiKeyHelperCopyWith<$Res>  {
  factory $UiKeyHelperCopyWith(UiKeyHelper value, $Res Function(UiKeyHelper) _then) = _$UiKeyHelperCopyWithImpl;
@useResult
$Res call({
 UiNoteKey root, String scaleId, int pitchClassMask
});




}
/// @nodoc
class _$UiKeyHelperCopyWithImpl<$Res>
    implements $UiKeyHelperCopyWith<$Res> {
  _$UiKeyHelperCopyWithImpl(this._self, this._then);

  final UiKeyHelper _self;
  final $Res Function(UiKeyHelper) _then;

/// Create a copy of UiKeyHelper
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? root = null,Object? scaleId = null,Object? pitchClassMask = null,}) {
  return _then(_self.copyWith(
root: null == root ? _self.root : root // ignore: cast_nullable_to_non_nullable
as UiNoteKey,scaleId: null == scaleId ? _self.scaleId : scaleId // ignore: cast_nullable_to_non_nullable
as String,pitchClassMask: null == pitchClassMask ? _self.pitchClassMask : pitchClassMask // ignore: cast_nullable_to_non_nullable
as int,
  ));
}

}


/// Adds pattern-matching-related methods to [UiKeyHelper].
extension UiKeyHelperPatterns on UiKeyHelper {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiKeyHelper value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiKeyHelper() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiKeyHelper value)  $default,){
final _that = this;
switch (_that) {
case _UiKeyHelper():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiKeyHelper value)?  $default,){
final _that = this;
switch (_that) {
case _UiKeyHelper() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( UiNoteKey root,  String scaleId,  int pitchClassMask)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiKeyHelper() when $default != null:
return $default(_that.root,_that.scaleId,_that.pitchClassMask);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( UiNoteKey root,  String scaleId,  int pitchClassMask)  $default,) {final _that = this;
switch (_that) {
case _UiKeyHelper():
return $default(_that.root,_that.scaleId,_that.pitchClassMask);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( UiNoteKey root,  String scaleId,  int pitchClassMask)?  $default,) {final _that = this;
switch (_that) {
case _UiKeyHelper() when $default != null:
return $default(_that.root,_that.scaleId,_that.pitchClassMask);case _:
  return null;

}
}

}

/// @nodoc


class _UiKeyHelper implements UiKeyHelper {
  const _UiKeyHelper({required this.root, required this.scaleId, required this.pitchClassMask});
  

@override final  UiNoteKey root;
@override final  String scaleId;
@override final  int pitchClassMask;

/// Create a copy of UiKeyHelper
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiKeyHelperCopyWith<_UiKeyHelper> get copyWith => __$UiKeyHelperCopyWithImpl<_UiKeyHelper>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiKeyHelper&&(identical(other.root, root) || other.root == root)&&(identical(other.scaleId, scaleId) || other.scaleId == scaleId)&&(identical(other.pitchClassMask, pitchClassMask) || other.pitchClassMask == pitchClassMask));
}


@override
int get hashCode => Object.hash(runtimeType,root,scaleId,pitchClassMask);

@override
String toString() {
  return 'UiKeyHelper(root: $root, scaleId: $scaleId, pitchClassMask: $pitchClassMask)';
}


}

/// @nodoc
abstract mixin class _$UiKeyHelperCopyWith<$Res> implements $UiKeyHelperCopyWith<$Res> {
  factory _$UiKeyHelperCopyWith(_UiKeyHelper value, $Res Function(_UiKeyHelper) _then) = __$UiKeyHelperCopyWithImpl;
@override @useResult
$Res call({
 UiNoteKey root, String scaleId, int pitchClassMask
});




}
/// @nodoc
class __$UiKeyHelperCopyWithImpl<$Res>
    implements _$UiKeyHelperCopyWith<$Res> {
  __$UiKeyHelperCopyWithImpl(this._self, this._then);

  final _UiKeyHelper _self;
  final $Res Function(_UiKeyHelper) _then;

/// Create a copy of UiKeyHelper
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? root = null,Object? scaleId = null,Object? pitchClassMask = null,}) {
  return _then(_UiKeyHelper(
root: null == root ? _self.root : root // ignore: cast_nullable_to_non_nullable
as UiNoteKey,scaleId: null == scaleId ? _self.scaleId : scaleId // ignore: cast_nullable_to_non_nullable
as String,pitchClassMask: null == pitchClassMask ? _self.pitchClassMask : pitchClassMask // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc
mixin _$UiScale {

 String get id; String get name; int get noteCount;
/// Create a copy of UiScale
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiScaleCopyWith<UiScale> get copyWith => _$UiScaleCopyWithImpl<UiScale>(this as UiScale, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiScale&&(identical(other.id, id) || other.id == id)&&(identical(other.name, name) || other.name == name)&&(identical(other.noteCount, noteCount) || other.noteCount == noteCount));
}


@override
int get hashCode => Object.hash(runtimeType,id,name,noteCount);

@override
String toString() {
  return 'UiScale(id: $id, name: $name, noteCount: $noteCount)';
}


}

/// @nodoc
abstract mixin class $UiScaleCopyWith<$Res>  {
  factory $UiScaleCopyWith(UiScale value, $Res Function(UiScale) _then) = _$UiScaleCopyWithImpl;
@useResult
$Res call({
 String id, String name, int noteCount
});




}
/// @nodoc
class _$UiScaleCopyWithImpl<$Res>
    implements $UiScaleCopyWith<$Res> {
  _$UiScaleCopyWithImpl(this._self, this._then);

  final UiScale _self;
  final $Res Function(UiScale) _then;

/// Create a copy of UiScale
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? name = null,Object? noteCount = null,}) {
  return _then(_self.copyWith(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as String,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,noteCount: null == noteCount ? _self.noteCount : noteCount // ignore: cast_nullable_to_non_nullable
as int,
  ));
}

}


/// Adds pattern-matching-related methods to [UiScale].
extension UiScalePatterns on UiScale {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiScale value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiScale() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiScale value)  $default,){
final _that = this;
switch (_that) {
case _UiScale():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiScale value)?  $default,){
final _that = this;
switch (_that) {
case _UiScale() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String id,  String name,  int noteCount)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiScale() when $default != null:
return $default(_that.id,_that.name,_that.noteCount);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String id,  String name,  int noteCount)  $default,) {final _that = this;
switch (_that) {
case _UiScale():
return $default(_that.id,_that.name,_that.noteCount);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String id,  String name,  int noteCount)?  $default,) {final _that = this;
switch (_that) {
case _UiScale() when $default != null:
return $default(_that.id,_that.name,_that.noteCount);case _:
  return null;

}
}

}

/// @nodoc


class _UiScale implements UiScale {
  const _UiScale({required this.id, required this.name, required this.noteCount});
  

@override final  String id;
@override final  String name;
@override final  int noteCount;

/// Create a copy of UiScale
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiScaleCopyWith<_UiScale> get copyWith => __$UiScaleCopyWithImpl<_UiScale>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiScale&&(identical(other.id, id) || other.id == id)&&(identical(other.name, name) || other.name == name)&&(identical(other.noteCount, noteCount) || other.noteCount == noteCount));
}


@override
int get hashCode => Object.hash(runtimeType,id,name,noteCount);

@override
String toString() {
  return 'UiScale(id: $id, name: $name, noteCount: $noteCount)';
}


}

/// @nodoc
abstract mixin class _$UiScaleCopyWith<$Res> implements $UiScaleCopyWith<$Res> {
  factory _$UiScaleCopyWith(_UiScale value, $Res Function(_UiScale) _then) = __$UiScaleCopyWithImpl;
@override @useResult
$Res call({
 String id, String name, int noteCount
});




}
/// @nodoc
class __$UiScaleCopyWithImpl<$Res>
    implements _$UiScaleCopyWith<$Res> {
  __$UiScaleCopyWithImpl(this._self, this._then);

  final _UiScale _self;
  final $Res Function(_UiScale) _then;

/// Create a copy of UiScale
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? name = null,Object? noteCount = null,}) {
  return _then(_UiScale(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as String,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,noteCount: null == noteCount ? _self.noteCount : noteCount // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

// dart format on
