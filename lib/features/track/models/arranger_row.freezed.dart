// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'arranger_row.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$ArrangerRow {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is ArrangerRow);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'ArrangerRow()';
}


}

/// @nodoc
class $ArrangerRowCopyWith<$Res>  {
$ArrangerRowCopyWith(ArrangerRow _, $Res Function(ArrangerRow) __);
}


/// Adds pattern-matching-related methods to [ArrangerRow].
extension ArrangerRowPatterns on ArrangerRow {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( ArrangerGroupRow value)?  group,TResult Function( ArrangerTrackRow value)?  track,required TResult orElse(),}){
final _that = this;
switch (_that) {
case ArrangerGroupRow() when group != null:
return group(_that);case ArrangerTrackRow() when track != null:
return track(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( ArrangerGroupRow value)  group,required TResult Function( ArrangerTrackRow value)  track,}){
final _that = this;
switch (_that) {
case ArrangerGroupRow():
return group(_that);case ArrangerTrackRow():
return track(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( ArrangerGroupRow value)?  group,TResult? Function( ArrangerTrackRow value)?  track,}){
final _that = this;
switch (_that) {
case ArrangerGroupRow() when group != null:
return group(_that);case ArrangerTrackRow() when track != null:
return track(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( int groupId)?  group,TResult Function( int trackId)?  track,required TResult orElse(),}) {final _that = this;
switch (_that) {
case ArrangerGroupRow() when group != null:
return group(_that.groupId);case ArrangerTrackRow() when track != null:
return track(_that.trackId);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( int groupId)  group,required TResult Function( int trackId)  track,}) {final _that = this;
switch (_that) {
case ArrangerGroupRow():
return group(_that.groupId);case ArrangerTrackRow():
return track(_that.trackId);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( int groupId)?  group,TResult? Function( int trackId)?  track,}) {final _that = this;
switch (_that) {
case ArrangerGroupRow() when group != null:
return group(_that.groupId);case ArrangerTrackRow() when track != null:
return track(_that.trackId);case _:
  return null;

}
}

}

/// @nodoc


class ArrangerGroupRow implements ArrangerRow {
  const ArrangerGroupRow(this.groupId);
  

 final  int groupId;

/// Create a copy of ArrangerRow
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ArrangerGroupRowCopyWith<ArrangerGroupRow> get copyWith => _$ArrangerGroupRowCopyWithImpl<ArrangerGroupRow>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is ArrangerGroupRow&&(identical(other.groupId, groupId) || other.groupId == groupId));
}


@override
int get hashCode => Object.hash(runtimeType,groupId);

@override
String toString() {
  return 'ArrangerRow.group(groupId: $groupId)';
}


}

/// @nodoc
abstract mixin class $ArrangerGroupRowCopyWith<$Res> implements $ArrangerRowCopyWith<$Res> {
  factory $ArrangerGroupRowCopyWith(ArrangerGroupRow value, $Res Function(ArrangerGroupRow) _then) = _$ArrangerGroupRowCopyWithImpl;
@useResult
$Res call({
 int groupId
});




}
/// @nodoc
class _$ArrangerGroupRowCopyWithImpl<$Res>
    implements $ArrangerGroupRowCopyWith<$Res> {
  _$ArrangerGroupRowCopyWithImpl(this._self, this._then);

  final ArrangerGroupRow _self;
  final $Res Function(ArrangerGroupRow) _then;

/// Create a copy of ArrangerRow
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? groupId = null,}) {
  return _then(ArrangerGroupRow(
null == groupId ? _self.groupId : groupId // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc


class ArrangerTrackRow implements ArrangerRow {
  const ArrangerTrackRow(this.trackId);
  

 final  int trackId;

/// Create a copy of ArrangerRow
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ArrangerTrackRowCopyWith<ArrangerTrackRow> get copyWith => _$ArrangerTrackRowCopyWithImpl<ArrangerTrackRow>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is ArrangerTrackRow&&(identical(other.trackId, trackId) || other.trackId == trackId));
}


@override
int get hashCode => Object.hash(runtimeType,trackId);

@override
String toString() {
  return 'ArrangerRow.track(trackId: $trackId)';
}


}

/// @nodoc
abstract mixin class $ArrangerTrackRowCopyWith<$Res> implements $ArrangerRowCopyWith<$Res> {
  factory $ArrangerTrackRowCopyWith(ArrangerTrackRow value, $Res Function(ArrangerTrackRow) _then) = _$ArrangerTrackRowCopyWithImpl;
@useResult
$Res call({
 int trackId
});




}
/// @nodoc
class _$ArrangerTrackRowCopyWithImpl<$Res>
    implements $ArrangerTrackRowCopyWith<$Res> {
  _$ArrangerTrackRowCopyWithImpl(this._self, this._then);

  final ArrangerTrackRow _self;
  final $Res Function(ArrangerTrackRow) _then;

/// Create a copy of ArrangerRow
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? trackId = null,}) {
  return _then(ArrangerTrackRow(
null == trackId ? _self.trackId : trackId // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

// dart format on
