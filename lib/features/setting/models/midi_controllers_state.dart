import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:karbeat/src/rust/api/midi_input.dart';

part 'midi_controllers_state.freezed.dart';

@freezed
abstract class MidiControllersState with _$MidiControllersState {
  const factory MidiControllersState({
    /// Controllers plugged in now.
    @Default(IListConst<UiMidiController>([]))
    IList<UiMidiController> controllers,

    /// Names of the controllers turned off, plugged in or not.
    @Default(ISetConst<String>({})) ISet<String> disabledNames,
  }) = _MidiControllersState;
}
