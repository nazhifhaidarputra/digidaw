// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'session.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$UiClipCloneError {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiClipCloneError);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'UiClipCloneError()';
}


}

/// @nodoc
class $UiClipCloneErrorCopyWith<$Res>  {
$UiClipCloneErrorCopyWith(UiClipCloneError _, $Res Function(UiClipCloneError) __);
}


/// Adds pattern-matching-related methods to [UiClipCloneError].
extension UiClipCloneErrorPatterns on UiClipCloneError {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( UiClipCloneError_OtherLanes value)?  otherLanes,TResult Function( UiClipCloneError_Failed value)?  failed,required TResult orElse(),}){
final _that = this;
switch (_that) {
case UiClipCloneError_OtherLanes() when otherLanes != null:
return otherLanes(_that);case UiClipCloneError_Failed() when failed != null:
return failed(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( UiClipCloneError_OtherLanes value)  otherLanes,required TResult Function( UiClipCloneError_Failed value)  failed,}){
final _that = this;
switch (_that) {
case UiClipCloneError_OtherLanes():
return otherLanes(_that);case UiClipCloneError_Failed():
return failed(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( UiClipCloneError_OtherLanes value)?  otherLanes,TResult? Function( UiClipCloneError_Failed value)?  failed,}){
final _that = this;
switch (_that) {
case UiClipCloneError_OtherLanes() when otherLanes != null:
return otherLanes(_that);case UiClipCloneError_Failed() when failed != null:
return failed(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  otherLanes,TResult Function( String field0)?  failed,required TResult orElse(),}) {final _that = this;
switch (_that) {
case UiClipCloneError_OtherLanes() when otherLanes != null:
return otherLanes();case UiClipCloneError_Failed() when failed != null:
return failed(_that.field0);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  otherLanes,required TResult Function( String field0)  failed,}) {final _that = this;
switch (_that) {
case UiClipCloneError_OtherLanes():
return otherLanes();case UiClipCloneError_Failed():
return failed(_that.field0);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  otherLanes,TResult? Function( String field0)?  failed,}) {final _that = this;
switch (_that) {
case UiClipCloneError_OtherLanes() when otherLanes != null:
return otherLanes();case UiClipCloneError_Failed() when failed != null:
return failed(_that.field0);case _:
  return null;

}
}

}

/// @nodoc


class UiClipCloneError_OtherLanes extends UiClipCloneError {
  const UiClipCloneError_OtherLanes(): super._();
  






@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiClipCloneError_OtherLanes);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'UiClipCloneError.otherLanes()';
}


}




/// @nodoc


class UiClipCloneError_Failed extends UiClipCloneError {
  const UiClipCloneError_Failed(this.field0): super._();
  

 final  String field0;

/// Create a copy of UiClipCloneError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiClipCloneError_FailedCopyWith<UiClipCloneError_Failed> get copyWith => _$UiClipCloneError_FailedCopyWithImpl<UiClipCloneError_Failed>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiClipCloneError_Failed&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode => Object.hash(runtimeType,field0);

@override
String toString() {
  return 'UiClipCloneError.failed(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $UiClipCloneError_FailedCopyWith<$Res> implements $UiClipCloneErrorCopyWith<$Res> {
  factory $UiClipCloneError_FailedCopyWith(UiClipCloneError_Failed value, $Res Function(UiClipCloneError_Failed) _then) = _$UiClipCloneError_FailedCopyWithImpl;
@useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$UiClipCloneError_FailedCopyWithImpl<$Res>
    implements $UiClipCloneError_FailedCopyWith<$Res> {
  _$UiClipCloneError_FailedCopyWithImpl(this._self, this._then);

  final UiClipCloneError_Failed _self;
  final $Res Function(UiClipCloneError_Failed) _then;

/// Create a copy of UiClipCloneError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(UiClipCloneError_Failed(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc
mixin _$UiClipboardContent {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiClipboardContent);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'UiClipboardContent()';
}


}

/// @nodoc
class $UiClipboardContentCopyWith<$Res>  {
$UiClipboardContentCopyWith(UiClipboardContent _, $Res Function(UiClipboardContent) __);
}


/// Adds pattern-matching-related methods to [UiClipboardContent].
extension UiClipboardContentPatterns on UiClipboardContent {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( UiClipboardContent_Empty value)?  empty,TResult Function( UiClipboardContent_Notes value)?  notes,TResult Function( UiClipboardContent_Clips value)?  clips,required TResult orElse(),}){
final _that = this;
switch (_that) {
case UiClipboardContent_Empty() when empty != null:
return empty(_that);case UiClipboardContent_Notes() when notes != null:
return notes(_that);case UiClipboardContent_Clips() when clips != null:
return clips(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( UiClipboardContent_Empty value)  empty,required TResult Function( UiClipboardContent_Notes value)  notes,required TResult Function( UiClipboardContent_Clips value)  clips,}){
final _that = this;
switch (_that) {
case UiClipboardContent_Empty():
return empty(_that);case UiClipboardContent_Notes():
return notes(_that);case UiClipboardContent_Clips():
return clips(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( UiClipboardContent_Empty value)?  empty,TResult? Function( UiClipboardContent_Notes value)?  notes,TResult? Function( UiClipboardContent_Clips value)?  clips,}){
final _that = this;
switch (_that) {
case UiClipboardContent_Empty() when empty != null:
return empty(_that);case UiClipboardContent_Notes() when notes != null:
return notes(_that);case UiClipboardContent_Clips() when clips != null:
return clips(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  empty,TResult Function( List<UiNote> field0)?  notes,TResult Function( List<UiClip> field0)?  clips,required TResult orElse(),}) {final _that = this;
switch (_that) {
case UiClipboardContent_Empty() when empty != null:
return empty();case UiClipboardContent_Notes() when notes != null:
return notes(_that.field0);case UiClipboardContent_Clips() when clips != null:
return clips(_that.field0);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  empty,required TResult Function( List<UiNote> field0)  notes,required TResult Function( List<UiClip> field0)  clips,}) {final _that = this;
switch (_that) {
case UiClipboardContent_Empty():
return empty();case UiClipboardContent_Notes():
return notes(_that.field0);case UiClipboardContent_Clips():
return clips(_that.field0);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  empty,TResult? Function( List<UiNote> field0)?  notes,TResult? Function( List<UiClip> field0)?  clips,}) {final _that = this;
switch (_that) {
case UiClipboardContent_Empty() when empty != null:
return empty();case UiClipboardContent_Notes() when notes != null:
return notes(_that.field0);case UiClipboardContent_Clips() when clips != null:
return clips(_that.field0);case _:
  return null;

}
}

}

/// @nodoc


class UiClipboardContent_Empty extends UiClipboardContent {
  const UiClipboardContent_Empty(): super._();
  






@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiClipboardContent_Empty);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'UiClipboardContent.empty()';
}


}




/// @nodoc


class UiClipboardContent_Notes extends UiClipboardContent {
  const UiClipboardContent_Notes(final  List<UiNote> field0): _field0 = field0,super._();
  

 final  List<UiNote> _field0;
 List<UiNote> get field0 {
  if (_field0 is EqualUnmodifiableListView) return _field0;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_field0);
}


/// Create a copy of UiClipboardContent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiClipboardContent_NotesCopyWith<UiClipboardContent_Notes> get copyWith => _$UiClipboardContent_NotesCopyWithImpl<UiClipboardContent_Notes>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiClipboardContent_Notes&&const DeepCollectionEquality().equals(other._field0, _field0));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(_field0));

@override
String toString() {
  return 'UiClipboardContent.notes(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $UiClipboardContent_NotesCopyWith<$Res> implements $UiClipboardContentCopyWith<$Res> {
  factory $UiClipboardContent_NotesCopyWith(UiClipboardContent_Notes value, $Res Function(UiClipboardContent_Notes) _then) = _$UiClipboardContent_NotesCopyWithImpl;
@useResult
$Res call({
 List<UiNote> field0
});




}
/// @nodoc
class _$UiClipboardContent_NotesCopyWithImpl<$Res>
    implements $UiClipboardContent_NotesCopyWith<$Res> {
  _$UiClipboardContent_NotesCopyWithImpl(this._self, this._then);

  final UiClipboardContent_Notes _self;
  final $Res Function(UiClipboardContent_Notes) _then;

/// Create a copy of UiClipboardContent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(UiClipboardContent_Notes(
null == field0 ? _self._field0 : field0 // ignore: cast_nullable_to_non_nullable
as List<UiNote>,
  ));
}


}

/// @nodoc


class UiClipboardContent_Clips extends UiClipboardContent {
  const UiClipboardContent_Clips(final  List<UiClip> field0): _field0 = field0,super._();
  

 final  List<UiClip> _field0;
 List<UiClip> get field0 {
  if (_field0 is EqualUnmodifiableListView) return _field0;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_field0);
}


/// Create a copy of UiClipboardContent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiClipboardContent_ClipsCopyWith<UiClipboardContent_Clips> get copyWith => _$UiClipboardContent_ClipsCopyWithImpl<UiClipboardContent_Clips>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiClipboardContent_Clips&&const DeepCollectionEquality().equals(other._field0, _field0));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(_field0));

@override
String toString() {
  return 'UiClipboardContent.clips(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $UiClipboardContent_ClipsCopyWith<$Res> implements $UiClipboardContentCopyWith<$Res> {
  factory $UiClipboardContent_ClipsCopyWith(UiClipboardContent_Clips value, $Res Function(UiClipboardContent_Clips) _then) = _$UiClipboardContent_ClipsCopyWithImpl;
@useResult
$Res call({
 List<UiClip> field0
});




}
/// @nodoc
class _$UiClipboardContent_ClipsCopyWithImpl<$Res>
    implements $UiClipboardContent_ClipsCopyWith<$Res> {
  _$UiClipboardContent_ClipsCopyWithImpl(this._self, this._then);

  final UiClipboardContent_Clips _self;
  final $Res Function(UiClipboardContent_Clips) _then;

/// Create a copy of UiClipboardContent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(UiClipboardContent_Clips(
null == field0 ? _self._field0 : field0 // ignore: cast_nullable_to_non_nullable
as List<UiClip>,
  ));
}


}

/// @nodoc
mixin _$UiLaneClips {

 int get trackId; List<UiClip> get clips;
/// Create a copy of UiLaneClips
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiLaneClipsCopyWith<UiLaneClips> get copyWith => _$UiLaneClipsCopyWithImpl<UiLaneClips>(this as UiLaneClips, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiLaneClips&&(identical(other.trackId, trackId) || other.trackId == trackId)&&const DeepCollectionEquality().equals(other.clips, clips));
}


@override
int get hashCode => Object.hash(runtimeType,trackId,const DeepCollectionEquality().hash(clips));

@override
String toString() {
  return 'UiLaneClips(trackId: $trackId, clips: $clips)';
}


}

/// @nodoc
abstract mixin class $UiLaneClipsCopyWith<$Res>  {
  factory $UiLaneClipsCopyWith(UiLaneClips value, $Res Function(UiLaneClips) _then) = _$UiLaneClipsCopyWithImpl;
@useResult
$Res call({
 int trackId, List<UiClip> clips
});




}
/// @nodoc
class _$UiLaneClipsCopyWithImpl<$Res>
    implements $UiLaneClipsCopyWith<$Res> {
  _$UiLaneClipsCopyWithImpl(this._self, this._then);

  final UiLaneClips _self;
  final $Res Function(UiLaneClips) _then;

/// Create a copy of UiLaneClips
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? trackId = null,Object? clips = null,}) {
  return _then(_self.copyWith(
trackId: null == trackId ? _self.trackId : trackId // ignore: cast_nullable_to_non_nullable
as int,clips: null == clips ? _self.clips : clips // ignore: cast_nullable_to_non_nullable
as List<UiClip>,
  ));
}

}


/// Adds pattern-matching-related methods to [UiLaneClips].
extension UiLaneClipsPatterns on UiLaneClips {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiLaneClips value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiLaneClips() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiLaneClips value)  $default,){
final _that = this;
switch (_that) {
case _UiLaneClips():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiLaneClips value)?  $default,){
final _that = this;
switch (_that) {
case _UiLaneClips() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int trackId,  List<UiClip> clips)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiLaneClips() when $default != null:
return $default(_that.trackId,_that.clips);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int trackId,  List<UiClip> clips)  $default,) {final _that = this;
switch (_that) {
case _UiLaneClips():
return $default(_that.trackId,_that.clips);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int trackId,  List<UiClip> clips)?  $default,) {final _that = this;
switch (_that) {
case _UiLaneClips() when $default != null:
return $default(_that.trackId,_that.clips);case _:
  return null;

}
}

}

/// @nodoc


class _UiLaneClips implements UiLaneClips {
  const _UiLaneClips({required this.trackId, required final  List<UiClip> clips}): _clips = clips;
  

@override final  int trackId;
 final  List<UiClip> _clips;
@override List<UiClip> get clips {
  if (_clips is EqualUnmodifiableListView) return _clips;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_clips);
}


/// Create a copy of UiLaneClips
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiLaneClipsCopyWith<_UiLaneClips> get copyWith => __$UiLaneClipsCopyWithImpl<_UiLaneClips>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiLaneClips&&(identical(other.trackId, trackId) || other.trackId == trackId)&&const DeepCollectionEquality().equals(other._clips, _clips));
}


@override
int get hashCode => Object.hash(runtimeType,trackId,const DeepCollectionEquality().hash(_clips));

@override
String toString() {
  return 'UiLaneClips(trackId: $trackId, clips: $clips)';
}


}

/// @nodoc
abstract mixin class _$UiLaneClipsCopyWith<$Res> implements $UiLaneClipsCopyWith<$Res> {
  factory _$UiLaneClipsCopyWith(_UiLaneClips value, $Res Function(_UiLaneClips) _then) = __$UiLaneClipsCopyWithImpl;
@override @useResult
$Res call({
 int trackId, List<UiClip> clips
});




}
/// @nodoc
class __$UiLaneClipsCopyWithImpl<$Res>
    implements _$UiLaneClipsCopyWith<$Res> {
  __$UiLaneClipsCopyWithImpl(this._self, this._then);

  final _UiLaneClips _self;
  final $Res Function(_UiLaneClips) _then;

/// Create a copy of UiLaneClips
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? trackId = null,Object? clips = null,}) {
  return _then(_UiLaneClips(
trackId: null == trackId ? _self.trackId : trackId // ignore: cast_nullable_to_non_nullable
as int,clips: null == clips ? _self._clips : clips // ignore: cast_nullable_to_non_nullable
as List<UiClip>,
  ));
}


}

// dart format on
