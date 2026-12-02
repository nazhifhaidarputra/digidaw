import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/piano_roll_state.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/app/providers/workspace_state.dart';
import 'package:karbeat/shared/enums/global.dart';
import 'package:karbeat/src/rust/api/project.dart';

/// Switches the workspace to [view]. The piano roll opens the pattern of the
/// focused MIDI clip, or no pattern when no MIDI clip is focused.
void showWorkspaceView(WidgetRef ref, WorkspaceView view) {
  if (view != WorkspaceView.pianoRoll) {
    ref.read(workspaceStateProvider.notifier).navigateTo(view);
    return;
  }

  final selection = ref.read(trackListStateProvider);
  final trackId = selection.selectedTrackId;
  final clipId = selection.focusClipId;
  final track = trackId == null
      ? null
      : ref.read(projectProvider).value?.tracks[trackId];
  final clip = clipId == null
      ? null
      : track?.clips.where((clip) => clip.id == clipId).firstOrNull;

  if (clip?.source case UiClipSource_Midi(:final patternId)) {
    ref
        .read(pianoRollProvider.notifier)
        .openPattern(patternId, previewGeneratorId: track?.generatorId);
    ref.read(workspaceStateProvider.notifier).openPattern(patternId);
    return;
  }

  ref.read(pianoRollProvider.notifier).clearEditingPattern();
  ref.read(workspaceStateProvider.notifier).openPianoRoll();
}
