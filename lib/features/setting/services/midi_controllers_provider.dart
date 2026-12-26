import 'dart:async';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/models/midi_controllers_state.dart';
import 'package:karbeat/features/setting/services/midi_controllers_service.dart';
import 'package:karbeat/src/rust/api/midi_input.dart';
import 'package:karbeat/src/rust/api/project.dart';

final midiControllersProvider =
    NotifierProvider<MidiControllersNotifier, MidiControllersState>(
      MidiControllersNotifier.new,
    );

/// Connects the hardware MIDI controllers that are turned on.
class MidiControllersNotifier extends Notifier<MidiControllersState> {
  DawContext? _dawContext;
  StreamSubscription<List<UiMidiController>>? _updates;

  MidiControllersService get _service =>
      ref.read(midiControllersServiceProvider);

  @override
  MidiControllersState build() {
    ref.onDispose(() => unawaited(_updates?.cancel()));
    return const MidiControllersState();
  }

  /// Turns off the controllers the user turned off before, then connects the
  /// others as they are plugged in.
  Future<Result<void>> initialize(DawContext context) async {
    if (_dawContext != null) return Result.ok(null);
    _dawContext = context;
    final saved = await _service.loadDisabled();
    if (!ref.mounted) return Result.ok(null);
    if (saved case Ok(value: final names)) {
      state = state.copyWith(disabledNames: names.toISet());
    } else {
      ref.notifyError(saved.err(), title: tr('settings-host-midi-load-failed'));
    }
    final applied = await _service.applyDisabled(
      context,
      state.disabledNames.toList(),
    );
    if (!ref.mounted) return Result.ok(null);
    _updates = _service
        .watch(context)
        .listen(
          (controllers) =>
              state = state.copyWith(controllers: controllers.lock),
          onError: (Object error) =>
              AppLogger.warn('MIDI controllers are unavailable: $error'),
        );
    return applied;
  }

  /// Turns the controller called [name] on or off, and remembers it.
  Future<Result<void>> setEnabled(String name, {required bool enabled}) async {
    final context = _dawContext;
    if (context == null) return Result.ok(null);
    final disabled = enabled
        ? state.disabledNames.remove(name)
        : state.disabledNames.add(name);
    state = state.copyWith(
      disabledNames: disabled,
      controllers: state.controllers
          .map(
            (controller) => controller.name == name
                ? controller.copyWith(enabled: enabled)
                : controller,
          )
          .toIList(),
    );
    final applied = await _service.applyDisabled(context, disabled.toList());
    if (!ref.mounted) return Result.ok(null);
    if (applied case Error(:final error)) {
      return ref.notifyErrorResult(
        error,
        title: tr('settings-host-midi-change-failed'),
      );
    }
    final saved = await _service.saveDisabled(disabled.toList());
    if (!ref.mounted) return Result.ok(null);
    if (saved case Error(:final error)) {
      return ref.notifyErrorResult(
        error,
        title: tr('settings-host-midi-not-saved'),
      );
    }
    return Result.ok(null);
  }
}
