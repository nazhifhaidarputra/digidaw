import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter/scheduler.dart';
import 'package:karbeat/app/providers/telemetry_polling_suppression.dart';
import 'package:karbeat/app/providers/mixer_state.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/piano_roll_state.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/workspace_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/workspace/view/control_panel.dart';
import 'package:karbeat/features/mixer/view/mixer_screen.dart';
import 'package:karbeat/features/piano_roll/view/piano_roll_screen.dart';
import 'package:karbeat/features/source/view/source_list_screen.dart';
import 'package:karbeat/features/setting/services/appearance_settings_provider.dart';
import 'package:karbeat/features/setting/services/workspace_settings_provider.dart';
import 'package:karbeat/features/track/view/track_list_screen.dart';
import 'package:karbeat/features/workspace/view/workspace_info_bar.dart';
import 'package:karbeat/shared/enums/global.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:multi_split_view/multi_split_view.dart';

class MainContent extends ConsumerStatefulWidget {
  const MainContent({super.key});

  @override
  ConsumerState<MainContent> createState() => _MainContentState();
}

class _MainContentState extends ConsumerState<MainContent>
    with SingleTickerProviderStateMixin {
  late final Ticker _mixerTelemetryTicker;
  late final DawContext _dawContext;
  late final ProviderSubscription<WorkspaceView> _workspaceSubscription;
  late final ProviderSubscription<int?> _patternSubscription;

  /// Kept here so the information bar keeps its height when the window gets
  /// narrow for a while. Starts at the height the bar was last left at.
  late final MultiSplitViewController _infoBarSplitController;
  bool _telemetryActive = false;
  static const _telemetryInterval = Duration(microseconds: 33333);
  Duration _lastTelemetryPoll = -_telemetryInterval;

  @override
  void initState() {
    super.initState();
    _infoBarSplitController = WorkspaceInfoBarSplit.createController(
      height: ref.read(workspaceSettingsProvider).topBarHeight,
    );
    _dawContext = ref.read(projectProvider.notifier).dawContext;
    _mixerTelemetryTicker = createTicker((elapsed) {
      // The engine publishes telemetry at ~30 Hz; polling at display refresh
      // would only re-read the same snapshot across FFI.
      if (elapsed - _lastTelemetryPoll < _telemetryInterval) return;
      _lastTelemetryPoll = elapsed;
      if (ref.read(telemetryPollingSuppressionProvider) != 0) return;
      ref.read(mixerStateProvider.notifier).pollTelemetry();
    });
    _workspaceSubscription = ref.listenManual(
      workspaceStateProvider.select((state) => state.currentView),
      (_, view) => _setTelemetryActive(_showsMixerMeters(view)),
    );
    // The piano roll screen is rebuilt when the workspace view changes, so playback can only
    // follow the opened pattern from a listener that is always mounted.
    _patternSubscription = ref.listenManual(
      pianoRollProvider.select((state) => state.editingPatternId),
      (previous, next) {
        if (next == null || previous == next) return;
        unawaited(
          ref.read(pianoRollProvider.notifier).followPlaybackPattern(next),
        );
      },
    );
    _setTelemetryActive(
      _showsMixerMeters(ref.read(workspaceStateProvider).currentView),
    );
  }

  bool _showsMixerMeters(WorkspaceView view) {
    return view == WorkspaceView.trackList || view == WorkspaceView.mixer;
  }

  void _setTelemetryActive(bool active) {
    if (_telemetryActive == active) return;
    _telemetryActive = active;
    if (active) {
      // A restarted ticker counts elapsed from zero again.
      _lastTelemetryPoll = -_telemetryInterval;
      _mixerTelemetryTicker.start();
    } else {
      _mixerTelemetryTicker.stop();
    }
    unawaited(_updateTelemetrySubscription(active));
  }

  Future<void> _updateTelemetrySubscription(bool active) async {
    try {
      await setMixerTelemetrySubs(ctx: _dawContext, active: active);
    } catch (error) {
      AppLogger.error('Could not update mixer telemetry subscription: $error');
      ref
          .read(notificationProvider.notifier)
          .error(error, title: tr('workspace-mixer-telemetry-unavailable'));
    }
  }

  @override
  void dispose() {
    _workspaceSubscription.close();
    _patternSubscription.close();
    if (_telemetryActive) {
      unawaited(_updateTelemetrySubscription(false));
    }
    _mixerTelemetryTicker.dispose();
    _infoBarSplitController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final currentView = ref.watch(
      workspaceStateProvider.select((s) => s.currentView),
    );
    final hasBackground = ref.watch(
      appearanceSettingsProvider.select(
        (state) => state.backgroundImagePath != null,
      ),
    );

    return Container(
      color: hasBackground ? Colors.transparent : colors.surface,
      child: LayoutBuilder(
        builder: (context, constraints) {
          // Information only fits beside the editor on large screens.
          final showInfoBar =
              DockDensity.forWidth(constraints.maxWidth) == DockDensity.wide;
          return Column(
            children: [
              if (!showInfoBar)
                const SafeArea(
                  bottom: false,
                  left: false,
                  child: WorkspaceUpdateBar(),
                ),
              Expanded(
                child: showInfoBar
                    ? SafeArea(
                        bottom: false,
                        left: false,
                        right: false,
                        child: WorkspaceInfoBarSplit(
                          controller: _infoBarSplitController,
                          onResized: ref
                              .read(workspaceSettingsProvider.notifier)
                              .rememberTopBarHeight,
                          child: _buildMainContentNavigator(currentView),
                        ),
                      )
                    : _buildMainContentNavigator(currentView),
              ),
              // Floating action panels in the views sit right above the dock.
              SafeArea(
                top: false,
                left: false,
                child: const WorkspaceControlDock(),
              ),
            ],
          );
        },
      ),
    );
  }

  Widget _buildMainContentNavigator(WorkspaceView currentView) {
    final navigatorKey = _MainContentNavigatorKey(currentView);

    return NavigatorPopHandler<Object?>(
      onPopWithResult: (result) {
        navigatorKey.currentState?.pop(result);
      },
      child: Navigator(
        key: navigatorKey,
        onGenerateRoute: (settings) => MaterialPageRoute<void>(
          settings: settings,
          builder: (_) => _buildWorkspaceView(currentView),
        ),
      ),
    );
  }

  Widget _buildWorkspaceView(WorkspaceView currentView) {
    switch (currentView) {
      case WorkspaceView.trackList:
        return const TrackListScreen();
      case WorkspaceView.source:
        return SourceListScreen();
      case WorkspaceView.pianoRoll:
        return const PianoRollScreen();
      case WorkspaceView.mixer:
        return const MixerScreen();
    }
  }
}

/// Keeps detail routes scoped below the control panel. Changing the top-level
/// workspace view produces a different key, discarding that view's detail
/// stack and showing the new workspace root immediately.
class _MainContentNavigatorKey extends GlobalObjectKey<NavigatorState> {
  const _MainContentNavigatorKey(super.value);
}
