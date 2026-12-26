import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/transport_state.dart';
import 'package:karbeat/app/providers/workspace_state.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/services/workspace_settings_service.dart';
import 'package:karbeat/src/rust/api/settings.dart';

final workspaceSettingsProvider =
    NotifierProvider<WorkspaceSettingsNotifier, UiWorkspaceSettings>(
      WorkspaceSettingsNotifier.new,
    );

/// Remembers how the workspace was last left: the height of the top bar and
/// the control panel's toggles. The MIDI keyboard always starts hidden.
class WorkspaceSettingsNotifier extends Notifier<UiWorkspaceSettings> {
  /// Whether the stored settings were restored. Nothing is saved before, so
  /// they cannot be overwritten with defaults.
  bool _isRestored = false;

  @override
  UiWorkspaceSettings build() => const UiWorkspaceSettings(
    topBarHeight: 30,
    snapToGrid: false,
    followPlayhead: false,
    transport: UiTransportToggles(
      looping: false,
      metronome: false,
      punching: false,
      countInBars: 0,
    ),
  );

  /// Brings the workspace and the engine back to how they were left. Losing
  /// this is harmless, so a failure is only logged.
  Future<void> initialize() async {
    if (_isRestored) return;
    final loaded = await ref.read(workspaceSettingsServiceProvider).load();
    if (!ref.mounted) return;
    if (loaded case Ok(value: final settings)) {
      state = settings;
      ref.read(workspaceStateProvider.notifier).restoreToggles(settings);
      await ref
          .read(transportProvider.notifier)
          .restoreToggles(settings.transport);
      if (!ref.mounted) return;
    } else {
      AppLogger.warn('Could not restore the workspace: ${loaded.err()}');
    }
    _isRestored = true;
  }

  void rememberTopBarHeight(double height) =>
      _remember(state.copyWith(topBarHeight: height));

  void rememberSnapToGrid(bool enabled) =>
      _remember(state.copyWith(snapToGrid: enabled));

  void rememberFollowPlayhead(bool enabled) =>
      _remember(state.copyWith(followPlayhead: enabled));

  void rememberTransport({
    bool? looping,
    bool? metronome,
    bool? punching,
    int? countInBars,
  }) {
    final toggles = state.transport;
    _remember(
      state.copyWith(
        transport: toggles.copyWith(
          looping: looping ?? toggles.looping,
          metronome: metronome ?? toggles.metronome,
          punching: punching ?? toggles.punching,
          countInBars: countInBars ?? toggles.countInBars,
        ),
      ),
    );
  }

  void _remember(UiWorkspaceSettings settings) {
    if (settings == state) return;
    state = settings;
    if (_isRestored) unawaited(_save(settings));
  }

  Future<void> _save(UiWorkspaceSettings settings) async {
    final saved = await ref
        .read(workspaceSettingsServiceProvider)
        .save(settings);
    if (saved.isErr()) {
      AppLogger.warn('Could not remember the workspace: ${saved.err()}');
    }
  }
}
