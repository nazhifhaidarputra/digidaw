// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'wavi.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$UiWaviCatalog {

 List<UiWaviPreset> get presets; List<UiWaviEffectKind> get effects; List<String> get impulses; List<String> get sources; List<UiWaviDestination> get destinations;
/// Create a copy of UiWaviCatalog
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviCatalogCopyWith<UiWaviCatalog> get copyWith => _$UiWaviCatalogCopyWithImpl<UiWaviCatalog>(this as UiWaviCatalog, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviCatalog&&const DeepCollectionEquality().equals(other.presets, presets)&&const DeepCollectionEquality().equals(other.effects, effects)&&const DeepCollectionEquality().equals(other.impulses, impulses)&&const DeepCollectionEquality().equals(other.sources, sources)&&const DeepCollectionEquality().equals(other.destinations, destinations));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(presets),const DeepCollectionEquality().hash(effects),const DeepCollectionEquality().hash(impulses),const DeepCollectionEquality().hash(sources),const DeepCollectionEquality().hash(destinations));

@override
String toString() {
  return 'UiWaviCatalog(presets: $presets, effects: $effects, impulses: $impulses, sources: $sources, destinations: $destinations)';
}


}

/// @nodoc
abstract mixin class $UiWaviCatalogCopyWith<$Res>  {
  factory $UiWaviCatalogCopyWith(UiWaviCatalog value, $Res Function(UiWaviCatalog) _then) = _$UiWaviCatalogCopyWithImpl;
@useResult
$Res call({
 List<UiWaviPreset> presets, List<UiWaviEffectKind> effects, List<String> impulses, List<String> sources, List<UiWaviDestination> destinations
});




}
/// @nodoc
class _$UiWaviCatalogCopyWithImpl<$Res>
    implements $UiWaviCatalogCopyWith<$Res> {
  _$UiWaviCatalogCopyWithImpl(this._self, this._then);

  final UiWaviCatalog _self;
  final $Res Function(UiWaviCatalog) _then;

/// Create a copy of UiWaviCatalog
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? presets = null,Object? effects = null,Object? impulses = null,Object? sources = null,Object? destinations = null,}) {
  return _then(_self.copyWith(
presets: null == presets ? _self.presets : presets // ignore: cast_nullable_to_non_nullable
as List<UiWaviPreset>,effects: null == effects ? _self.effects : effects // ignore: cast_nullable_to_non_nullable
as List<UiWaviEffectKind>,impulses: null == impulses ? _self.impulses : impulses // ignore: cast_nullable_to_non_nullable
as List<String>,sources: null == sources ? _self.sources : sources // ignore: cast_nullable_to_non_nullable
as List<String>,destinations: null == destinations ? _self.destinations : destinations // ignore: cast_nullable_to_non_nullable
as List<UiWaviDestination>,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviCatalog].
extension UiWaviCatalogPatterns on UiWaviCatalog {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviCatalog value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviCatalog() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviCatalog value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviCatalog():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviCatalog value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviCatalog() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( List<UiWaviPreset> presets,  List<UiWaviEffectKind> effects,  List<String> impulses,  List<String> sources,  List<UiWaviDestination> destinations)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviCatalog() when $default != null:
return $default(_that.presets,_that.effects,_that.impulses,_that.sources,_that.destinations);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( List<UiWaviPreset> presets,  List<UiWaviEffectKind> effects,  List<String> impulses,  List<String> sources,  List<UiWaviDestination> destinations)  $default,) {final _that = this;
switch (_that) {
case _UiWaviCatalog():
return $default(_that.presets,_that.effects,_that.impulses,_that.sources,_that.destinations);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( List<UiWaviPreset> presets,  List<UiWaviEffectKind> effects,  List<String> impulses,  List<String> sources,  List<UiWaviDestination> destinations)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviCatalog() when $default != null:
return $default(_that.presets,_that.effects,_that.impulses,_that.sources,_that.destinations);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviCatalog implements UiWaviCatalog {
  const _UiWaviCatalog({required final  List<UiWaviPreset> presets, required final  List<UiWaviEffectKind> effects, required final  List<String> impulses, required final  List<String> sources, required final  List<UiWaviDestination> destinations}): _presets = presets,_effects = effects,_impulses = impulses,_sources = sources,_destinations = destinations;
  

 final  List<UiWaviPreset> _presets;
@override List<UiWaviPreset> get presets {
  if (_presets is EqualUnmodifiableListView) return _presets;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_presets);
}

 final  List<UiWaviEffectKind> _effects;
@override List<UiWaviEffectKind> get effects {
  if (_effects is EqualUnmodifiableListView) return _effects;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_effects);
}

 final  List<String> _impulses;
@override List<String> get impulses {
  if (_impulses is EqualUnmodifiableListView) return _impulses;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_impulses);
}

 final  List<String> _sources;
@override List<String> get sources {
  if (_sources is EqualUnmodifiableListView) return _sources;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_sources);
}

 final  List<UiWaviDestination> _destinations;
@override List<UiWaviDestination> get destinations {
  if (_destinations is EqualUnmodifiableListView) return _destinations;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_destinations);
}


/// Create a copy of UiWaviCatalog
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviCatalogCopyWith<_UiWaviCatalog> get copyWith => __$UiWaviCatalogCopyWithImpl<_UiWaviCatalog>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviCatalog&&const DeepCollectionEquality().equals(other._presets, _presets)&&const DeepCollectionEquality().equals(other._effects, _effects)&&const DeepCollectionEquality().equals(other._impulses, _impulses)&&const DeepCollectionEquality().equals(other._sources, _sources)&&const DeepCollectionEquality().equals(other._destinations, _destinations));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(_presets),const DeepCollectionEquality().hash(_effects),const DeepCollectionEquality().hash(_impulses),const DeepCollectionEquality().hash(_sources),const DeepCollectionEquality().hash(_destinations));

@override
String toString() {
  return 'UiWaviCatalog(presets: $presets, effects: $effects, impulses: $impulses, sources: $sources, destinations: $destinations)';
}


}

/// @nodoc
abstract mixin class _$UiWaviCatalogCopyWith<$Res> implements $UiWaviCatalogCopyWith<$Res> {
  factory _$UiWaviCatalogCopyWith(_UiWaviCatalog value, $Res Function(_UiWaviCatalog) _then) = __$UiWaviCatalogCopyWithImpl;
@override @useResult
$Res call({
 List<UiWaviPreset> presets, List<UiWaviEffectKind> effects, List<String> impulses, List<String> sources, List<UiWaviDestination> destinations
});




}
/// @nodoc
class __$UiWaviCatalogCopyWithImpl<$Res>
    implements _$UiWaviCatalogCopyWith<$Res> {
  __$UiWaviCatalogCopyWithImpl(this._self, this._then);

  final _UiWaviCatalog _self;
  final $Res Function(_UiWaviCatalog) _then;

/// Create a copy of UiWaviCatalog
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? presets = null,Object? effects = null,Object? impulses = null,Object? sources = null,Object? destinations = null,}) {
  return _then(_UiWaviCatalog(
presets: null == presets ? _self._presets : presets // ignore: cast_nullable_to_non_nullable
as List<UiWaviPreset>,effects: null == effects ? _self._effects : effects // ignore: cast_nullable_to_non_nullable
as List<UiWaviEffectKind>,impulses: null == impulses ? _self._impulses : impulses // ignore: cast_nullable_to_non_nullable
as List<String>,sources: null == sources ? _self._sources : sources // ignore: cast_nullable_to_non_nullable
as List<String>,destinations: null == destinations ? _self._destinations : destinations // ignore: cast_nullable_to_non_nullable
as List<UiWaviDestination>,
  ));
}


}

/// @nodoc
mixin _$UiWaviChain {

 List<UiWaviEffect> get effects; Uint32List get order;
/// Create a copy of UiWaviChain
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviChainCopyWith<UiWaviChain> get copyWith => _$UiWaviChainCopyWithImpl<UiWaviChain>(this as UiWaviChain, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviChain&&const DeepCollectionEquality().equals(other.effects, effects)&&const DeepCollectionEquality().equals(other.order, order));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(effects),const DeepCollectionEquality().hash(order));

@override
String toString() {
  return 'UiWaviChain(effects: $effects, order: $order)';
}


}

/// @nodoc
abstract mixin class $UiWaviChainCopyWith<$Res>  {
  factory $UiWaviChainCopyWith(UiWaviChain value, $Res Function(UiWaviChain) _then) = _$UiWaviChainCopyWithImpl;
@useResult
$Res call({
 List<UiWaviEffect> effects, Uint32List order
});




}
/// @nodoc
class _$UiWaviChainCopyWithImpl<$Res>
    implements $UiWaviChainCopyWith<$Res> {
  _$UiWaviChainCopyWithImpl(this._self, this._then);

  final UiWaviChain _self;
  final $Res Function(UiWaviChain) _then;

/// Create a copy of UiWaviChain
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? effects = null,Object? order = null,}) {
  return _then(_self.copyWith(
effects: null == effects ? _self.effects : effects // ignore: cast_nullable_to_non_nullable
as List<UiWaviEffect>,order: null == order ? _self.order : order // ignore: cast_nullable_to_non_nullable
as Uint32List,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviChain].
extension UiWaviChainPatterns on UiWaviChain {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviChain value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviChain() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviChain value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviChain():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviChain value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviChain() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( List<UiWaviEffect> effects,  Uint32List order)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviChain() when $default != null:
return $default(_that.effects,_that.order);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( List<UiWaviEffect> effects,  Uint32List order)  $default,) {final _that = this;
switch (_that) {
case _UiWaviChain():
return $default(_that.effects,_that.order);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( List<UiWaviEffect> effects,  Uint32List order)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviChain() when $default != null:
return $default(_that.effects,_that.order);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviChain implements UiWaviChain {
  const _UiWaviChain({required final  List<UiWaviEffect> effects, required this.order}): _effects = effects;
  

 final  List<UiWaviEffect> _effects;
@override List<UiWaviEffect> get effects {
  if (_effects is EqualUnmodifiableListView) return _effects;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_effects);
}

@override final  Uint32List order;

/// Create a copy of UiWaviChain
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviChainCopyWith<_UiWaviChain> get copyWith => __$UiWaviChainCopyWithImpl<_UiWaviChain>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviChain&&const DeepCollectionEquality().equals(other._effects, _effects)&&const DeepCollectionEquality().equals(other.order, order));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(_effects),const DeepCollectionEquality().hash(order));

@override
String toString() {
  return 'UiWaviChain(effects: $effects, order: $order)';
}


}

/// @nodoc
abstract mixin class _$UiWaviChainCopyWith<$Res> implements $UiWaviChainCopyWith<$Res> {
  factory _$UiWaviChainCopyWith(_UiWaviChain value, $Res Function(_UiWaviChain) _then) = __$UiWaviChainCopyWithImpl;
@override @useResult
$Res call({
 List<UiWaviEffect> effects, Uint32List order
});




}
/// @nodoc
class __$UiWaviChainCopyWithImpl<$Res>
    implements _$UiWaviChainCopyWith<$Res> {
  __$UiWaviChainCopyWithImpl(this._self, this._then);

  final _UiWaviChain _self;
  final $Res Function(_UiWaviChain) _then;

/// Create a copy of UiWaviChain
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? effects = null,Object? order = null,}) {
  return _then(_UiWaviChain(
effects: null == effects ? _self._effects : effects // ignore: cast_nullable_to_non_nullable
as List<UiWaviEffect>,order: null == order ? _self.order : order // ignore: cast_nullable_to_non_nullable
as Uint32List,
  ));
}


}

/// @nodoc
mixin _$UiWaviClip {

 double get beats; List<UiWaviNote> get notes;
/// Create a copy of UiWaviClip
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviClipCopyWith<UiWaviClip> get copyWith => _$UiWaviClipCopyWithImpl<UiWaviClip>(this as UiWaviClip, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviClip&&(identical(other.beats, beats) || other.beats == beats)&&const DeepCollectionEquality().equals(other.notes, notes));
}


@override
int get hashCode => Object.hash(runtimeType,beats,const DeepCollectionEquality().hash(notes));

@override
String toString() {
  return 'UiWaviClip(beats: $beats, notes: $notes)';
}


}

/// @nodoc
abstract mixin class $UiWaviClipCopyWith<$Res>  {
  factory $UiWaviClipCopyWith(UiWaviClip value, $Res Function(UiWaviClip) _then) = _$UiWaviClipCopyWithImpl;
@useResult
$Res call({
 double beats, List<UiWaviNote> notes
});




}
/// @nodoc
class _$UiWaviClipCopyWithImpl<$Res>
    implements $UiWaviClipCopyWith<$Res> {
  _$UiWaviClipCopyWithImpl(this._self, this._then);

  final UiWaviClip _self;
  final $Res Function(UiWaviClip) _then;

/// Create a copy of UiWaviClip
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? beats = null,Object? notes = null,}) {
  return _then(_self.copyWith(
beats: null == beats ? _self.beats : beats // ignore: cast_nullable_to_non_nullable
as double,notes: null == notes ? _self.notes : notes // ignore: cast_nullable_to_non_nullable
as List<UiWaviNote>,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviClip].
extension UiWaviClipPatterns on UiWaviClip {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviClip value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviClip() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviClip value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviClip():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviClip value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviClip() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( double beats,  List<UiWaviNote> notes)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviClip() when $default != null:
return $default(_that.beats,_that.notes);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( double beats,  List<UiWaviNote> notes)  $default,) {final _that = this;
switch (_that) {
case _UiWaviClip():
return $default(_that.beats,_that.notes);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( double beats,  List<UiWaviNote> notes)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviClip() when $default != null:
return $default(_that.beats,_that.notes);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviClip implements UiWaviClip {
  const _UiWaviClip({required this.beats, required final  List<UiWaviNote> notes}): _notes = notes;
  

@override final  double beats;
 final  List<UiWaviNote> _notes;
@override List<UiWaviNote> get notes {
  if (_notes is EqualUnmodifiableListView) return _notes;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_notes);
}


/// Create a copy of UiWaviClip
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviClipCopyWith<_UiWaviClip> get copyWith => __$UiWaviClipCopyWithImpl<_UiWaviClip>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviClip&&(identical(other.beats, beats) || other.beats == beats)&&const DeepCollectionEquality().equals(other._notes, _notes));
}


@override
int get hashCode => Object.hash(runtimeType,beats,const DeepCollectionEquality().hash(_notes));

@override
String toString() {
  return 'UiWaviClip(beats: $beats, notes: $notes)';
}


}

/// @nodoc
abstract mixin class _$UiWaviClipCopyWith<$Res> implements $UiWaviClipCopyWith<$Res> {
  factory _$UiWaviClipCopyWith(_UiWaviClip value, $Res Function(_UiWaviClip) _then) = __$UiWaviClipCopyWithImpl;
@override @useResult
$Res call({
 double beats, List<UiWaviNote> notes
});




}
/// @nodoc
class __$UiWaviClipCopyWithImpl<$Res>
    implements _$UiWaviClipCopyWith<$Res> {
  __$UiWaviClipCopyWithImpl(this._self, this._then);

  final _UiWaviClip _self;
  final $Res Function(_UiWaviClip) _then;

/// Create a copy of UiWaviClip
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? beats = null,Object? notes = null,}) {
  return _then(_UiWaviClip(
beats: null == beats ? _self.beats : beats // ignore: cast_nullable_to_non_nullable
as double,notes: null == notes ? _self._notes : notes // ignore: cast_nullable_to_non_nullable
as List<UiWaviNote>,
  ));
}


}

/// @nodoc
mixin _$UiWaviDestination {

 int get index; String get name; int get paramId;
/// Create a copy of UiWaviDestination
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviDestinationCopyWith<UiWaviDestination> get copyWith => _$UiWaviDestinationCopyWithImpl<UiWaviDestination>(this as UiWaviDestination, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviDestination&&(identical(other.index, index) || other.index == index)&&(identical(other.name, name) || other.name == name)&&(identical(other.paramId, paramId) || other.paramId == paramId));
}


@override
int get hashCode => Object.hash(runtimeType,index,name,paramId);

@override
String toString() {
  return 'UiWaviDestination(index: $index, name: $name, paramId: $paramId)';
}


}

/// @nodoc
abstract mixin class $UiWaviDestinationCopyWith<$Res>  {
  factory $UiWaviDestinationCopyWith(UiWaviDestination value, $Res Function(UiWaviDestination) _then) = _$UiWaviDestinationCopyWithImpl;
@useResult
$Res call({
 int index, String name, int paramId
});




}
/// @nodoc
class _$UiWaviDestinationCopyWithImpl<$Res>
    implements $UiWaviDestinationCopyWith<$Res> {
  _$UiWaviDestinationCopyWithImpl(this._self, this._then);

  final UiWaviDestination _self;
  final $Res Function(UiWaviDestination) _then;

/// Create a copy of UiWaviDestination
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? index = null,Object? name = null,Object? paramId = null,}) {
  return _then(_self.copyWith(
index: null == index ? _self.index : index // ignore: cast_nullable_to_non_nullable
as int,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,paramId: null == paramId ? _self.paramId : paramId // ignore: cast_nullable_to_non_nullable
as int,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviDestination].
extension UiWaviDestinationPatterns on UiWaviDestination {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviDestination value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviDestination() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviDestination value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviDestination():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviDestination value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviDestination() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int index,  String name,  int paramId)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviDestination() when $default != null:
return $default(_that.index,_that.name,_that.paramId);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int index,  String name,  int paramId)  $default,) {final _that = this;
switch (_that) {
case _UiWaviDestination():
return $default(_that.index,_that.name,_that.paramId);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int index,  String name,  int paramId)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviDestination() when $default != null:
return $default(_that.index,_that.name,_that.paramId);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviDestination implements UiWaviDestination {
  const _UiWaviDestination({required this.index, required this.name, required this.paramId});
  

@override final  int index;
@override final  String name;
@override final  int paramId;

/// Create a copy of UiWaviDestination
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviDestinationCopyWith<_UiWaviDestination> get copyWith => __$UiWaviDestinationCopyWithImpl<_UiWaviDestination>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviDestination&&(identical(other.index, index) || other.index == index)&&(identical(other.name, name) || other.name == name)&&(identical(other.paramId, paramId) || other.paramId == paramId));
}


@override
int get hashCode => Object.hash(runtimeType,index,name,paramId);

@override
String toString() {
  return 'UiWaviDestination(index: $index, name: $name, paramId: $paramId)';
}


}

/// @nodoc
abstract mixin class _$UiWaviDestinationCopyWith<$Res> implements $UiWaviDestinationCopyWith<$Res> {
  factory _$UiWaviDestinationCopyWith(_UiWaviDestination value, $Res Function(_UiWaviDestination) _then) = __$UiWaviDestinationCopyWithImpl;
@override @useResult
$Res call({
 int index, String name, int paramId
});




}
/// @nodoc
class __$UiWaviDestinationCopyWithImpl<$Res>
    implements _$UiWaviDestinationCopyWith<$Res> {
  __$UiWaviDestinationCopyWithImpl(this._self, this._then);

  final _UiWaviDestination _self;
  final $Res Function(_UiWaviDestination) _then;

/// Create a copy of UiWaviDestination
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? index = null,Object? name = null,Object? paramId = null,}) {
  return _then(_UiWaviDestination(
index: null == index ? _self.index : index // ignore: cast_nullable_to_non_nullable
as int,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,paramId: null == paramId ? _self.paramId : paramId // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc
mixin _$UiWaviEffect {

 int get kind; int get splitPart; int get impulse; int? get impulseSource;
/// Create a copy of UiWaviEffect
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviEffectCopyWith<UiWaviEffect> get copyWith => _$UiWaviEffectCopyWithImpl<UiWaviEffect>(this as UiWaviEffect, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviEffect&&(identical(other.kind, kind) || other.kind == kind)&&(identical(other.splitPart, splitPart) || other.splitPart == splitPart)&&(identical(other.impulse, impulse) || other.impulse == impulse)&&(identical(other.impulseSource, impulseSource) || other.impulseSource == impulseSource));
}


@override
int get hashCode => Object.hash(runtimeType,kind,splitPart,impulse,impulseSource);

@override
String toString() {
  return 'UiWaviEffect(kind: $kind, splitPart: $splitPart, impulse: $impulse, impulseSource: $impulseSource)';
}


}

/// @nodoc
abstract mixin class $UiWaviEffectCopyWith<$Res>  {
  factory $UiWaviEffectCopyWith(UiWaviEffect value, $Res Function(UiWaviEffect) _then) = _$UiWaviEffectCopyWithImpl;
@useResult
$Res call({
 int kind, int splitPart, int impulse, int? impulseSource
});




}
/// @nodoc
class _$UiWaviEffectCopyWithImpl<$Res>
    implements $UiWaviEffectCopyWith<$Res> {
  _$UiWaviEffectCopyWithImpl(this._self, this._then);

  final UiWaviEffect _self;
  final $Res Function(UiWaviEffect) _then;

/// Create a copy of UiWaviEffect
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? kind = null,Object? splitPart = null,Object? impulse = null,Object? impulseSource = freezed,}) {
  return _then(_self.copyWith(
kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as int,splitPart: null == splitPart ? _self.splitPart : splitPart // ignore: cast_nullable_to_non_nullable
as int,impulse: null == impulse ? _self.impulse : impulse // ignore: cast_nullable_to_non_nullable
as int,impulseSource: freezed == impulseSource ? _self.impulseSource : impulseSource // ignore: cast_nullable_to_non_nullable
as int?,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviEffect].
extension UiWaviEffectPatterns on UiWaviEffect {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviEffect value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviEffect() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviEffect value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviEffect():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviEffect value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviEffect() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int kind,  int splitPart,  int impulse,  int? impulseSource)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviEffect() when $default != null:
return $default(_that.kind,_that.splitPart,_that.impulse,_that.impulseSource);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int kind,  int splitPart,  int impulse,  int? impulseSource)  $default,) {final _that = this;
switch (_that) {
case _UiWaviEffect():
return $default(_that.kind,_that.splitPart,_that.impulse,_that.impulseSource);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int kind,  int splitPart,  int impulse,  int? impulseSource)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviEffect() when $default != null:
return $default(_that.kind,_that.splitPart,_that.impulse,_that.impulseSource);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviEffect implements UiWaviEffect {
  const _UiWaviEffect({required this.kind, required this.splitPart, required this.impulse, this.impulseSource});
  

@override final  int kind;
@override final  int splitPart;
@override final  int impulse;
@override final  int? impulseSource;

/// Create a copy of UiWaviEffect
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviEffectCopyWith<_UiWaviEffect> get copyWith => __$UiWaviEffectCopyWithImpl<_UiWaviEffect>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviEffect&&(identical(other.kind, kind) || other.kind == kind)&&(identical(other.splitPart, splitPart) || other.splitPart == splitPart)&&(identical(other.impulse, impulse) || other.impulse == impulse)&&(identical(other.impulseSource, impulseSource) || other.impulseSource == impulseSource));
}


@override
int get hashCode => Object.hash(runtimeType,kind,splitPart,impulse,impulseSource);

@override
String toString() {
  return 'UiWaviEffect(kind: $kind, splitPart: $splitPart, impulse: $impulse, impulseSource: $impulseSource)';
}


}

/// @nodoc
abstract mixin class _$UiWaviEffectCopyWith<$Res> implements $UiWaviEffectCopyWith<$Res> {
  factory _$UiWaviEffectCopyWith(_UiWaviEffect value, $Res Function(_UiWaviEffect) _then) = __$UiWaviEffectCopyWithImpl;
@override @useResult
$Res call({
 int kind, int splitPart, int impulse, int? impulseSource
});




}
/// @nodoc
class __$UiWaviEffectCopyWithImpl<$Res>
    implements _$UiWaviEffectCopyWith<$Res> {
  __$UiWaviEffectCopyWithImpl(this._self, this._then);

  final _UiWaviEffect _self;
  final $Res Function(_UiWaviEffect) _then;

/// Create a copy of UiWaviEffect
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? kind = null,Object? splitPart = null,Object? impulse = null,Object? impulseSource = freezed,}) {
  return _then(_UiWaviEffect(
kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as int,splitPart: null == splitPart ? _self.splitPart : splitPart // ignore: cast_nullable_to_non_nullable
as int,impulse: null == impulse ? _self.impulse : impulse // ignore: cast_nullable_to_non_nullable
as int,impulseSource: freezed == impulseSource ? _self.impulseSource : impulseSource // ignore: cast_nullable_to_non_nullable
as int?,
  ));
}


}

/// @nodoc
mixin _$UiWaviEffectKind {

 String get name; List<UiWaviKnob> get knobs; List<String> get parts;
/// Create a copy of UiWaviEffectKind
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviEffectKindCopyWith<UiWaviEffectKind> get copyWith => _$UiWaviEffectKindCopyWithImpl<UiWaviEffectKind>(this as UiWaviEffectKind, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviEffectKind&&(identical(other.name, name) || other.name == name)&&const DeepCollectionEquality().equals(other.knobs, knobs)&&const DeepCollectionEquality().equals(other.parts, parts));
}


@override
int get hashCode => Object.hash(runtimeType,name,const DeepCollectionEquality().hash(knobs),const DeepCollectionEquality().hash(parts));

@override
String toString() {
  return 'UiWaviEffectKind(name: $name, knobs: $knobs, parts: $parts)';
}


}

/// @nodoc
abstract mixin class $UiWaviEffectKindCopyWith<$Res>  {
  factory $UiWaviEffectKindCopyWith(UiWaviEffectKind value, $Res Function(UiWaviEffectKind) _then) = _$UiWaviEffectKindCopyWithImpl;
@useResult
$Res call({
 String name, List<UiWaviKnob> knobs, List<String> parts
});




}
/// @nodoc
class _$UiWaviEffectKindCopyWithImpl<$Res>
    implements $UiWaviEffectKindCopyWith<$Res> {
  _$UiWaviEffectKindCopyWithImpl(this._self, this._then);

  final UiWaviEffectKind _self;
  final $Res Function(UiWaviEffectKind) _then;

/// Create a copy of UiWaviEffectKind
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? name = null,Object? knobs = null,Object? parts = null,}) {
  return _then(_self.copyWith(
name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,knobs: null == knobs ? _self.knobs : knobs // ignore: cast_nullable_to_non_nullable
as List<UiWaviKnob>,parts: null == parts ? _self.parts : parts // ignore: cast_nullable_to_non_nullable
as List<String>,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviEffectKind].
extension UiWaviEffectKindPatterns on UiWaviEffectKind {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviEffectKind value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviEffectKind() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviEffectKind value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviEffectKind():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviEffectKind value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviEffectKind() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String name,  List<UiWaviKnob> knobs,  List<String> parts)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviEffectKind() when $default != null:
return $default(_that.name,_that.knobs,_that.parts);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String name,  List<UiWaviKnob> knobs,  List<String> parts)  $default,) {final _that = this;
switch (_that) {
case _UiWaviEffectKind():
return $default(_that.name,_that.knobs,_that.parts);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String name,  List<UiWaviKnob> knobs,  List<String> parts)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviEffectKind() when $default != null:
return $default(_that.name,_that.knobs,_that.parts);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviEffectKind implements UiWaviEffectKind {
  const _UiWaviEffectKind({required this.name, required final  List<UiWaviKnob> knobs, required final  List<String> parts}): _knobs = knobs,_parts = parts;
  

@override final  String name;
 final  List<UiWaviKnob> _knobs;
@override List<UiWaviKnob> get knobs {
  if (_knobs is EqualUnmodifiableListView) return _knobs;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_knobs);
}

 final  List<String> _parts;
@override List<String> get parts {
  if (_parts is EqualUnmodifiableListView) return _parts;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_parts);
}


/// Create a copy of UiWaviEffectKind
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviEffectKindCopyWith<_UiWaviEffectKind> get copyWith => __$UiWaviEffectKindCopyWithImpl<_UiWaviEffectKind>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviEffectKind&&(identical(other.name, name) || other.name == name)&&const DeepCollectionEquality().equals(other._knobs, _knobs)&&const DeepCollectionEquality().equals(other._parts, _parts));
}


@override
int get hashCode => Object.hash(runtimeType,name,const DeepCollectionEquality().hash(_knobs),const DeepCollectionEquality().hash(_parts));

@override
String toString() {
  return 'UiWaviEffectKind(name: $name, knobs: $knobs, parts: $parts)';
}


}

/// @nodoc
abstract mixin class _$UiWaviEffectKindCopyWith<$Res> implements $UiWaviEffectKindCopyWith<$Res> {
  factory _$UiWaviEffectKindCopyWith(_UiWaviEffectKind value, $Res Function(_UiWaviEffectKind) _then) = __$UiWaviEffectKindCopyWithImpl;
@override @useResult
$Res call({
 String name, List<UiWaviKnob> knobs, List<String> parts
});




}
/// @nodoc
class __$UiWaviEffectKindCopyWithImpl<$Res>
    implements _$UiWaviEffectKindCopyWith<$Res> {
  __$UiWaviEffectKindCopyWithImpl(this._self, this._then);

  final _UiWaviEffectKind _self;
  final $Res Function(_UiWaviEffectKind) _then;

/// Create a copy of UiWaviEffectKind
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? name = null,Object? knobs = null,Object? parts = null,}) {
  return _then(_UiWaviEffectKind(
name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,knobs: null == knobs ? _self._knobs : knobs // ignore: cast_nullable_to_non_nullable
as List<UiWaviKnob>,parts: null == parts ? _self._parts : parts // ignore: cast_nullable_to_non_nullable
as List<String>,
  ));
}


}

/// @nodoc
mixin _$UiWaviFrame {

 Float32List get samples; Float32List get harmonics;
/// Create a copy of UiWaviFrame
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviFrameCopyWith<UiWaviFrame> get copyWith => _$UiWaviFrameCopyWithImpl<UiWaviFrame>(this as UiWaviFrame, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviFrame&&const DeepCollectionEquality().equals(other.samples, samples)&&const DeepCollectionEquality().equals(other.harmonics, harmonics));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(samples),const DeepCollectionEquality().hash(harmonics));

@override
String toString() {
  return 'UiWaviFrame(samples: $samples, harmonics: $harmonics)';
}


}

/// @nodoc
abstract mixin class $UiWaviFrameCopyWith<$Res>  {
  factory $UiWaviFrameCopyWith(UiWaviFrame value, $Res Function(UiWaviFrame) _then) = _$UiWaviFrameCopyWithImpl;
@useResult
$Res call({
 Float32List samples, Float32List harmonics
});




}
/// @nodoc
class _$UiWaviFrameCopyWithImpl<$Res>
    implements $UiWaviFrameCopyWith<$Res> {
  _$UiWaviFrameCopyWithImpl(this._self, this._then);

  final UiWaviFrame _self;
  final $Res Function(UiWaviFrame) _then;

/// Create a copy of UiWaviFrame
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? samples = null,Object? harmonics = null,}) {
  return _then(_self.copyWith(
samples: null == samples ? _self.samples : samples // ignore: cast_nullable_to_non_nullable
as Float32List,harmonics: null == harmonics ? _self.harmonics : harmonics // ignore: cast_nullable_to_non_nullable
as Float32List,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviFrame].
extension UiWaviFramePatterns on UiWaviFrame {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviFrame value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviFrame() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviFrame value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviFrame():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviFrame value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviFrame() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( Float32List samples,  Float32List harmonics)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviFrame() when $default != null:
return $default(_that.samples,_that.harmonics);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( Float32List samples,  Float32List harmonics)  $default,) {final _that = this;
switch (_that) {
case _UiWaviFrame():
return $default(_that.samples,_that.harmonics);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( Float32List samples,  Float32List harmonics)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviFrame() when $default != null:
return $default(_that.samples,_that.harmonics);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviFrame implements UiWaviFrame {
  const _UiWaviFrame({required this.samples, required this.harmonics});
  

@override final  Float32List samples;
@override final  Float32List harmonics;

/// Create a copy of UiWaviFrame
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviFrameCopyWith<_UiWaviFrame> get copyWith => __$UiWaviFrameCopyWithImpl<_UiWaviFrame>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviFrame&&const DeepCollectionEquality().equals(other.samples, samples)&&const DeepCollectionEquality().equals(other.harmonics, harmonics));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(samples),const DeepCollectionEquality().hash(harmonics));

@override
String toString() {
  return 'UiWaviFrame(samples: $samples, harmonics: $harmonics)';
}


}

/// @nodoc
abstract mixin class _$UiWaviFrameCopyWith<$Res> implements $UiWaviFrameCopyWith<$Res> {
  factory _$UiWaviFrameCopyWith(_UiWaviFrame value, $Res Function(_UiWaviFrame) _then) = __$UiWaviFrameCopyWithImpl;
@override @useResult
$Res call({
 Float32List samples, Float32List harmonics
});




}
/// @nodoc
class __$UiWaviFrameCopyWithImpl<$Res>
    implements _$UiWaviFrameCopyWith<$Res> {
  __$UiWaviFrameCopyWithImpl(this._self, this._then);

  final _UiWaviFrame _self;
  final $Res Function(_UiWaviFrame) _then;

/// Create a copy of UiWaviFrame
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? samples = null,Object? harmonics = null,}) {
  return _then(_UiWaviFrame(
samples: null == samples ? _self.samples : samples // ignore: cast_nullable_to_non_nullable
as Float32List,harmonics: null == harmonics ? _self.harmonics : harmonics // ignore: cast_nullable_to_non_nullable
as Float32List,
  ));
}


}

/// @nodoc
mixin _$UiWaviKnob {

 String get name; String get unit; UiWaviScale get scale;
/// Create a copy of UiWaviKnob
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviKnobCopyWith<UiWaviKnob> get copyWith => _$UiWaviKnobCopyWithImpl<UiWaviKnob>(this as UiWaviKnob, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviKnob&&(identical(other.name, name) || other.name == name)&&(identical(other.unit, unit) || other.unit == unit)&&(identical(other.scale, scale) || other.scale == scale));
}


@override
int get hashCode => Object.hash(runtimeType,name,unit,scale);

@override
String toString() {
  return 'UiWaviKnob(name: $name, unit: $unit, scale: $scale)';
}


}

/// @nodoc
abstract mixin class $UiWaviKnobCopyWith<$Res>  {
  factory $UiWaviKnobCopyWith(UiWaviKnob value, $Res Function(UiWaviKnob) _then) = _$UiWaviKnobCopyWithImpl;
@useResult
$Res call({
 String name, String unit, UiWaviScale scale
});


$UiWaviScaleCopyWith<$Res> get scale;

}
/// @nodoc
class _$UiWaviKnobCopyWithImpl<$Res>
    implements $UiWaviKnobCopyWith<$Res> {
  _$UiWaviKnobCopyWithImpl(this._self, this._then);

  final UiWaviKnob _self;
  final $Res Function(UiWaviKnob) _then;

/// Create a copy of UiWaviKnob
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? name = null,Object? unit = null,Object? scale = null,}) {
  return _then(_self.copyWith(
name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,unit: null == unit ? _self.unit : unit // ignore: cast_nullable_to_non_nullable
as String,scale: null == scale ? _self.scale : scale // ignore: cast_nullable_to_non_nullable
as UiWaviScale,
  ));
}
/// Create a copy of UiWaviKnob
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$UiWaviScaleCopyWith<$Res> get scale {
  
  return $UiWaviScaleCopyWith<$Res>(_self.scale, (value) {
    return _then(_self.copyWith(scale: value));
  });
}
}


/// Adds pattern-matching-related methods to [UiWaviKnob].
extension UiWaviKnobPatterns on UiWaviKnob {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviKnob value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviKnob() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviKnob value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviKnob():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviKnob value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviKnob() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String name,  String unit,  UiWaviScale scale)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviKnob() when $default != null:
return $default(_that.name,_that.unit,_that.scale);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String name,  String unit,  UiWaviScale scale)  $default,) {final _that = this;
switch (_that) {
case _UiWaviKnob():
return $default(_that.name,_that.unit,_that.scale);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String name,  String unit,  UiWaviScale scale)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviKnob() when $default != null:
return $default(_that.name,_that.unit,_that.scale);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviKnob implements UiWaviKnob {
  const _UiWaviKnob({required this.name, required this.unit, required this.scale});
  

@override final  String name;
@override final  String unit;
@override final  UiWaviScale scale;

/// Create a copy of UiWaviKnob
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviKnobCopyWith<_UiWaviKnob> get copyWith => __$UiWaviKnobCopyWithImpl<_UiWaviKnob>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviKnob&&(identical(other.name, name) || other.name == name)&&(identical(other.unit, unit) || other.unit == unit)&&(identical(other.scale, scale) || other.scale == scale));
}


@override
int get hashCode => Object.hash(runtimeType,name,unit,scale);

@override
String toString() {
  return 'UiWaviKnob(name: $name, unit: $unit, scale: $scale)';
}


}

/// @nodoc
abstract mixin class _$UiWaviKnobCopyWith<$Res> implements $UiWaviKnobCopyWith<$Res> {
  factory _$UiWaviKnobCopyWith(_UiWaviKnob value, $Res Function(_UiWaviKnob) _then) = __$UiWaviKnobCopyWithImpl;
@override @useResult
$Res call({
 String name, String unit, UiWaviScale scale
});


@override $UiWaviScaleCopyWith<$Res> get scale;

}
/// @nodoc
class __$UiWaviKnobCopyWithImpl<$Res>
    implements _$UiWaviKnobCopyWith<$Res> {
  __$UiWaviKnobCopyWithImpl(this._self, this._then);

  final _UiWaviKnob _self;
  final $Res Function(_UiWaviKnob) _then;

/// Create a copy of UiWaviKnob
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? name = null,Object? unit = null,Object? scale = null,}) {
  return _then(_UiWaviKnob(
name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,unit: null == unit ? _self.unit : unit // ignore: cast_nullable_to_non_nullable
as String,scale: null == scale ? _self.scale : scale // ignore: cast_nullable_to_non_nullable
as UiWaviScale,
  ));
}

/// Create a copy of UiWaviKnob
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$UiWaviScaleCopyWith<$Res> get scale {
  
  return $UiWaviScaleCopyWith<$Res>(_self.scale, (value) {
    return _then(_self.copyWith(scale: value));
  });
}
}

/// @nodoc
mixin _$UiWaviLfo {

 List<UiWaviPoint> get shape; List<UiWaviPoint> get path;
/// Create a copy of UiWaviLfo
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviLfoCopyWith<UiWaviLfo> get copyWith => _$UiWaviLfoCopyWithImpl<UiWaviLfo>(this as UiWaviLfo, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviLfo&&const DeepCollectionEquality().equals(other.shape, shape)&&const DeepCollectionEquality().equals(other.path, path));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(shape),const DeepCollectionEquality().hash(path));

@override
String toString() {
  return 'UiWaviLfo(shape: $shape, path: $path)';
}


}

/// @nodoc
abstract mixin class $UiWaviLfoCopyWith<$Res>  {
  factory $UiWaviLfoCopyWith(UiWaviLfo value, $Res Function(UiWaviLfo) _then) = _$UiWaviLfoCopyWithImpl;
@useResult
$Res call({
 List<UiWaviPoint> shape, List<UiWaviPoint> path
});




}
/// @nodoc
class _$UiWaviLfoCopyWithImpl<$Res>
    implements $UiWaviLfoCopyWith<$Res> {
  _$UiWaviLfoCopyWithImpl(this._self, this._then);

  final UiWaviLfo _self;
  final $Res Function(UiWaviLfo) _then;

/// Create a copy of UiWaviLfo
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? shape = null,Object? path = null,}) {
  return _then(_self.copyWith(
shape: null == shape ? _self.shape : shape // ignore: cast_nullable_to_non_nullable
as List<UiWaviPoint>,path: null == path ? _self.path : path // ignore: cast_nullable_to_non_nullable
as List<UiWaviPoint>,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviLfo].
extension UiWaviLfoPatterns on UiWaviLfo {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviLfo value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviLfo() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviLfo value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviLfo():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviLfo value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviLfo() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( List<UiWaviPoint> shape,  List<UiWaviPoint> path)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviLfo() when $default != null:
return $default(_that.shape,_that.path);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( List<UiWaviPoint> shape,  List<UiWaviPoint> path)  $default,) {final _that = this;
switch (_that) {
case _UiWaviLfo():
return $default(_that.shape,_that.path);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( List<UiWaviPoint> shape,  List<UiWaviPoint> path)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviLfo() when $default != null:
return $default(_that.shape,_that.path);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviLfo implements UiWaviLfo {
  const _UiWaviLfo({required final  List<UiWaviPoint> shape, required final  List<UiWaviPoint> path}): _shape = shape,_path = path;
  

 final  List<UiWaviPoint> _shape;
@override List<UiWaviPoint> get shape {
  if (_shape is EqualUnmodifiableListView) return _shape;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_shape);
}

 final  List<UiWaviPoint> _path;
@override List<UiWaviPoint> get path {
  if (_path is EqualUnmodifiableListView) return _path;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_path);
}


/// Create a copy of UiWaviLfo
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviLfoCopyWith<_UiWaviLfo> get copyWith => __$UiWaviLfoCopyWithImpl<_UiWaviLfo>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviLfo&&const DeepCollectionEquality().equals(other._shape, _shape)&&const DeepCollectionEquality().equals(other._path, _path));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(_shape),const DeepCollectionEquality().hash(_path));

@override
String toString() {
  return 'UiWaviLfo(shape: $shape, path: $path)';
}


}

/// @nodoc
abstract mixin class _$UiWaviLfoCopyWith<$Res> implements $UiWaviLfoCopyWith<$Res> {
  factory _$UiWaviLfoCopyWith(_UiWaviLfo value, $Res Function(_UiWaviLfo) _then) = __$UiWaviLfoCopyWithImpl;
@override @useResult
$Res call({
 List<UiWaviPoint> shape, List<UiWaviPoint> path
});




}
/// @nodoc
class __$UiWaviLfoCopyWithImpl<$Res>
    implements _$UiWaviLfoCopyWith<$Res> {
  __$UiWaviLfoCopyWithImpl(this._self, this._then);

  final _UiWaviLfo _self;
  final $Res Function(_UiWaviLfo) _then;

/// Create a copy of UiWaviLfo
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? shape = null,Object? path = null,}) {
  return _then(_UiWaviLfo(
shape: null == shape ? _self._shape : shape // ignore: cast_nullable_to_non_nullable
as List<UiWaviPoint>,path: null == path ? _self._path : path // ignore: cast_nullable_to_non_nullable
as List<UiWaviPoint>,
  ));
}


}

/// @nodoc
mixin _$UiWaviNote {

 double get beat; double get beats; int get key; int get velocity;
/// Create a copy of UiWaviNote
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviNoteCopyWith<UiWaviNote> get copyWith => _$UiWaviNoteCopyWithImpl<UiWaviNote>(this as UiWaviNote, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviNote&&(identical(other.beat, beat) || other.beat == beat)&&(identical(other.beats, beats) || other.beats == beats)&&(identical(other.key, key) || other.key == key)&&(identical(other.velocity, velocity) || other.velocity == velocity));
}


@override
int get hashCode => Object.hash(runtimeType,beat,beats,key,velocity);

@override
String toString() {
  return 'UiWaviNote(beat: $beat, beats: $beats, key: $key, velocity: $velocity)';
}


}

/// @nodoc
abstract mixin class $UiWaviNoteCopyWith<$Res>  {
  factory $UiWaviNoteCopyWith(UiWaviNote value, $Res Function(UiWaviNote) _then) = _$UiWaviNoteCopyWithImpl;
@useResult
$Res call({
 double beat, double beats, int key, int velocity
});




}
/// @nodoc
class _$UiWaviNoteCopyWithImpl<$Res>
    implements $UiWaviNoteCopyWith<$Res> {
  _$UiWaviNoteCopyWithImpl(this._self, this._then);

  final UiWaviNote _self;
  final $Res Function(UiWaviNote) _then;

/// Create a copy of UiWaviNote
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? beat = null,Object? beats = null,Object? key = null,Object? velocity = null,}) {
  return _then(_self.copyWith(
beat: null == beat ? _self.beat : beat // ignore: cast_nullable_to_non_nullable
as double,beats: null == beats ? _self.beats : beats // ignore: cast_nullable_to_non_nullable
as double,key: null == key ? _self.key : key // ignore: cast_nullable_to_non_nullable
as int,velocity: null == velocity ? _self.velocity : velocity // ignore: cast_nullable_to_non_nullable
as int,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviNote].
extension UiWaviNotePatterns on UiWaviNote {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviNote value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviNote() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviNote value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviNote():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviNote value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviNote() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( double beat,  double beats,  int key,  int velocity)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviNote() when $default != null:
return $default(_that.beat,_that.beats,_that.key,_that.velocity);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( double beat,  double beats,  int key,  int velocity)  $default,) {final _that = this;
switch (_that) {
case _UiWaviNote():
return $default(_that.beat,_that.beats,_that.key,_that.velocity);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( double beat,  double beats,  int key,  int velocity)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviNote() when $default != null:
return $default(_that.beat,_that.beats,_that.key,_that.velocity);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviNote implements UiWaviNote {
  const _UiWaviNote({required this.beat, required this.beats, required this.key, required this.velocity});
  

@override final  double beat;
@override final  double beats;
@override final  int key;
@override final  int velocity;

/// Create a copy of UiWaviNote
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviNoteCopyWith<_UiWaviNote> get copyWith => __$UiWaviNoteCopyWithImpl<_UiWaviNote>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviNote&&(identical(other.beat, beat) || other.beat == beat)&&(identical(other.beats, beats) || other.beats == beats)&&(identical(other.key, key) || other.key == key)&&(identical(other.velocity, velocity) || other.velocity == velocity));
}


@override
int get hashCode => Object.hash(runtimeType,beat,beats,key,velocity);

@override
String toString() {
  return 'UiWaviNote(beat: $beat, beats: $beats, key: $key, velocity: $velocity)';
}


}

/// @nodoc
abstract mixin class _$UiWaviNoteCopyWith<$Res> implements $UiWaviNoteCopyWith<$Res> {
  factory _$UiWaviNoteCopyWith(_UiWaviNote value, $Res Function(_UiWaviNote) _then) = __$UiWaviNoteCopyWithImpl;
@override @useResult
$Res call({
 double beat, double beats, int key, int velocity
});




}
/// @nodoc
class __$UiWaviNoteCopyWithImpl<$Res>
    implements _$UiWaviNoteCopyWith<$Res> {
  __$UiWaviNoteCopyWithImpl(this._self, this._then);

  final _UiWaviNote _self;
  final $Res Function(_UiWaviNote) _then;

/// Create a copy of UiWaviNote
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? beat = null,Object? beats = null,Object? key = null,Object? velocity = null,}) {
  return _then(_UiWaviNote(
beat: null == beat ? _self.beat : beat // ignore: cast_nullable_to_non_nullable
as double,beats: null == beats ? _self.beats : beats // ignore: cast_nullable_to_non_nullable
as double,key: null == key ? _self.key : key // ignore: cast_nullable_to_non_nullable
as int,velocity: null == velocity ? _self.velocity : velocity // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc
mixin _$UiWaviPatch {

 String? get preset; List<String?> get tables; List<int?> get sources; List<UiWaviLfo> get lfos; List<UiWaviStep> get steps; List<UiWaviClip> get clips; List<UiWaviChain> get rack;
/// Create a copy of UiWaviPatch
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviPatchCopyWith<UiWaviPatch> get copyWith => _$UiWaviPatchCopyWithImpl<UiWaviPatch>(this as UiWaviPatch, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviPatch&&(identical(other.preset, preset) || other.preset == preset)&&const DeepCollectionEquality().equals(other.tables, tables)&&const DeepCollectionEquality().equals(other.sources, sources)&&const DeepCollectionEquality().equals(other.lfos, lfos)&&const DeepCollectionEquality().equals(other.steps, steps)&&const DeepCollectionEquality().equals(other.clips, clips)&&const DeepCollectionEquality().equals(other.rack, rack));
}


@override
int get hashCode => Object.hash(runtimeType,preset,const DeepCollectionEquality().hash(tables),const DeepCollectionEquality().hash(sources),const DeepCollectionEquality().hash(lfos),const DeepCollectionEquality().hash(steps),const DeepCollectionEquality().hash(clips),const DeepCollectionEquality().hash(rack));

@override
String toString() {
  return 'UiWaviPatch(preset: $preset, tables: $tables, sources: $sources, lfos: $lfos, steps: $steps, clips: $clips, rack: $rack)';
}


}

/// @nodoc
abstract mixin class $UiWaviPatchCopyWith<$Res>  {
  factory $UiWaviPatchCopyWith(UiWaviPatch value, $Res Function(UiWaviPatch) _then) = _$UiWaviPatchCopyWithImpl;
@useResult
$Res call({
 String? preset, List<String?> tables, List<int?> sources, List<UiWaviLfo> lfos, List<UiWaviStep> steps, List<UiWaviClip> clips, List<UiWaviChain> rack
});




}
/// @nodoc
class _$UiWaviPatchCopyWithImpl<$Res>
    implements $UiWaviPatchCopyWith<$Res> {
  _$UiWaviPatchCopyWithImpl(this._self, this._then);

  final UiWaviPatch _self;
  final $Res Function(UiWaviPatch) _then;

/// Create a copy of UiWaviPatch
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? preset = freezed,Object? tables = null,Object? sources = null,Object? lfos = null,Object? steps = null,Object? clips = null,Object? rack = null,}) {
  return _then(_self.copyWith(
preset: freezed == preset ? _self.preset : preset // ignore: cast_nullable_to_non_nullable
as String?,tables: null == tables ? _self.tables : tables // ignore: cast_nullable_to_non_nullable
as List<String?>,sources: null == sources ? _self.sources : sources // ignore: cast_nullable_to_non_nullable
as List<int?>,lfos: null == lfos ? _self.lfos : lfos // ignore: cast_nullable_to_non_nullable
as List<UiWaviLfo>,steps: null == steps ? _self.steps : steps // ignore: cast_nullable_to_non_nullable
as List<UiWaviStep>,clips: null == clips ? _self.clips : clips // ignore: cast_nullable_to_non_nullable
as List<UiWaviClip>,rack: null == rack ? _self.rack : rack // ignore: cast_nullable_to_non_nullable
as List<UiWaviChain>,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviPatch].
extension UiWaviPatchPatterns on UiWaviPatch {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviPatch value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviPatch() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviPatch value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviPatch():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviPatch value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviPatch() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String? preset,  List<String?> tables,  List<int?> sources,  List<UiWaviLfo> lfos,  List<UiWaviStep> steps,  List<UiWaviClip> clips,  List<UiWaviChain> rack)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviPatch() when $default != null:
return $default(_that.preset,_that.tables,_that.sources,_that.lfos,_that.steps,_that.clips,_that.rack);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String? preset,  List<String?> tables,  List<int?> sources,  List<UiWaviLfo> lfos,  List<UiWaviStep> steps,  List<UiWaviClip> clips,  List<UiWaviChain> rack)  $default,) {final _that = this;
switch (_that) {
case _UiWaviPatch():
return $default(_that.preset,_that.tables,_that.sources,_that.lfos,_that.steps,_that.clips,_that.rack);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String? preset,  List<String?> tables,  List<int?> sources,  List<UiWaviLfo> lfos,  List<UiWaviStep> steps,  List<UiWaviClip> clips,  List<UiWaviChain> rack)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviPatch() when $default != null:
return $default(_that.preset,_that.tables,_that.sources,_that.lfos,_that.steps,_that.clips,_that.rack);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviPatch implements UiWaviPatch {
  const _UiWaviPatch({this.preset, required final  List<String?> tables, required final  List<int?> sources, required final  List<UiWaviLfo> lfos, required final  List<UiWaviStep> steps, required final  List<UiWaviClip> clips, required final  List<UiWaviChain> rack}): _tables = tables,_sources = sources,_lfos = lfos,_steps = steps,_clips = clips,_rack = rack;
  

@override final  String? preset;
 final  List<String?> _tables;
@override List<String?> get tables {
  if (_tables is EqualUnmodifiableListView) return _tables;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_tables);
}

 final  List<int?> _sources;
@override List<int?> get sources {
  if (_sources is EqualUnmodifiableListView) return _sources;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_sources);
}

 final  List<UiWaviLfo> _lfos;
@override List<UiWaviLfo> get lfos {
  if (_lfos is EqualUnmodifiableListView) return _lfos;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_lfos);
}

 final  List<UiWaviStep> _steps;
@override List<UiWaviStep> get steps {
  if (_steps is EqualUnmodifiableListView) return _steps;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_steps);
}

 final  List<UiWaviClip> _clips;
@override List<UiWaviClip> get clips {
  if (_clips is EqualUnmodifiableListView) return _clips;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_clips);
}

 final  List<UiWaviChain> _rack;
@override List<UiWaviChain> get rack {
  if (_rack is EqualUnmodifiableListView) return _rack;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_rack);
}


/// Create a copy of UiWaviPatch
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviPatchCopyWith<_UiWaviPatch> get copyWith => __$UiWaviPatchCopyWithImpl<_UiWaviPatch>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviPatch&&(identical(other.preset, preset) || other.preset == preset)&&const DeepCollectionEquality().equals(other._tables, _tables)&&const DeepCollectionEquality().equals(other._sources, _sources)&&const DeepCollectionEquality().equals(other._lfos, _lfos)&&const DeepCollectionEquality().equals(other._steps, _steps)&&const DeepCollectionEquality().equals(other._clips, _clips)&&const DeepCollectionEquality().equals(other._rack, _rack));
}


@override
int get hashCode => Object.hash(runtimeType,preset,const DeepCollectionEquality().hash(_tables),const DeepCollectionEquality().hash(_sources),const DeepCollectionEquality().hash(_lfos),const DeepCollectionEquality().hash(_steps),const DeepCollectionEquality().hash(_clips),const DeepCollectionEquality().hash(_rack));

@override
String toString() {
  return 'UiWaviPatch(preset: $preset, tables: $tables, sources: $sources, lfos: $lfos, steps: $steps, clips: $clips, rack: $rack)';
}


}

/// @nodoc
abstract mixin class _$UiWaviPatchCopyWith<$Res> implements $UiWaviPatchCopyWith<$Res> {
  factory _$UiWaviPatchCopyWith(_UiWaviPatch value, $Res Function(_UiWaviPatch) _then) = __$UiWaviPatchCopyWithImpl;
@override @useResult
$Res call({
 String? preset, List<String?> tables, List<int?> sources, List<UiWaviLfo> lfos, List<UiWaviStep> steps, List<UiWaviClip> clips, List<UiWaviChain> rack
});




}
/// @nodoc
class __$UiWaviPatchCopyWithImpl<$Res>
    implements _$UiWaviPatchCopyWith<$Res> {
  __$UiWaviPatchCopyWithImpl(this._self, this._then);

  final _UiWaviPatch _self;
  final $Res Function(_UiWaviPatch) _then;

/// Create a copy of UiWaviPatch
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? preset = freezed,Object? tables = null,Object? sources = null,Object? lfos = null,Object? steps = null,Object? clips = null,Object? rack = null,}) {
  return _then(_UiWaviPatch(
preset: freezed == preset ? _self.preset : preset // ignore: cast_nullable_to_non_nullable
as String?,tables: null == tables ? _self._tables : tables // ignore: cast_nullable_to_non_nullable
as List<String?>,sources: null == sources ? _self._sources : sources // ignore: cast_nullable_to_non_nullable
as List<int?>,lfos: null == lfos ? _self._lfos : lfos // ignore: cast_nullable_to_non_nullable
as List<UiWaviLfo>,steps: null == steps ? _self._steps : steps // ignore: cast_nullable_to_non_nullable
as List<UiWaviStep>,clips: null == clips ? _self._clips : clips // ignore: cast_nullable_to_non_nullable
as List<UiWaviClip>,rack: null == rack ? _self._rack : rack // ignore: cast_nullable_to_non_nullable
as List<UiWaviChain>,
  ));
}


}

/// @nodoc
mixin _$UiWaviPoint {

 double get x; double get y; double get tension;
/// Create a copy of UiWaviPoint
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviPointCopyWith<UiWaviPoint> get copyWith => _$UiWaviPointCopyWithImpl<UiWaviPoint>(this as UiWaviPoint, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviPoint&&(identical(other.x, x) || other.x == x)&&(identical(other.y, y) || other.y == y)&&(identical(other.tension, tension) || other.tension == tension));
}


@override
int get hashCode => Object.hash(runtimeType,x,y,tension);

@override
String toString() {
  return 'UiWaviPoint(x: $x, y: $y, tension: $tension)';
}


}

/// @nodoc
abstract mixin class $UiWaviPointCopyWith<$Res>  {
  factory $UiWaviPointCopyWith(UiWaviPoint value, $Res Function(UiWaviPoint) _then) = _$UiWaviPointCopyWithImpl;
@useResult
$Res call({
 double x, double y, double tension
});




}
/// @nodoc
class _$UiWaviPointCopyWithImpl<$Res>
    implements $UiWaviPointCopyWith<$Res> {
  _$UiWaviPointCopyWithImpl(this._self, this._then);

  final UiWaviPoint _self;
  final $Res Function(UiWaviPoint) _then;

/// Create a copy of UiWaviPoint
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? x = null,Object? y = null,Object? tension = null,}) {
  return _then(_self.copyWith(
x: null == x ? _self.x : x // ignore: cast_nullable_to_non_nullable
as double,y: null == y ? _self.y : y // ignore: cast_nullable_to_non_nullable
as double,tension: null == tension ? _self.tension : tension // ignore: cast_nullable_to_non_nullable
as double,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviPoint].
extension UiWaviPointPatterns on UiWaviPoint {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviPoint value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviPoint() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviPoint value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviPoint():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviPoint value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviPoint() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( double x,  double y,  double tension)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviPoint() when $default != null:
return $default(_that.x,_that.y,_that.tension);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( double x,  double y,  double tension)  $default,) {final _that = this;
switch (_that) {
case _UiWaviPoint():
return $default(_that.x,_that.y,_that.tension);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( double x,  double y,  double tension)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviPoint() when $default != null:
return $default(_that.x,_that.y,_that.tension);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviPoint implements UiWaviPoint {
  const _UiWaviPoint({required this.x, required this.y, required this.tension});
  

@override final  double x;
@override final  double y;
@override final  double tension;

/// Create a copy of UiWaviPoint
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviPointCopyWith<_UiWaviPoint> get copyWith => __$UiWaviPointCopyWithImpl<_UiWaviPoint>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviPoint&&(identical(other.x, x) || other.x == x)&&(identical(other.y, y) || other.y == y)&&(identical(other.tension, tension) || other.tension == tension));
}


@override
int get hashCode => Object.hash(runtimeType,x,y,tension);

@override
String toString() {
  return 'UiWaviPoint(x: $x, y: $y, tension: $tension)';
}


}

/// @nodoc
abstract mixin class _$UiWaviPointCopyWith<$Res> implements $UiWaviPointCopyWith<$Res> {
  factory _$UiWaviPointCopyWith(_UiWaviPoint value, $Res Function(_UiWaviPoint) _then) = __$UiWaviPointCopyWithImpl;
@override @useResult
$Res call({
 double x, double y, double tension
});




}
/// @nodoc
class __$UiWaviPointCopyWithImpl<$Res>
    implements _$UiWaviPointCopyWith<$Res> {
  __$UiWaviPointCopyWithImpl(this._self, this._then);

  final _UiWaviPoint _self;
  final $Res Function(_UiWaviPoint) _then;

/// Create a copy of UiWaviPoint
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? x = null,Object? y = null,Object? tension = null,}) {
  return _then(_UiWaviPoint(
x: null == x ? _self.x : x // ignore: cast_nullable_to_non_nullable
as double,y: null == y ? _self.y : y // ignore: cast_nullable_to_non_nullable
as double,tension: null == tension ? _self.tension : tension // ignore: cast_nullable_to_non_nullable
as double,
  ));
}


}

/// @nodoc
mixin _$UiWaviPreset {

 String get name; String get category;
/// Create a copy of UiWaviPreset
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviPresetCopyWith<UiWaviPreset> get copyWith => _$UiWaviPresetCopyWithImpl<UiWaviPreset>(this as UiWaviPreset, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviPreset&&(identical(other.name, name) || other.name == name)&&(identical(other.category, category) || other.category == category));
}


@override
int get hashCode => Object.hash(runtimeType,name,category);

@override
String toString() {
  return 'UiWaviPreset(name: $name, category: $category)';
}


}

/// @nodoc
abstract mixin class $UiWaviPresetCopyWith<$Res>  {
  factory $UiWaviPresetCopyWith(UiWaviPreset value, $Res Function(UiWaviPreset) _then) = _$UiWaviPresetCopyWithImpl;
@useResult
$Res call({
 String name, String category
});




}
/// @nodoc
class _$UiWaviPresetCopyWithImpl<$Res>
    implements $UiWaviPresetCopyWith<$Res> {
  _$UiWaviPresetCopyWithImpl(this._self, this._then);

  final UiWaviPreset _self;
  final $Res Function(UiWaviPreset) _then;

/// Create a copy of UiWaviPreset
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? name = null,Object? category = null,}) {
  return _then(_self.copyWith(
name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,category: null == category ? _self.category : category // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviPreset].
extension UiWaviPresetPatterns on UiWaviPreset {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviPreset value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviPreset() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviPreset value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviPreset():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviPreset value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviPreset() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String name,  String category)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviPreset() when $default != null:
return $default(_that.name,_that.category);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String name,  String category)  $default,) {final _that = this;
switch (_that) {
case _UiWaviPreset():
return $default(_that.name,_that.category);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String name,  String category)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviPreset() when $default != null:
return $default(_that.name,_that.category);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviPreset implements UiWaviPreset {
  const _UiWaviPreset({required this.name, required this.category});
  

@override final  String name;
@override final  String category;

/// Create a copy of UiWaviPreset
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviPresetCopyWith<_UiWaviPreset> get copyWith => __$UiWaviPresetCopyWithImpl<_UiWaviPreset>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviPreset&&(identical(other.name, name) || other.name == name)&&(identical(other.category, category) || other.category == category));
}


@override
int get hashCode => Object.hash(runtimeType,name,category);

@override
String toString() {
  return 'UiWaviPreset(name: $name, category: $category)';
}


}

/// @nodoc
abstract mixin class _$UiWaviPresetCopyWith<$Res> implements $UiWaviPresetCopyWith<$Res> {
  factory _$UiWaviPresetCopyWith(_UiWaviPreset value, $Res Function(_UiWaviPreset) _then) = __$UiWaviPresetCopyWithImpl;
@override @useResult
$Res call({
 String name, String category
});




}
/// @nodoc
class __$UiWaviPresetCopyWithImpl<$Res>
    implements _$UiWaviPresetCopyWith<$Res> {
  __$UiWaviPresetCopyWithImpl(this._self, this._then);

  final _UiWaviPreset _self;
  final $Res Function(_UiWaviPreset) _then;

/// Create a copy of UiWaviPreset
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? name = null,Object? category = null,}) {
  return _then(_UiWaviPreset(
name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,category: null == category ? _self.category : category // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc
mixin _$UiWaviScale {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviScale);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'UiWaviScale()';
}


}

/// @nodoc
class $UiWaviScaleCopyWith<$Res>  {
$UiWaviScaleCopyWith(UiWaviScale _, $Res Function(UiWaviScale) __);
}


/// Adds pattern-matching-related methods to [UiWaviScale].
extension UiWaviScalePatterns on UiWaviScale {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( UiWaviScale_Linear value)?  linear,TResult Function( UiWaviScale_Exponential value)?  exponential,TResult Function( UiWaviScale_Centred value)?  centred,TResult Function( UiWaviScale_Choice value)?  choice,required TResult orElse(),}){
final _that = this;
switch (_that) {
case UiWaviScale_Linear() when linear != null:
return linear(_that);case UiWaviScale_Exponential() when exponential != null:
return exponential(_that);case UiWaviScale_Centred() when centred != null:
return centred(_that);case UiWaviScale_Choice() when choice != null:
return choice(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( UiWaviScale_Linear value)  linear,required TResult Function( UiWaviScale_Exponential value)  exponential,required TResult Function( UiWaviScale_Centred value)  centred,required TResult Function( UiWaviScale_Choice value)  choice,}){
final _that = this;
switch (_that) {
case UiWaviScale_Linear():
return linear(_that);case UiWaviScale_Exponential():
return exponential(_that);case UiWaviScale_Centred():
return centred(_that);case UiWaviScale_Choice():
return choice(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( UiWaviScale_Linear value)?  linear,TResult? Function( UiWaviScale_Exponential value)?  exponential,TResult? Function( UiWaviScale_Centred value)?  centred,TResult? Function( UiWaviScale_Choice value)?  choice,}){
final _that = this;
switch (_that) {
case UiWaviScale_Linear() when linear != null:
return linear(_that);case UiWaviScale_Exponential() when exponential != null:
return exponential(_that);case UiWaviScale_Centred() when centred != null:
return centred(_that);case UiWaviScale_Choice() when choice != null:
return choice(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( double from,  double to)?  linear,TResult Function( double from,  double to)?  exponential,TResult Function( double most)?  centred,TResult Function( List<String> names)?  choice,required TResult orElse(),}) {final _that = this;
switch (_that) {
case UiWaviScale_Linear() when linear != null:
return linear(_that.from,_that.to);case UiWaviScale_Exponential() when exponential != null:
return exponential(_that.from,_that.to);case UiWaviScale_Centred() when centred != null:
return centred(_that.most);case UiWaviScale_Choice() when choice != null:
return choice(_that.names);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( double from,  double to)  linear,required TResult Function( double from,  double to)  exponential,required TResult Function( double most)  centred,required TResult Function( List<String> names)  choice,}) {final _that = this;
switch (_that) {
case UiWaviScale_Linear():
return linear(_that.from,_that.to);case UiWaviScale_Exponential():
return exponential(_that.from,_that.to);case UiWaviScale_Centred():
return centred(_that.most);case UiWaviScale_Choice():
return choice(_that.names);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( double from,  double to)?  linear,TResult? Function( double from,  double to)?  exponential,TResult? Function( double most)?  centred,TResult? Function( List<String> names)?  choice,}) {final _that = this;
switch (_that) {
case UiWaviScale_Linear() when linear != null:
return linear(_that.from,_that.to);case UiWaviScale_Exponential() when exponential != null:
return exponential(_that.from,_that.to);case UiWaviScale_Centred() when centred != null:
return centred(_that.most);case UiWaviScale_Choice() when choice != null:
return choice(_that.names);case _:
  return null;

}
}

}

/// @nodoc


class UiWaviScale_Linear extends UiWaviScale {
  const UiWaviScale_Linear({required this.from, required this.to}): super._();
  

 final  double from;
 final  double to;

/// Create a copy of UiWaviScale
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviScale_LinearCopyWith<UiWaviScale_Linear> get copyWith => _$UiWaviScale_LinearCopyWithImpl<UiWaviScale_Linear>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviScale_Linear&&(identical(other.from, from) || other.from == from)&&(identical(other.to, to) || other.to == to));
}


@override
int get hashCode => Object.hash(runtimeType,from,to);

@override
String toString() {
  return 'UiWaviScale.linear(from: $from, to: $to)';
}


}

/// @nodoc
abstract mixin class $UiWaviScale_LinearCopyWith<$Res> implements $UiWaviScaleCopyWith<$Res> {
  factory $UiWaviScale_LinearCopyWith(UiWaviScale_Linear value, $Res Function(UiWaviScale_Linear) _then) = _$UiWaviScale_LinearCopyWithImpl;
@useResult
$Res call({
 double from, double to
});




}
/// @nodoc
class _$UiWaviScale_LinearCopyWithImpl<$Res>
    implements $UiWaviScale_LinearCopyWith<$Res> {
  _$UiWaviScale_LinearCopyWithImpl(this._self, this._then);

  final UiWaviScale_Linear _self;
  final $Res Function(UiWaviScale_Linear) _then;

/// Create a copy of UiWaviScale
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? from = null,Object? to = null,}) {
  return _then(UiWaviScale_Linear(
from: null == from ? _self.from : from // ignore: cast_nullable_to_non_nullable
as double,to: null == to ? _self.to : to // ignore: cast_nullable_to_non_nullable
as double,
  ));
}


}

/// @nodoc


class UiWaviScale_Exponential extends UiWaviScale {
  const UiWaviScale_Exponential({required this.from, required this.to}): super._();
  

 final  double from;
 final  double to;

/// Create a copy of UiWaviScale
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviScale_ExponentialCopyWith<UiWaviScale_Exponential> get copyWith => _$UiWaviScale_ExponentialCopyWithImpl<UiWaviScale_Exponential>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviScale_Exponential&&(identical(other.from, from) || other.from == from)&&(identical(other.to, to) || other.to == to));
}


@override
int get hashCode => Object.hash(runtimeType,from,to);

@override
String toString() {
  return 'UiWaviScale.exponential(from: $from, to: $to)';
}


}

/// @nodoc
abstract mixin class $UiWaviScale_ExponentialCopyWith<$Res> implements $UiWaviScaleCopyWith<$Res> {
  factory $UiWaviScale_ExponentialCopyWith(UiWaviScale_Exponential value, $Res Function(UiWaviScale_Exponential) _then) = _$UiWaviScale_ExponentialCopyWithImpl;
@useResult
$Res call({
 double from, double to
});




}
/// @nodoc
class _$UiWaviScale_ExponentialCopyWithImpl<$Res>
    implements $UiWaviScale_ExponentialCopyWith<$Res> {
  _$UiWaviScale_ExponentialCopyWithImpl(this._self, this._then);

  final UiWaviScale_Exponential _self;
  final $Res Function(UiWaviScale_Exponential) _then;

/// Create a copy of UiWaviScale
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? from = null,Object? to = null,}) {
  return _then(UiWaviScale_Exponential(
from: null == from ? _self.from : from // ignore: cast_nullable_to_non_nullable
as double,to: null == to ? _self.to : to // ignore: cast_nullable_to_non_nullable
as double,
  ));
}


}

/// @nodoc


class UiWaviScale_Centred extends UiWaviScale {
  const UiWaviScale_Centred({required this.most}): super._();
  

 final  double most;

/// Create a copy of UiWaviScale
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviScale_CentredCopyWith<UiWaviScale_Centred> get copyWith => _$UiWaviScale_CentredCopyWithImpl<UiWaviScale_Centred>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviScale_Centred&&(identical(other.most, most) || other.most == most));
}


@override
int get hashCode => Object.hash(runtimeType,most);

@override
String toString() {
  return 'UiWaviScale.centred(most: $most)';
}


}

/// @nodoc
abstract mixin class $UiWaviScale_CentredCopyWith<$Res> implements $UiWaviScaleCopyWith<$Res> {
  factory $UiWaviScale_CentredCopyWith(UiWaviScale_Centred value, $Res Function(UiWaviScale_Centred) _then) = _$UiWaviScale_CentredCopyWithImpl;
@useResult
$Res call({
 double most
});




}
/// @nodoc
class _$UiWaviScale_CentredCopyWithImpl<$Res>
    implements $UiWaviScale_CentredCopyWith<$Res> {
  _$UiWaviScale_CentredCopyWithImpl(this._self, this._then);

  final UiWaviScale_Centred _self;
  final $Res Function(UiWaviScale_Centred) _then;

/// Create a copy of UiWaviScale
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? most = null,}) {
  return _then(UiWaviScale_Centred(
most: null == most ? _self.most : most // ignore: cast_nullable_to_non_nullable
as double,
  ));
}


}

/// @nodoc


class UiWaviScale_Choice extends UiWaviScale {
  const UiWaviScale_Choice({required final  List<String> names}): _names = names,super._();
  

 final  List<String> _names;
 List<String> get names {
  if (_names is EqualUnmodifiableListView) return _names;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_names);
}


/// Create a copy of UiWaviScale
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviScale_ChoiceCopyWith<UiWaviScale_Choice> get copyWith => _$UiWaviScale_ChoiceCopyWithImpl<UiWaviScale_Choice>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviScale_Choice&&const DeepCollectionEquality().equals(other._names, _names));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(_names));

@override
String toString() {
  return 'UiWaviScale.choice(names: $names)';
}


}

/// @nodoc
abstract mixin class $UiWaviScale_ChoiceCopyWith<$Res> implements $UiWaviScaleCopyWith<$Res> {
  factory $UiWaviScale_ChoiceCopyWith(UiWaviScale_Choice value, $Res Function(UiWaviScale_Choice) _then) = _$UiWaviScale_ChoiceCopyWithImpl;
@useResult
$Res call({
 List<String> names
});




}
/// @nodoc
class _$UiWaviScale_ChoiceCopyWithImpl<$Res>
    implements $UiWaviScale_ChoiceCopyWith<$Res> {
  _$UiWaviScale_ChoiceCopyWithImpl(this._self, this._then);

  final UiWaviScale_Choice _self;
  final $Res Function(UiWaviScale_Choice) _then;

/// Create a copy of UiWaviScale
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? names = null,}) {
  return _then(UiWaviScale_Choice(
names: null == names ? _self._names : names // ignore: cast_nullable_to_non_nullable
as List<String>,
  ));
}


}

/// @nodoc
mixin _$UiWaviStep {

 bool get enabled; double get level; int get transpose;
/// Create a copy of UiWaviStep
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviStepCopyWith<UiWaviStep> get copyWith => _$UiWaviStepCopyWithImpl<UiWaviStep>(this as UiWaviStep, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviStep&&(identical(other.enabled, enabled) || other.enabled == enabled)&&(identical(other.level, level) || other.level == level)&&(identical(other.transpose, transpose) || other.transpose == transpose));
}


@override
int get hashCode => Object.hash(runtimeType,enabled,level,transpose);

@override
String toString() {
  return 'UiWaviStep(enabled: $enabled, level: $level, transpose: $transpose)';
}


}

/// @nodoc
abstract mixin class $UiWaviStepCopyWith<$Res>  {
  factory $UiWaviStepCopyWith(UiWaviStep value, $Res Function(UiWaviStep) _then) = _$UiWaviStepCopyWithImpl;
@useResult
$Res call({
 bool enabled, double level, int transpose
});




}
/// @nodoc
class _$UiWaviStepCopyWithImpl<$Res>
    implements $UiWaviStepCopyWith<$Res> {
  _$UiWaviStepCopyWithImpl(this._self, this._then);

  final UiWaviStep _self;
  final $Res Function(UiWaviStep) _then;

/// Create a copy of UiWaviStep
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? enabled = null,Object? level = null,Object? transpose = null,}) {
  return _then(_self.copyWith(
enabled: null == enabled ? _self.enabled : enabled // ignore: cast_nullable_to_non_nullable
as bool,level: null == level ? _self.level : level // ignore: cast_nullable_to_non_nullable
as double,transpose: null == transpose ? _self.transpose : transpose // ignore: cast_nullable_to_non_nullable
as int,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviStep].
extension UiWaviStepPatterns on UiWaviStep {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviStep value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviStep() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviStep value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviStep():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviStep value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviStep() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( bool enabled,  double level,  int transpose)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviStep() when $default != null:
return $default(_that.enabled,_that.level,_that.transpose);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( bool enabled,  double level,  int transpose)  $default,) {final _that = this;
switch (_that) {
case _UiWaviStep():
return $default(_that.enabled,_that.level,_that.transpose);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( bool enabled,  double level,  int transpose)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviStep() when $default != null:
return $default(_that.enabled,_that.level,_that.transpose);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviStep implements UiWaviStep {
  const _UiWaviStep({required this.enabled, required this.level, required this.transpose});
  

@override final  bool enabled;
@override final  double level;
@override final  int transpose;

/// Create a copy of UiWaviStep
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviStepCopyWith<_UiWaviStep> get copyWith => __$UiWaviStepCopyWithImpl<_UiWaviStep>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviStep&&(identical(other.enabled, enabled) || other.enabled == enabled)&&(identical(other.level, level) || other.level == level)&&(identical(other.transpose, transpose) || other.transpose == transpose));
}


@override
int get hashCode => Object.hash(runtimeType,enabled,level,transpose);

@override
String toString() {
  return 'UiWaviStep(enabled: $enabled, level: $level, transpose: $transpose)';
}


}

/// @nodoc
abstract mixin class _$UiWaviStepCopyWith<$Res> implements $UiWaviStepCopyWith<$Res> {
  factory _$UiWaviStepCopyWith(_UiWaviStep value, $Res Function(_UiWaviStep) _then) = __$UiWaviStepCopyWithImpl;
@override @useResult
$Res call({
 bool enabled, double level, int transpose
});




}
/// @nodoc
class __$UiWaviStepCopyWithImpl<$Res>
    implements _$UiWaviStepCopyWith<$Res> {
  __$UiWaviStepCopyWithImpl(this._self, this._then);

  final _UiWaviStep _self;
  final $Res Function(_UiWaviStep) _then;

/// Create a copy of UiWaviStep
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? enabled = null,Object? level = null,Object? transpose = null,}) {
  return _then(_UiWaviStep(
enabled: null == enabled ? _self.enabled : enabled // ignore: cast_nullable_to_non_nullable
as bool,level: null == level ? _self.level : level // ignore: cast_nullable_to_non_nullable
as double,transpose: null == transpose ? _self.transpose : transpose // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc
mixin _$UiWaviTable {

 String get name; int get frames; Float32List get overview; int get points;
/// Create a copy of UiWaviTable
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviTableCopyWith<UiWaviTable> get copyWith => _$UiWaviTableCopyWithImpl<UiWaviTable>(this as UiWaviTable, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviTable&&(identical(other.name, name) || other.name == name)&&(identical(other.frames, frames) || other.frames == frames)&&const DeepCollectionEquality().equals(other.overview, overview)&&(identical(other.points, points) || other.points == points));
}


@override
int get hashCode => Object.hash(runtimeType,name,frames,const DeepCollectionEquality().hash(overview),points);

@override
String toString() {
  return 'UiWaviTable(name: $name, frames: $frames, overview: $overview, points: $points)';
}


}

/// @nodoc
abstract mixin class $UiWaviTableCopyWith<$Res>  {
  factory $UiWaviTableCopyWith(UiWaviTable value, $Res Function(UiWaviTable) _then) = _$UiWaviTableCopyWithImpl;
@useResult
$Res call({
 String name, int frames, Float32List overview, int points
});




}
/// @nodoc
class _$UiWaviTableCopyWithImpl<$Res>
    implements $UiWaviTableCopyWith<$Res> {
  _$UiWaviTableCopyWithImpl(this._self, this._then);

  final UiWaviTable _self;
  final $Res Function(UiWaviTable) _then;

/// Create a copy of UiWaviTable
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? name = null,Object? frames = null,Object? overview = null,Object? points = null,}) {
  return _then(_self.copyWith(
name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,frames: null == frames ? _self.frames : frames // ignore: cast_nullable_to_non_nullable
as int,overview: null == overview ? _self.overview : overview // ignore: cast_nullable_to_non_nullable
as Float32List,points: null == points ? _self.points : points // ignore: cast_nullable_to_non_nullable
as int,
  ));
}

}


/// Adds pattern-matching-related methods to [UiWaviTable].
extension UiWaviTablePatterns on UiWaviTable {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UiWaviTable value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UiWaviTable() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UiWaviTable value)  $default,){
final _that = this;
switch (_that) {
case _UiWaviTable():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UiWaviTable value)?  $default,){
final _that = this;
switch (_that) {
case _UiWaviTable() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String name,  int frames,  Float32List overview,  int points)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UiWaviTable() when $default != null:
return $default(_that.name,_that.frames,_that.overview,_that.points);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String name,  int frames,  Float32List overview,  int points)  $default,) {final _that = this;
switch (_that) {
case _UiWaviTable():
return $default(_that.name,_that.frames,_that.overview,_that.points);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String name,  int frames,  Float32List overview,  int points)?  $default,) {final _that = this;
switch (_that) {
case _UiWaviTable() when $default != null:
return $default(_that.name,_that.frames,_that.overview,_that.points);case _:
  return null;

}
}

}

/// @nodoc


class _UiWaviTable implements UiWaviTable {
  const _UiWaviTable({required this.name, required this.frames, required this.overview, required this.points});
  

@override final  String name;
@override final  int frames;
@override final  Float32List overview;
@override final  int points;

/// Create a copy of UiWaviTable
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UiWaviTableCopyWith<_UiWaviTable> get copyWith => __$UiWaviTableCopyWithImpl<_UiWaviTable>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _UiWaviTable&&(identical(other.name, name) || other.name == name)&&(identical(other.frames, frames) || other.frames == frames)&&const DeepCollectionEquality().equals(other.overview, overview)&&(identical(other.points, points) || other.points == points));
}


@override
int get hashCode => Object.hash(runtimeType,name,frames,const DeepCollectionEquality().hash(overview),points);

@override
String toString() {
  return 'UiWaviTable(name: $name, frames: $frames, overview: $overview, points: $points)';
}


}

/// @nodoc
abstract mixin class _$UiWaviTableCopyWith<$Res> implements $UiWaviTableCopyWith<$Res> {
  factory _$UiWaviTableCopyWith(_UiWaviTable value, $Res Function(_UiWaviTable) _then) = __$UiWaviTableCopyWithImpl;
@override @useResult
$Res call({
 String name, int frames, Float32List overview, int points
});




}
/// @nodoc
class __$UiWaviTableCopyWithImpl<$Res>
    implements _$UiWaviTableCopyWith<$Res> {
  __$UiWaviTableCopyWithImpl(this._self, this._then);

  final _UiWaviTable _self;
  final $Res Function(_UiWaviTable) _then;

/// Create a copy of UiWaviTable
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? name = null,Object? frames = null,Object? overview = null,Object? points = null,}) {
  return _then(_UiWaviTable(
name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,frames: null == frames ? _self.frames : frames // ignore: cast_nullable_to_non_nullable
as int,overview: null == overview ? _self.overview : overview // ignore: cast_nullable_to_non_nullable
as Float32List,points: null == points ? _self.points : points // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc
mixin _$UiWaviTableEdit {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviTableEdit);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'UiWaviTableEdit()';
}


}

/// @nodoc
class $UiWaviTableEditCopyWith<$Res>  {
$UiWaviTableEditCopyWith(UiWaviTableEdit _, $Res Function(UiWaviTableEdit) __);
}


/// Adds pattern-matching-related methods to [UiWaviTableEdit].
extension UiWaviTableEditPatterns on UiWaviTableEdit {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( UiWaviTableEdit_Draw value)?  draw,TResult Function( UiWaviTableEdit_Formula value)?  formula,TResult Function( UiWaviTableEdit_Harmonics value)?  harmonics,TResult Function( UiWaviTableEdit_Duplicate value)?  duplicate,TResult Function( UiWaviTableEdit_Remove value)?  remove,TResult Function( UiWaviTableEdit_Move value)?  move,required TResult orElse(),}){
final _that = this;
switch (_that) {
case UiWaviTableEdit_Draw() when draw != null:
return draw(_that);case UiWaviTableEdit_Formula() when formula != null:
return formula(_that);case UiWaviTableEdit_Harmonics() when harmonics != null:
return harmonics(_that);case UiWaviTableEdit_Duplicate() when duplicate != null:
return duplicate(_that);case UiWaviTableEdit_Remove() when remove != null:
return remove(_that);case UiWaviTableEdit_Move() when move != null:
return move(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( UiWaviTableEdit_Draw value)  draw,required TResult Function( UiWaviTableEdit_Formula value)  formula,required TResult Function( UiWaviTableEdit_Harmonics value)  harmonics,required TResult Function( UiWaviTableEdit_Duplicate value)  duplicate,required TResult Function( UiWaviTableEdit_Remove value)  remove,required TResult Function( UiWaviTableEdit_Move value)  move,}){
final _that = this;
switch (_that) {
case UiWaviTableEdit_Draw():
return draw(_that);case UiWaviTableEdit_Formula():
return formula(_that);case UiWaviTableEdit_Harmonics():
return harmonics(_that);case UiWaviTableEdit_Duplicate():
return duplicate(_that);case UiWaviTableEdit_Remove():
return remove(_that);case UiWaviTableEdit_Move():
return move(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( UiWaviTableEdit_Draw value)?  draw,TResult? Function( UiWaviTableEdit_Formula value)?  formula,TResult? Function( UiWaviTableEdit_Harmonics value)?  harmonics,TResult? Function( UiWaviTableEdit_Duplicate value)?  duplicate,TResult? Function( UiWaviTableEdit_Remove value)?  remove,TResult? Function( UiWaviTableEdit_Move value)?  move,}){
final _that = this;
switch (_that) {
case UiWaviTableEdit_Draw() when draw != null:
return draw(_that);case UiWaviTableEdit_Formula() when formula != null:
return formula(_that);case UiWaviTableEdit_Harmonics() when harmonics != null:
return harmonics(_that);case UiWaviTableEdit_Duplicate() when duplicate != null:
return duplicate(_that);case UiWaviTableEdit_Remove() when remove != null:
return remove(_that);case UiWaviTableEdit_Move() when move != null:
return move(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( int frame,  Float32List samples)?  draw,TResult Function( int? frame,  String text)?  formula,TResult Function( int frame,  Float32List amplitudes)?  harmonics,TResult Function( int frame)?  duplicate,TResult Function( int frame)?  remove,TResult Function( int from,  int to)?  move,required TResult orElse(),}) {final _that = this;
switch (_that) {
case UiWaviTableEdit_Draw() when draw != null:
return draw(_that.frame,_that.samples);case UiWaviTableEdit_Formula() when formula != null:
return formula(_that.frame,_that.text);case UiWaviTableEdit_Harmonics() when harmonics != null:
return harmonics(_that.frame,_that.amplitudes);case UiWaviTableEdit_Duplicate() when duplicate != null:
return duplicate(_that.frame);case UiWaviTableEdit_Remove() when remove != null:
return remove(_that.frame);case UiWaviTableEdit_Move() when move != null:
return move(_that.from,_that.to);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( int frame,  Float32List samples)  draw,required TResult Function( int? frame,  String text)  formula,required TResult Function( int frame,  Float32List amplitudes)  harmonics,required TResult Function( int frame)  duplicate,required TResult Function( int frame)  remove,required TResult Function( int from,  int to)  move,}) {final _that = this;
switch (_that) {
case UiWaviTableEdit_Draw():
return draw(_that.frame,_that.samples);case UiWaviTableEdit_Formula():
return formula(_that.frame,_that.text);case UiWaviTableEdit_Harmonics():
return harmonics(_that.frame,_that.amplitudes);case UiWaviTableEdit_Duplicate():
return duplicate(_that.frame);case UiWaviTableEdit_Remove():
return remove(_that.frame);case UiWaviTableEdit_Move():
return move(_that.from,_that.to);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( int frame,  Float32List samples)?  draw,TResult? Function( int? frame,  String text)?  formula,TResult? Function( int frame,  Float32List amplitudes)?  harmonics,TResult? Function( int frame)?  duplicate,TResult? Function( int frame)?  remove,TResult? Function( int from,  int to)?  move,}) {final _that = this;
switch (_that) {
case UiWaviTableEdit_Draw() when draw != null:
return draw(_that.frame,_that.samples);case UiWaviTableEdit_Formula() when formula != null:
return formula(_that.frame,_that.text);case UiWaviTableEdit_Harmonics() when harmonics != null:
return harmonics(_that.frame,_that.amplitudes);case UiWaviTableEdit_Duplicate() when duplicate != null:
return duplicate(_that.frame);case UiWaviTableEdit_Remove() when remove != null:
return remove(_that.frame);case UiWaviTableEdit_Move() when move != null:
return move(_that.from,_that.to);case _:
  return null;

}
}

}

/// @nodoc


class UiWaviTableEdit_Draw extends UiWaviTableEdit {
  const UiWaviTableEdit_Draw({required this.frame, required this.samples}): super._();
  

 final  int frame;
 final  Float32List samples;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviTableEdit_DrawCopyWith<UiWaviTableEdit_Draw> get copyWith => _$UiWaviTableEdit_DrawCopyWithImpl<UiWaviTableEdit_Draw>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviTableEdit_Draw&&(identical(other.frame, frame) || other.frame == frame)&&const DeepCollectionEquality().equals(other.samples, samples));
}


@override
int get hashCode => Object.hash(runtimeType,frame,const DeepCollectionEquality().hash(samples));

@override
String toString() {
  return 'UiWaviTableEdit.draw(frame: $frame, samples: $samples)';
}


}

/// @nodoc
abstract mixin class $UiWaviTableEdit_DrawCopyWith<$Res> implements $UiWaviTableEditCopyWith<$Res> {
  factory $UiWaviTableEdit_DrawCopyWith(UiWaviTableEdit_Draw value, $Res Function(UiWaviTableEdit_Draw) _then) = _$UiWaviTableEdit_DrawCopyWithImpl;
@useResult
$Res call({
 int frame, Float32List samples
});




}
/// @nodoc
class _$UiWaviTableEdit_DrawCopyWithImpl<$Res>
    implements $UiWaviTableEdit_DrawCopyWith<$Res> {
  _$UiWaviTableEdit_DrawCopyWithImpl(this._self, this._then);

  final UiWaviTableEdit_Draw _self;
  final $Res Function(UiWaviTableEdit_Draw) _then;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? frame = null,Object? samples = null,}) {
  return _then(UiWaviTableEdit_Draw(
frame: null == frame ? _self.frame : frame // ignore: cast_nullable_to_non_nullable
as int,samples: null == samples ? _self.samples : samples // ignore: cast_nullable_to_non_nullable
as Float32List,
  ));
}


}

/// @nodoc


class UiWaviTableEdit_Formula extends UiWaviTableEdit {
  const UiWaviTableEdit_Formula({this.frame, required this.text}): super._();
  

 final  int? frame;
 final  String text;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviTableEdit_FormulaCopyWith<UiWaviTableEdit_Formula> get copyWith => _$UiWaviTableEdit_FormulaCopyWithImpl<UiWaviTableEdit_Formula>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviTableEdit_Formula&&(identical(other.frame, frame) || other.frame == frame)&&(identical(other.text, text) || other.text == text));
}


@override
int get hashCode => Object.hash(runtimeType,frame,text);

@override
String toString() {
  return 'UiWaviTableEdit.formula(frame: $frame, text: $text)';
}


}

/// @nodoc
abstract mixin class $UiWaviTableEdit_FormulaCopyWith<$Res> implements $UiWaviTableEditCopyWith<$Res> {
  factory $UiWaviTableEdit_FormulaCopyWith(UiWaviTableEdit_Formula value, $Res Function(UiWaviTableEdit_Formula) _then) = _$UiWaviTableEdit_FormulaCopyWithImpl;
@useResult
$Res call({
 int? frame, String text
});




}
/// @nodoc
class _$UiWaviTableEdit_FormulaCopyWithImpl<$Res>
    implements $UiWaviTableEdit_FormulaCopyWith<$Res> {
  _$UiWaviTableEdit_FormulaCopyWithImpl(this._self, this._then);

  final UiWaviTableEdit_Formula _self;
  final $Res Function(UiWaviTableEdit_Formula) _then;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? frame = freezed,Object? text = null,}) {
  return _then(UiWaviTableEdit_Formula(
frame: freezed == frame ? _self.frame : frame // ignore: cast_nullable_to_non_nullable
as int?,text: null == text ? _self.text : text // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class UiWaviTableEdit_Harmonics extends UiWaviTableEdit {
  const UiWaviTableEdit_Harmonics({required this.frame, required this.amplitudes}): super._();
  

 final  int frame;
 final  Float32List amplitudes;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviTableEdit_HarmonicsCopyWith<UiWaviTableEdit_Harmonics> get copyWith => _$UiWaviTableEdit_HarmonicsCopyWithImpl<UiWaviTableEdit_Harmonics>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviTableEdit_Harmonics&&(identical(other.frame, frame) || other.frame == frame)&&const DeepCollectionEquality().equals(other.amplitudes, amplitudes));
}


@override
int get hashCode => Object.hash(runtimeType,frame,const DeepCollectionEquality().hash(amplitudes));

@override
String toString() {
  return 'UiWaviTableEdit.harmonics(frame: $frame, amplitudes: $amplitudes)';
}


}

/// @nodoc
abstract mixin class $UiWaviTableEdit_HarmonicsCopyWith<$Res> implements $UiWaviTableEditCopyWith<$Res> {
  factory $UiWaviTableEdit_HarmonicsCopyWith(UiWaviTableEdit_Harmonics value, $Res Function(UiWaviTableEdit_Harmonics) _then) = _$UiWaviTableEdit_HarmonicsCopyWithImpl;
@useResult
$Res call({
 int frame, Float32List amplitudes
});




}
/// @nodoc
class _$UiWaviTableEdit_HarmonicsCopyWithImpl<$Res>
    implements $UiWaviTableEdit_HarmonicsCopyWith<$Res> {
  _$UiWaviTableEdit_HarmonicsCopyWithImpl(this._self, this._then);

  final UiWaviTableEdit_Harmonics _self;
  final $Res Function(UiWaviTableEdit_Harmonics) _then;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? frame = null,Object? amplitudes = null,}) {
  return _then(UiWaviTableEdit_Harmonics(
frame: null == frame ? _self.frame : frame // ignore: cast_nullable_to_non_nullable
as int,amplitudes: null == amplitudes ? _self.amplitudes : amplitudes // ignore: cast_nullable_to_non_nullable
as Float32List,
  ));
}


}

/// @nodoc


class UiWaviTableEdit_Duplicate extends UiWaviTableEdit {
  const UiWaviTableEdit_Duplicate({required this.frame}): super._();
  

 final  int frame;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviTableEdit_DuplicateCopyWith<UiWaviTableEdit_Duplicate> get copyWith => _$UiWaviTableEdit_DuplicateCopyWithImpl<UiWaviTableEdit_Duplicate>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviTableEdit_Duplicate&&(identical(other.frame, frame) || other.frame == frame));
}


@override
int get hashCode => Object.hash(runtimeType,frame);

@override
String toString() {
  return 'UiWaviTableEdit.duplicate(frame: $frame)';
}


}

/// @nodoc
abstract mixin class $UiWaviTableEdit_DuplicateCopyWith<$Res> implements $UiWaviTableEditCopyWith<$Res> {
  factory $UiWaviTableEdit_DuplicateCopyWith(UiWaviTableEdit_Duplicate value, $Res Function(UiWaviTableEdit_Duplicate) _then) = _$UiWaviTableEdit_DuplicateCopyWithImpl;
@useResult
$Res call({
 int frame
});




}
/// @nodoc
class _$UiWaviTableEdit_DuplicateCopyWithImpl<$Res>
    implements $UiWaviTableEdit_DuplicateCopyWith<$Res> {
  _$UiWaviTableEdit_DuplicateCopyWithImpl(this._self, this._then);

  final UiWaviTableEdit_Duplicate _self;
  final $Res Function(UiWaviTableEdit_Duplicate) _then;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? frame = null,}) {
  return _then(UiWaviTableEdit_Duplicate(
frame: null == frame ? _self.frame : frame // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc


class UiWaviTableEdit_Remove extends UiWaviTableEdit {
  const UiWaviTableEdit_Remove({required this.frame}): super._();
  

 final  int frame;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviTableEdit_RemoveCopyWith<UiWaviTableEdit_Remove> get copyWith => _$UiWaviTableEdit_RemoveCopyWithImpl<UiWaviTableEdit_Remove>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviTableEdit_Remove&&(identical(other.frame, frame) || other.frame == frame));
}


@override
int get hashCode => Object.hash(runtimeType,frame);

@override
String toString() {
  return 'UiWaviTableEdit.remove(frame: $frame)';
}


}

/// @nodoc
abstract mixin class $UiWaviTableEdit_RemoveCopyWith<$Res> implements $UiWaviTableEditCopyWith<$Res> {
  factory $UiWaviTableEdit_RemoveCopyWith(UiWaviTableEdit_Remove value, $Res Function(UiWaviTableEdit_Remove) _then) = _$UiWaviTableEdit_RemoveCopyWithImpl;
@useResult
$Res call({
 int frame
});




}
/// @nodoc
class _$UiWaviTableEdit_RemoveCopyWithImpl<$Res>
    implements $UiWaviTableEdit_RemoveCopyWith<$Res> {
  _$UiWaviTableEdit_RemoveCopyWithImpl(this._self, this._then);

  final UiWaviTableEdit_Remove _self;
  final $Res Function(UiWaviTableEdit_Remove) _then;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? frame = null,}) {
  return _then(UiWaviTableEdit_Remove(
frame: null == frame ? _self.frame : frame // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc


class UiWaviTableEdit_Move extends UiWaviTableEdit {
  const UiWaviTableEdit_Move({required this.from, required this.to}): super._();
  

 final  int from;
 final  int to;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UiWaviTableEdit_MoveCopyWith<UiWaviTableEdit_Move> get copyWith => _$UiWaviTableEdit_MoveCopyWithImpl<UiWaviTableEdit_Move>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UiWaviTableEdit_Move&&(identical(other.from, from) || other.from == from)&&(identical(other.to, to) || other.to == to));
}


@override
int get hashCode => Object.hash(runtimeType,from,to);

@override
String toString() {
  return 'UiWaviTableEdit.move(from: $from, to: $to)';
}


}

/// @nodoc
abstract mixin class $UiWaviTableEdit_MoveCopyWith<$Res> implements $UiWaviTableEditCopyWith<$Res> {
  factory $UiWaviTableEdit_MoveCopyWith(UiWaviTableEdit_Move value, $Res Function(UiWaviTableEdit_Move) _then) = _$UiWaviTableEdit_MoveCopyWithImpl;
@useResult
$Res call({
 int from, int to
});




}
/// @nodoc
class _$UiWaviTableEdit_MoveCopyWithImpl<$Res>
    implements $UiWaviTableEdit_MoveCopyWith<$Res> {
  _$UiWaviTableEdit_MoveCopyWithImpl(this._self, this._then);

  final UiWaviTableEdit_Move _self;
  final $Res Function(UiWaviTableEdit_Move) _then;

/// Create a copy of UiWaviTableEdit
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? from = null,Object? to = null,}) {
  return _then(UiWaviTableEdit_Move(
from: null == from ? _self.from : from // ignore: cast_nullable_to_non_nullable
as int,to: null == to ? _self.to : to // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

// dart format on
