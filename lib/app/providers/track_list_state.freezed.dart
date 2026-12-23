// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'track_list_state.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$TrackListState {

/// Selected clips grouped by track ID. A track is listed only while it has
/// selected clips.
 IMap<int, IList<int>> get selectedClips;/// Selected automation regions grouped by automation lane ID. A lane is
/// listed only while it has selected regions.
 IMap<int, IList<int>> get selectedRegions;/// The clip that should receive keyboard focus (last clicked).
 int? get focusClipId;/// Track and tick of the last timeline click. Ctrl+V pastes here.
 int? get lastClickedTrackId; int? get lastClickedTick;/// Pixel heights of individually resized arranger rows, keyed by track ID,
/// before [trackHeightScale] applies.
 IMap<int, double> get trackIdHeightMap;/// Vertical zoom of the arranger: multiplies the height of every track.
 double get trackHeightScale;/// Tracks shrunk to a title-only row. Their stored height is kept so
/// expanding restores it.
 ISet<int> get collapsedTrackIds;/// Mixer channel panel beside the track headers.
 MixerChannelPanelState get mixerChannelPanel;
/// Create a copy of TrackListState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TrackListStateCopyWith<TrackListState> get copyWith => _$TrackListStateCopyWithImpl<TrackListState>(this as TrackListState, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is TrackListState&&(identical(other.selectedClips, selectedClips) || other.selectedClips == selectedClips)&&(identical(other.selectedRegions, selectedRegions) || other.selectedRegions == selectedRegions)&&(identical(other.focusClipId, focusClipId) || other.focusClipId == focusClipId)&&(identical(other.lastClickedTrackId, lastClickedTrackId) || other.lastClickedTrackId == lastClickedTrackId)&&(identical(other.lastClickedTick, lastClickedTick) || other.lastClickedTick == lastClickedTick)&&(identical(other.trackIdHeightMap, trackIdHeightMap) || other.trackIdHeightMap == trackIdHeightMap)&&(identical(other.trackHeightScale, trackHeightScale) || other.trackHeightScale == trackHeightScale)&&const DeepCollectionEquality().equals(other.collapsedTrackIds, collapsedTrackIds)&&(identical(other.mixerChannelPanel, mixerChannelPanel) || other.mixerChannelPanel == mixerChannelPanel));
}


@override
int get hashCode => Object.hash(runtimeType,selectedClips,selectedRegions,focusClipId,lastClickedTrackId,lastClickedTick,trackIdHeightMap,trackHeightScale,const DeepCollectionEquality().hash(collapsedTrackIds),mixerChannelPanel);

@override
String toString() {
  return 'TrackListState(selectedClips: $selectedClips, selectedRegions: $selectedRegions, focusClipId: $focusClipId, lastClickedTrackId: $lastClickedTrackId, lastClickedTick: $lastClickedTick, trackIdHeightMap: $trackIdHeightMap, trackHeightScale: $trackHeightScale, collapsedTrackIds: $collapsedTrackIds, mixerChannelPanel: $mixerChannelPanel)';
}


}

/// @nodoc
abstract mixin class $TrackListStateCopyWith<$Res>  {
  factory $TrackListStateCopyWith(TrackListState value, $Res Function(TrackListState) _then) = _$TrackListStateCopyWithImpl;
@useResult
$Res call({
 IMap<int, IList<int>> selectedClips, IMap<int, IList<int>> selectedRegions, int? focusClipId, int? lastClickedTrackId, int? lastClickedTick, IMap<int, double> trackIdHeightMap, double trackHeightScale, ISet<int> collapsedTrackIds, MixerChannelPanelState mixerChannelPanel
});


$MixerChannelPanelStateCopyWith<$Res> get mixerChannelPanel;

}
/// @nodoc
class _$TrackListStateCopyWithImpl<$Res>
    implements $TrackListStateCopyWith<$Res> {
  _$TrackListStateCopyWithImpl(this._self, this._then);

  final TrackListState _self;
  final $Res Function(TrackListState) _then;

/// Create a copy of TrackListState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? selectedClips = null,Object? selectedRegions = null,Object? focusClipId = freezed,Object? lastClickedTrackId = freezed,Object? lastClickedTick = freezed,Object? trackIdHeightMap = null,Object? trackHeightScale = null,Object? collapsedTrackIds = null,Object? mixerChannelPanel = null,}) {
  return _then(_self.copyWith(
selectedClips: null == selectedClips ? _self.selectedClips : selectedClips // ignore: cast_nullable_to_non_nullable
as IMap<int, IList<int>>,selectedRegions: null == selectedRegions ? _self.selectedRegions : selectedRegions // ignore: cast_nullable_to_non_nullable
as IMap<int, IList<int>>,focusClipId: freezed == focusClipId ? _self.focusClipId : focusClipId // ignore: cast_nullable_to_non_nullable
as int?,lastClickedTrackId: freezed == lastClickedTrackId ? _self.lastClickedTrackId : lastClickedTrackId // ignore: cast_nullable_to_non_nullable
as int?,lastClickedTick: freezed == lastClickedTick ? _self.lastClickedTick : lastClickedTick // ignore: cast_nullable_to_non_nullable
as int?,trackIdHeightMap: null == trackIdHeightMap ? _self.trackIdHeightMap : trackIdHeightMap // ignore: cast_nullable_to_non_nullable
as IMap<int, double>,trackHeightScale: null == trackHeightScale ? _self.trackHeightScale : trackHeightScale // ignore: cast_nullable_to_non_nullable
as double,collapsedTrackIds: null == collapsedTrackIds ? _self.collapsedTrackIds : collapsedTrackIds // ignore: cast_nullable_to_non_nullable
as ISet<int>,mixerChannelPanel: null == mixerChannelPanel ? _self.mixerChannelPanel : mixerChannelPanel // ignore: cast_nullable_to_non_nullable
as MixerChannelPanelState,
  ));
}
/// Create a copy of TrackListState
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$MixerChannelPanelStateCopyWith<$Res> get mixerChannelPanel {
  
  return $MixerChannelPanelStateCopyWith<$Res>(_self.mixerChannelPanel, (value) {
    return _then(_self.copyWith(mixerChannelPanel: value));
  });
}
}


/// Adds pattern-matching-related methods to [TrackListState].
extension TrackListStatePatterns on TrackListState {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _TrackListState value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _TrackListState() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _TrackListState value)  $default,){
final _that = this;
switch (_that) {
case _TrackListState():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _TrackListState value)?  $default,){
final _that = this;
switch (_that) {
case _TrackListState() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( IMap<int, IList<int>> selectedClips,  IMap<int, IList<int>> selectedRegions,  int? focusClipId,  int? lastClickedTrackId,  int? lastClickedTick,  IMap<int, double> trackIdHeightMap,  double trackHeightScale,  ISet<int> collapsedTrackIds,  MixerChannelPanelState mixerChannelPanel)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _TrackListState() when $default != null:
return $default(_that.selectedClips,_that.selectedRegions,_that.focusClipId,_that.lastClickedTrackId,_that.lastClickedTick,_that.trackIdHeightMap,_that.trackHeightScale,_that.collapsedTrackIds,_that.mixerChannelPanel);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( IMap<int, IList<int>> selectedClips,  IMap<int, IList<int>> selectedRegions,  int? focusClipId,  int? lastClickedTrackId,  int? lastClickedTick,  IMap<int, double> trackIdHeightMap,  double trackHeightScale,  ISet<int> collapsedTrackIds,  MixerChannelPanelState mixerChannelPanel)  $default,) {final _that = this;
switch (_that) {
case _TrackListState():
return $default(_that.selectedClips,_that.selectedRegions,_that.focusClipId,_that.lastClickedTrackId,_that.lastClickedTick,_that.trackIdHeightMap,_that.trackHeightScale,_that.collapsedTrackIds,_that.mixerChannelPanel);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( IMap<int, IList<int>> selectedClips,  IMap<int, IList<int>> selectedRegions,  int? focusClipId,  int? lastClickedTrackId,  int? lastClickedTick,  IMap<int, double> trackIdHeightMap,  double trackHeightScale,  ISet<int> collapsedTrackIds,  MixerChannelPanelState mixerChannelPanel)?  $default,) {final _that = this;
switch (_that) {
case _TrackListState() when $default != null:
return $default(_that.selectedClips,_that.selectedRegions,_that.focusClipId,_that.lastClickedTrackId,_that.lastClickedTick,_that.trackIdHeightMap,_that.trackHeightScale,_that.collapsedTrackIds,_that.mixerChannelPanel);case _:
  return null;

}
}

}

/// @nodoc


class _TrackListState extends TrackListState {
  const _TrackListState({this.selectedClips = const IMapConst<int, IList<int>>({}), this.selectedRegions = const IMapConst<int, IList<int>>({}), this.focusClipId, this.lastClickedTrackId, this.lastClickedTick, this.trackIdHeightMap = const IMapConst<int, double>({}), this.trackHeightScale = 1.0, this.collapsedTrackIds = const ISetConst<int>({}), this.mixerChannelPanel = const MixerChannelPanelState()}): super._();
  

/// Selected clips grouped by track ID. A track is listed only while it has
/// selected clips.
@override@JsonKey() final  IMap<int, IList<int>> selectedClips;
/// Selected automation regions grouped by automation lane ID. A lane is
/// listed only while it has selected regions.
@override@JsonKey() final  IMap<int, IList<int>> selectedRegions;
/// The clip that should receive keyboard focus (last clicked).
@override final  int? focusClipId;
/// Track and tick of the last timeline click. Ctrl+V pastes here.
@override final  int? lastClickedTrackId;
@override final  int? lastClickedTick;
/// Pixel heights of individually resized arranger rows, keyed by track ID,
/// before [trackHeightScale] applies.
@override@JsonKey() final  IMap<int, double> trackIdHeightMap;
/// Vertical zoom of the arranger: multiplies the height of every track.
@override@JsonKey() final  double trackHeightScale;
/// Tracks shrunk to a title-only row. Their stored height is kept so
/// expanding restores it.
@override@JsonKey() final  ISet<int> collapsedTrackIds;
/// Mixer channel panel beside the track headers.
@override@JsonKey() final  MixerChannelPanelState mixerChannelPanel;

/// Create a copy of TrackListState
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$TrackListStateCopyWith<_TrackListState> get copyWith => __$TrackListStateCopyWithImpl<_TrackListState>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _TrackListState&&(identical(other.selectedClips, selectedClips) || other.selectedClips == selectedClips)&&(identical(other.selectedRegions, selectedRegions) || other.selectedRegions == selectedRegions)&&(identical(other.focusClipId, focusClipId) || other.focusClipId == focusClipId)&&(identical(other.lastClickedTrackId, lastClickedTrackId) || other.lastClickedTrackId == lastClickedTrackId)&&(identical(other.lastClickedTick, lastClickedTick) || other.lastClickedTick == lastClickedTick)&&(identical(other.trackIdHeightMap, trackIdHeightMap) || other.trackIdHeightMap == trackIdHeightMap)&&(identical(other.trackHeightScale, trackHeightScale) || other.trackHeightScale == trackHeightScale)&&const DeepCollectionEquality().equals(other.collapsedTrackIds, collapsedTrackIds)&&(identical(other.mixerChannelPanel, mixerChannelPanel) || other.mixerChannelPanel == mixerChannelPanel));
}


@override
int get hashCode => Object.hash(runtimeType,selectedClips,selectedRegions,focusClipId,lastClickedTrackId,lastClickedTick,trackIdHeightMap,trackHeightScale,const DeepCollectionEquality().hash(collapsedTrackIds),mixerChannelPanel);

@override
String toString() {
  return 'TrackListState(selectedClips: $selectedClips, selectedRegions: $selectedRegions, focusClipId: $focusClipId, lastClickedTrackId: $lastClickedTrackId, lastClickedTick: $lastClickedTick, trackIdHeightMap: $trackIdHeightMap, trackHeightScale: $trackHeightScale, collapsedTrackIds: $collapsedTrackIds, mixerChannelPanel: $mixerChannelPanel)';
}


}

/// @nodoc
abstract mixin class _$TrackListStateCopyWith<$Res> implements $TrackListStateCopyWith<$Res> {
  factory _$TrackListStateCopyWith(_TrackListState value, $Res Function(_TrackListState) _then) = __$TrackListStateCopyWithImpl;
@override @useResult
$Res call({
 IMap<int, IList<int>> selectedClips, IMap<int, IList<int>> selectedRegions, int? focusClipId, int? lastClickedTrackId, int? lastClickedTick, IMap<int, double> trackIdHeightMap, double trackHeightScale, ISet<int> collapsedTrackIds, MixerChannelPanelState mixerChannelPanel
});


@override $MixerChannelPanelStateCopyWith<$Res> get mixerChannelPanel;

}
/// @nodoc
class __$TrackListStateCopyWithImpl<$Res>
    implements _$TrackListStateCopyWith<$Res> {
  __$TrackListStateCopyWithImpl(this._self, this._then);

  final _TrackListState _self;
  final $Res Function(_TrackListState) _then;

/// Create a copy of TrackListState
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? selectedClips = null,Object? selectedRegions = null,Object? focusClipId = freezed,Object? lastClickedTrackId = freezed,Object? lastClickedTick = freezed,Object? trackIdHeightMap = null,Object? trackHeightScale = null,Object? collapsedTrackIds = null,Object? mixerChannelPanel = null,}) {
  return _then(_TrackListState(
selectedClips: null == selectedClips ? _self.selectedClips : selectedClips // ignore: cast_nullable_to_non_nullable
as IMap<int, IList<int>>,selectedRegions: null == selectedRegions ? _self.selectedRegions : selectedRegions // ignore: cast_nullable_to_non_nullable
as IMap<int, IList<int>>,focusClipId: freezed == focusClipId ? _self.focusClipId : focusClipId // ignore: cast_nullable_to_non_nullable
as int?,lastClickedTrackId: freezed == lastClickedTrackId ? _self.lastClickedTrackId : lastClickedTrackId // ignore: cast_nullable_to_non_nullable
as int?,lastClickedTick: freezed == lastClickedTick ? _self.lastClickedTick : lastClickedTick // ignore: cast_nullable_to_non_nullable
as int?,trackIdHeightMap: null == trackIdHeightMap ? _self.trackIdHeightMap : trackIdHeightMap // ignore: cast_nullable_to_non_nullable
as IMap<int, double>,trackHeightScale: null == trackHeightScale ? _self.trackHeightScale : trackHeightScale // ignore: cast_nullable_to_non_nullable
as double,collapsedTrackIds: null == collapsedTrackIds ? _self.collapsedTrackIds : collapsedTrackIds // ignore: cast_nullable_to_non_nullable
as ISet<int>,mixerChannelPanel: null == mixerChannelPanel ? _self.mixerChannelPanel : mixerChannelPanel // ignore: cast_nullable_to_non_nullable
as MixerChannelPanelState,
  ));
}

/// Create a copy of TrackListState
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$MixerChannelPanelStateCopyWith<$Res> get mixerChannelPanel {
  
  return $MixerChannelPanelStateCopyWith<$Res>(_self.mixerChannelPanel, (value) {
    return _then(_self.copyWith(mixerChannelPanel: value));
  });
}
}

// dart format on
