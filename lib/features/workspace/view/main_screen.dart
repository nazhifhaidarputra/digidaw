import 'dart:async';
import 'dart:ui';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/floating_midi_keyboard_state.dart';
import 'package:karbeat/features/track/models/automation_lane_clipboard.dart';
import 'package:karbeat/features/track/services/automation_editor_service.dart';
import 'package:karbeat/app/providers/range_select_state.dart';
import 'package:karbeat/app/providers/clip_placement_state.dart';
import 'package:karbeat/app/providers/live_midi_state.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/piano_roll_state.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/recording_state.dart';
import 'package:karbeat/app/providers/transport_state.dart';
import 'package:karbeat/app/providers/workspace_state.dart';
import 'package:karbeat/core/constants/toolbar.dart';
import 'package:karbeat/app/providers/track_group_state.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/core/input/intents/song_timeline/playback_intent.dart';
import 'package:karbeat/core/input/intents/track_list/track_list_intent.dart';
import 'package:karbeat/core/input/intents/workspace/action_history_intent.dart';
import 'package:karbeat/core/input/intents/workspace/export_intent.dart';
import 'package:karbeat/core/input/intents/workspace/intent.dart';
import 'package:karbeat/core/input/intents/workspace/navigation_intent.dart';
import 'package:karbeat/core/input/intents/workspace/open_midi_keyboard_intent.dart';
import 'package:karbeat/core/input/intents/workspace/save_intent.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/widgets/shortcut_focus_anchor.dart';
import 'package:karbeat/features/setting/view/setting_screen.dart';
import 'package:karbeat/features/source/services/audio_source_import.dart';
import 'package:karbeat/features/track/view/track_group_dialogs.dart';
import 'package:karbeat/features/workspace/services/project_file_actions.dart';
import 'package:karbeat/features/workspace/services/workspace_navigation.dart';
import 'package:karbeat/features/workspace/view/project_export.dart';
import 'package:karbeat/features/workspace/view/startup_recovery_prompt.dart';
import 'package:karbeat/features/workspace/view/unsaved_changes_guard.dart';
import 'package:karbeat/features/workspace/view/main_content.dart';
import 'package:karbeat/features/workspace/view/side_panel.dart';
import 'package:karbeat/features/workspace/view/sidebar.dart';
import 'package:karbeat/features/piano_roll/view/floating_midi_keyboard.dart';
import 'package:karbeat/features/setting/services/appearance_settings_provider.dart';
import 'package:karbeat/features/workspace/view/workspace_background.dart';
import 'package:karbeat/shared/enums/global.dart';
import 'package:karbeat/src/rust/api/mixer.dart'
    show UiMixerChannelTarget_Track;
import 'package:karbeat/src/rust/api/track_group.dart' show UiTrackGroup;
import 'package:karbeat/src/rust/api/transport.dart';

class MainScreen extends ConsumerWidget {
  const MainScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    // Takes keep recording, and ended ones keep being saved, in every view.
    ref.listen(recordingProvider, (_, _) {});
    // Live MIDI follows the selected track in every view.
    ref.listen(liveMidiTrackProvider, (_, _) {});
    final currentContext = ref.watch(
      workspaceStateProvider.select((s) => s.currentToolbarContext),
    );
    final showMidiKeyboard = ref.watch(
      workspaceStateProvider.select((s) => s.floatingMidiKeyboardState.showed),
    );
    final showExportPanel = ref.watch(
      workspaceStateProvider.select((s) => s.showExportPanel),
    );
    final background = ref.watch(
      appearanceSettingsProvider.select(
        (state) => (
          // path: state.backgroundImagePath,
          fit: state.backgroundFit,
          crop: state.backgroundCrop,
          overlay: state.backgroundOverlayOpacity,
        ),
      ),
    );

    return Actions(
      // The export panel is modal: with no workspace actions to find, every
      // shortcut key passes through unhandled while it is open.
      actions: showExportPanel
          ? const <Type, Action<Intent>>{}
          : {
              SaveIntent: CallbackAction<SaveIntent>(
                onInvoke: (_) {
                  unawaited(saveCurrentProject(ref));
                  return null;
                },
              ),
              SaveAsIntent: CallbackAction<SaveAsIntent>(
                onInvoke: (_) {
                  unawaited(saveCurrentProject(ref, saveAs: true));
                  return null;
                },
              ),
              ExportIntent: CallbackAction<ExportIntent>(
                onInvoke: (_) {
                  ref.read(workspaceStateProvider.notifier).openExportPanel();
                  return null;
                },
              ),
              NewProjectIntent: CallbackAction<NewProjectIntent>(
                onInvoke: (_) {
                  unawaited(newProject(context, ref));
                  return null;
                },
              ),
              CancelSelectionIntent: CallbackAction<CancelSelectionIntent>(
                onInvoke: (_) {
                  _cancelSelection(ref);
                  return null;
                },
              ),
              OpenProjectIntent: CallbackAction<OpenProjectIntent>(
                onInvoke: (_) {
                  unawaited(openProject(context, ref));
                  return null;
                },
              ),
              UndoIntent: CallbackAction<UndoIntent>(
                onInvoke: (_) {
                  unawaited(_runHistoryAction(ref, undo: true));
                  return null;
                },
              ),
              RedoIntent: CallbackAction<RedoIntent>(
                onInvoke: (_) {
                  unawaited(_runHistoryAction(ref, undo: false));
                  return null;
                },
              ),
              TogglePlayIntent: CallbackAction<TogglePlayIntent>(
                onInvoke: (_) {
                  unawaited(_togglePlayback(ref));
                  return null;
                },
              ),
              StopIntent: CallbackAction<StopIntent>(
                onInvoke: (_) {
                  // The piano roll stops its pattern without rewinding the song.
                  if (ref.read(workspaceStateProvider).currentView ==
                      WorkspaceView.pianoRoll) {
                    unawaited(
                      ref
                          .read(pianoRollProvider.notifier)
                          .stopPatternPlayback(),
                    );
                  } else {
                    unawaited(ref.read(transportProvider.notifier).stop());
                  }
                  return null;
                },
              ),
              ToggleLoopIntent: CallbackAction<ToggleLoopIntent>(
                onInvoke: (_) {
                  unawaited(ref.read(transportProvider.notifier).toggleLoop());
                  return null;
                },
              ),
              ToggleMetronomeIntent: CallbackAction<ToggleMetronomeIntent>(
                onInvoke: (_) {
                  ref.read(transportProvider.notifier).toggleMetronomeActive();
                  return null;
                },
              ),
              ToggleSnapToGridIntent: CallbackAction<ToggleSnapToGridIntent>(
                onInvoke: (_) {
                  ref.read(workspaceStateProvider.notifier).toggleSnapToGrid();
                  return null;
                },
              ),
              ToggleFollowPlayheadIntent:
                  CallbackAction<ToggleFollowPlayheadIntent>(
                    onInvoke: (_) {
                      ref
                          .read(workspaceStateProvider.notifier)
                          .toggleFollowPlayhead();
                      return null;
                    },
                  ),
              ToggleResizeStretchIntent:
                  CallbackAction<ToggleResizeStretchIntent>(
                    onInvoke: (_) {
                      ref
                          .read(workspaceStateProvider.notifier)
                          .toggleResizeStretches();
                      return null;
                    },
                  ),
              ToTrackListScreenIntent: CallbackAction<ToTrackListScreenIntent>(
                onInvoke: (_) {
                  _showView(ref, WorkspaceView.trackList);
                  return null;
                },
              ),
              ToPianoRollScreenIntent: CallbackAction<ToPianoRollScreenIntent>(
                onInvoke: (_) {
                  _showView(ref, WorkspaceView.pianoRoll);
                  return null;
                },
              ),
              ToMixerScreenIntent: CallbackAction<ToMixerScreenIntent>(
                onInvoke: (_) {
                  _showView(ref, WorkspaceView.mixer);
                  return null;
                },
              ),
              ToSourceScreenIntent: CallbackAction<ToSourceScreenIntent>(
                onInvoke: (_) {
                  _showView(ref, WorkspaceView.source);
                  return null;
                },
              ),
              RecordSelectedTrackIntent:
                  CallbackAction<RecordSelectedTrackIntent>(
                    onInvoke: (_) {
                      unawaited(
                        ref
                            .read(recordingProvider.notifier)
                            .recordSelectedTrack(),
                      );
                      return null;
                    },
                  ),
              StopRecordingIntent: CallbackAction<StopRecordingIntent>(
                onInvoke: (_) {
                  unawaited(ref.read(recordingProvider.notifier).stopAll());
                  return null;
                },
              ),
              SelectTrackListToolIntent:
                  CallbackAction<SelectTrackListToolIntent>(
                    onInvoke: (intent) {
                      ref
                          .read(workspaceStateProvider.notifier)
                          .selectTool(intent.tool);
                      return null;
                    },
                  ),
              NudgeClipsIntent: CallbackAction<NudgeClipsIntent>(
                onInvoke: (intent) {
                  unawaited(
                    ref
                        .read(trackListStateProvider.notifier)
                        .nudgeSelectedClips(
                          steps: intent.steps,
                          grid: ref.read(workspaceStateProvider).gridSize,
                        ),
                  );
                  return null;
                },
              ),
              ToggleVirtualMidiKeyboardIntent:
                  CallbackAction<ToggleVirtualMidiKeyboardIntent>(
                    onInvoke: (_) {
                      ref
                          .read(workspaceStateProvider.notifier)
                          .toggleFloatingMidiKeyboard();
                      return null;
                    },
                  ),
              OpenSettingsIntent: CallbackAction<OpenSettingsIntent>(
                onInvoke: (_) {
                  Navigator.of(context, rootNavigator: true).push(
                    MaterialPageRoute<void>(
                      builder: (context) => const SettingScreen(),
                    ),
                  );
                  return null;
                },
              ),
              ImportAudioIntent: CallbackAction<ImportAudioIntent>(
                onInvoke: (_) {
                  unawaited(importAudioSource(context, ref));
                  return null;
                },
              ),
              CopyClipsIntent: CallbackAction<CopyClipsIntent>(
                onInvoke: (_) {
                  unawaited(_copySelectedClips(ref));
                  return null;
                },
              ),
              PasteClipsIntent: CallbackAction<PasteClipsIntent>(
                onInvoke: (_) {
                  unawaited(_paste(ref));
                  return null;
                },
              ),
              DuplicateClipsIntent: CallbackAction<DuplicateClipsIntent>(
                onInvoke: (_) {
                  unawaited(_duplicateSelection(ref));
                  return null;
                },
              ),
              DeleteClipsIntent: CallbackAction<DeleteClipsIntent>(
                onInvoke: (_) {
                  unawaited(
                    ref
                        .read(trackListStateProvider.notifier)
                        .deleteSelectedClips(),
                  );
                  return null;
                },
              ),
              CutClipsIntent: CallbackAction<CutClipsIntent>(
                onInvoke: (_) {
                  unawaited(_cutSelectedClips(ref));
                  return null;
                },
              ),
              QuantizeClipsIntent: CallbackAction<QuantizeClipsIntent>(
                onInvoke: (_) {
                  unawaited(
                    ref
                        .read(trackListStateProvider.notifier)
                        .quantizeSelectedClips(
                          ref.read(workspaceStateProvider).gridSize,
                        ),
                  );
                  return null;
                },
              ),
              QuantizeClipStartsIntent:
                  CallbackAction<QuantizeClipStartsIntent>(
                    onInvoke: (_) {
                      unawaited(
                        ref
                            .read(trackListStateProvider.notifier)
                            .quantizeSelectedClipStarts(
                              ref.read(workspaceStateProvider).gridSize,
                            ),
                      );
                      return null;
                    },
                  ),
              GroupTracksIntent: CallbackAction<GroupTracksIntent>(
                onInvoke: (_) {
                  unawaited(_groupTracks(context, ref));
                  return null;
                },
              ),
              RouteGroupToBusIntent: CallbackAction<RouteGroupToBusIntent>(
                onInvoke: (_) {
                  _onActiveGroup(
                    ref,
                    (group) => showRouteGroupToBusMenu(context, ref, group),
                  );
                  return null;
                },
              ),
              DeleteGroupIntent: CallbackAction<DeleteGroupIntent>(
                onInvoke: (_) {
                  _onActiveGroup(
                    ref,
                    (group) =>
                        ref.read(trackGroupProvider.notifier).delete(group.id),
                  );
                  return null;
                },
              ),
              DeleteGroupWithTracksIntent:
                  CallbackAction<DeleteGroupWithTracksIntent>(
                    onInvoke: (_) {
                      _onActiveGroup(
                        ref,
                        (group) =>
                            confirmDeleteGroupWithTracks(context, ref, group),
                      );
                      return null;
                    },
                  ),
              LegatoClipsIntent: CallbackAction<LegatoClipsIntent>(
                onInvoke: (_) {
                  unawaited(
                    ref
                        .read(trackListStateProvider.notifier)
                        .legatoSelectedClips(),
                  );
                  return null;
                },
              ),
            },
      child: UnsavedChangesGuard(
        child: StartupRecoveryPrompt(
          child: ShortcutFocusAnchor(
            child: Scaffold(
              backgroundColor: Theme.of(context).colorScheme.surface,
              body: Stack(
                children: [
                  Positioned.fill(
                    child: WorkspaceBackground(
                      fit: background.fit,
                      crop: background.crop,
                      overlayOpacity: background.overlay,
                    ),
                  ),
                  const Row(
                    children: [
                      Sidebar(),
                      Expanded(child: MainContent()),
                    ],
                  ),
                  // Optimized Context Panel Overlay
                  if (currentContext != ToolbarMenuContextGroup.none)
                    Positioned(
                      left: 60,
                      top: 0,
                      bottom: 0,
                      child: _buildContextPanel(context, ref, currentContext),
                    ),

                  if (showMidiKeyboard) const FloatingMidiKeyboard(),
                  if (showExportPanel) ...[
                    Positioned.fill(
                      child: GestureDetector(
                        onTap: () {
                          // ref.read(karbeatStateProvider).closeExportPanel();
                        },
                        child: BackdropFilter(
                          filter: ImageFilter.blur(sigmaX: 5.0, sigmaY: 5.0),
                          child: Container(color: Colors.black.withAlpha(100)),
                        ),
                      ),
                    ),

                    // Export panel
                    Positioned.fill(
                      child: ProjectExportPanel(
                        onClose: () {
                          ref
                              .read(workspaceStateProvider.notifier)
                              .closeExportPanel();
                        },
                      ),
                    ),
                  ],
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

  /// Shows [view]. Pressing the shortcut of the view already shown keeps the
  /// piano roll's open pattern.
  void _showView(WidgetRef ref, WorkspaceView view) {
    if (ref.read(workspaceStateProvider).currentView == view) return;
    showWorkspaceView(ref, view);
  }

  /// Clears every selection and ends a clip placement in progress. With
  /// nothing selected, a second Escape clears the time range kept on the ruler.
  void _cancelSelection(WidgetRef ref) {
    final range = ref.read(rangeSelectProvider);
    if (!ref.read(trackListStateProvider).hasSelection && !range.isSelecting) {
      ref.read(rangeSelectProvider.notifier).clearTimeRange();
    }
    ref.read(trackListStateProvider.notifier).deselectAllClips();
    ref.read(trackGroupProvider.notifier).select(null);
    ref.read(rangeSelectProvider.notifier).cancel();
    ref.read(clipPlacementProvider.notifier).cancelPlacement();
    ref.read(automationEditorProvider.notifier).clearSelection();
    ref.read(pianoRollProvider.notifier).clearNoteSelection();
    ref.read(workspaceStateProvider.notifier).hideInteractionPanel();
  }

  Future<void> _runHistoryAction(WidgetRef ref, {required bool undo}) async {
    final project = ref.read(projectProvider.notifier);
    await (undo ? project.undoLastAction() : project.redoLastAction());
  }

  /// Opens the group dialog with the shown track and the tracks of the
  /// selected clips ticked.
  Future<void> _groupTracks(BuildContext context, WidgetRef ref) {
    final shown = switch (ref.read(mixerChannelPanelTargetProvider)) {
      UiMixerChannelTarget_Track(:final field0) => field0,
      _ => null,
    };
    return showGroupTracksDialog(
      context,
      ref,
      selected: ISet({
        ?shown,
        ...ref.read(trackListStateProvider).selectedClips.keys,
      }),
    );
  }

  /// Runs [action] on the group of the current selection, or says how to pick
  /// one.
  void _onActiveGroup(
    WidgetRef ref,
    Future<void> Function(UiTrackGroup group) action,
  ) {
    final group = ref.read(activeTrackGroupProvider);
    if (group == null) {
      ref
          .read(notificationProvider.notifier)
          .info(
            tr('track-group-none-active'),
            title: tr('track-group-none-active-title'),
          );
      return;
    }
    unawaited(action(group));
  }

  /// Regions of the single lane holding the whole selection, if it is one.
  (int, List<int>)? _selectedLaneRegions(WidgetRef ref) {
    final selection = ref.read(trackListStateProvider);
    final laneId = selection.selectedRegionLaneId;
    if (laneId == null) return null;
    return (laneId, selection.regionsSelectedOn(laneId).toList());
  }

  /// Pastes copied regions where a lane was last clicked, else clips at the
  /// last timeline click.
  Future<void> _paste(WidgetRef ref) async {
    final editor = ref.read(automationEditorProvider);
    final laneId = editor.pasteLaneId;
    if (editor.clipboard is AutomationLanePointClipboardRegions &&
        laneId != null) {
      await ref
          .read(automationEditorProvider.notifier)
          .pasteRegions(laneId: laneId, atTick: editor.pasteTickFor(laneId));
      return;
    }
    await ref.read(trackListStateProvider.notifier).pasteClipsAtLastClick();
  }

  Future<void> _duplicateSelection(WidgetRef ref) async {
    final regions = _selectedLaneRegions(ref);
    if (regions != null) {
      await ref
          .read(automationEditorProvider.notifier)
          .duplicateRegions(regions.$1, regions.$2);
      return;
    }
    await ref.read(trackListStateProvider.notifier).duplicateSelectedClips();
  }

  Future<void> _copySelectedClips(WidgetRef ref) async {
    final regions = _selectedLaneRegions(ref);
    if (regions != null) {
      await ref
          .read(automationEditorProvider.notifier)
          .copyRegions(regions.$1, regions.$2);
      return;
    }
    await ref
        .read(trackListStateProvider.notifier)
        .copyClips(ref.read(trackListStateProvider).selectedClips);
  }

  Future<void> _cutSelectedClips(WidgetRef ref) async {
    final regions = _selectedLaneRegions(ref);
    if (regions != null) {
      await ref
          .read(automationEditorProvider.notifier)
          .cutRegions(regions.$1, regions.$2);
      return;
    }
    await ref
        .read(trackListStateProvider.notifier)
        .cutClips(ref.read(trackListStateProvider).selectedClips);
  }

  Future<void> _togglePlayback(WidgetRef ref) async {
    try {
      final context = ref.read(projectProvider.notifier).dawContext;
      if (ref.read(workspaceStateProvider).currentView ==
          WorkspaceView.pianoRoll) {
        final pianoRoll = ref.read(pianoRollProvider);
        if (pianoRoll.editingPatternId == null ||
            pianoRoll.previewGeneratorId == null) {
          return;
        }
        await ref.read(pianoRollProvider.notifier).togglePatternPlayback();
        return;
      }

      await togglePlaybackWithMode(
        ctx: context,
        playbackMode: const PlaybackModeDto.song(),
      );
    } catch (error, stackTrace) {
      AppLogger.error(
        'Failed to toggle playback',
        error: error,
        stackTrace: stackTrace,
      );
      ref
          .read(notificationProvider.notifier)
          .error(error, stackTrace: stackTrace);
    }
  }

  Widget _buildContextPanel(
    BuildContext context,
    WidgetRef ref,
    ToolbarMenuContextGroup currentContext,
  ) {
    final group = ToolbarConstants.menuGroups.firstWhere(
      (g) => g.id == currentContext,
    );

    return ContextPanel(
      group: group,
      onAction: (action) {
        final state = ref.read(workspaceStateProvider.notifier);
        state.closeContextPanel();
        action.callback?.call(context, ref);
      },
      onClose: () =>
          ref.read(workspaceStateProvider.notifier).closeContextPanel(),
    );
  }
}
