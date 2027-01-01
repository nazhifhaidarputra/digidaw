import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/blocking_task_provider.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/core/file_picker/file_picker.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/source/services/audio_waveform_services.dart';

/// Opens the audio picker and imports the chosen file into the source list.
///
/// Shared by the Source view's add button and the Ctrl+I shortcut so both
/// paths use the same blocking task, error reporting, and cache refresh.
Future<void> importAudioSource(BuildContext context, WidgetRef ref) async {
  await pickAndImportAudioSource(context, ref);
}

/// Opens the audio picker, imports the chosen file into the source list, and
/// returns the new source's id; `null` when the user cancels or the import
/// fails, which is reported.
Future<int?> pickAndImportAudioSource(
  BuildContext context,
  WidgetRef ref,
) async {
  final path = await _pickAudioFile(ref);
  if (path == null || !context.mounted) return null;

  final projectNotifier = ref.read(projectProvider.notifier);
  final importResult = await ref
      .read(blockingTaskProvider.notifier)
      .run(
        label: tr('source-loading-audio'),
        task: () => projectNotifier.loadAudioSource(path),
      );

  if (!context.mounted) return null;
  if (importResult case Ok(:final value)) {
    ref.invalidate(audioSourcesProvider);
    return value;
  }
  return null;
}

/// Opens the audio picker for several files, imports the first [most] of them
/// into the source list, and returns the ids of the new sources. Failed
/// imports are reported and left out. [onTooMany] is told how many files were
/// past [most].
Future<List<int>> pickAndImportAudioSources(
  BuildContext context,
  WidgetRef ref, {
  required int most,
  required ValueChanged<int> onTooMany,
}) async {
  final paths = await _pick(
    ref,
    () => pickFiles(
      purpose: FilePickerPurpose.audio,
      title: tr('source-choose-audio'),
      filters: [FileTypeFilter.audio()],
    ),
  );
  if (paths == null || paths.isEmpty || !context.mounted) return const [];

  final projectNotifier = ref.read(projectProvider.notifier);
  final imported = <int>[];
  for (final path in paths.take(most)) {
    if (!context.mounted) break;
    final result = await ref
        .read(blockingTaskProvider.notifier)
        .run(
          label: tr('source-loading-audio'),
          task: () => projectNotifier.loadAudioSource(path),
        );
    if (result case Ok(:final value)) imported.add(value);
  }
  if (!context.mounted) return const [];
  ref.invalidate(audioSourcesProvider);
  if (paths.length > most) onTooMany(paths.length - most);
  return imported;
}

/// Opens the audio picker and swaps the audio of source [sourceId] for the
/// chosen file. Clips that play the source keep their place.
Future<void> replaceAudioSourceWithPicker(
  BuildContext context,
  WidgetRef ref,
  int sourceId,
) async {
  final path = await _pickAudioFile(ref);
  if (path == null || !context.mounted) return;

  final projectNotifier = ref.read(projectProvider.notifier);
  final result = await ref
      .read(blockingTaskProvider.notifier)
      .run(
        label: tr('source-loading-audio'),
        task: () => projectNotifier.replaceAudioSource(sourceId, path),
      );
  if (!context.mounted || result.isErr()) return;
  ref
    ..invalidate(audioSourcesProvider)
    ..invalidate(audioPropertiesProvider(sourceId))
    ..invalidate(audioWaveformHandleProvider(sourceId))
    ..invalidate(trackWaveformProvider);
  await ref.read(trackListStateProvider.notifier).syncTracks();
}

/// The path of an audio file the user picks, or `null` when they cancel or
/// the picker fails, which is reported.
Future<String?> _pickAudioFile(WidgetRef ref) => _pick(
  ref,
  () => pickFile(
    purpose: FilePickerPurpose.audio,
    title: tr('source-choose-audio'),
    filters: [FileTypeFilter.audio()],
  ),
);

/// Runs a picker. Returns null when it fails, which is reported.
Future<T?> _pick<T>(WidgetRef ref, Future<T?> Function() picker) async {
  try {
    return await picker();
  } catch (error, stackTrace) {
    AppLogger.error('Could not select an audio file: $error');
    ref
        .read(notificationProvider.notifier)
        .error(
          error,
          title: tr('source-could-not-select-audio'),
          stackTrace: stackTrace,
        );
    return null;
  }
}
