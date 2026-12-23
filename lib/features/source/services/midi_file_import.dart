import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/blocking_task_provider.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/file_picker/file_picker.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';

/// Opens the MIDI file picker and imports the chosen file as one undo step:
/// each of its tracks becomes a MIDI track played by a new sampler, with one
/// clip of its notes from the song start.
Future<void> importMidiFileWithPicker(
  BuildContext context,
  WidgetRef ref,
) async {
  final path = await _pickMidiFile(ref);
  if (path == null || !context.mounted) return;

  final projectNotifier = ref.read(projectProvider.notifier);
  final result = await ref
      .read(blockingTaskProvider.notifier)
      .run(
        label: tr('source-importing-midi'),
        task: () => projectNotifier.importMidiFile(path),
      );
  if (result case Ok(:final value)) {
    final bpm = value.bpm;
    ref
        .read(notificationProvider.notifier)
        .info(
          bpm == null
              ? tr('source-midi-imported', {
                  'tracks': value.tracks,
                  'notes': value.notes,
                })
              : tr('source-midi-imported-with-tempo', {
                  'tracks': value.tracks,
                  'notes': value.notes,
                  'bpm': bpm.toStringAsFixed(1),
                }),
          title: tr('source-midi-imported-title'),
        );
  }
}

/// The path of a MIDI file the user picks, or `null` when they cancel or the
/// picker fails, which is reported.
Future<String?> _pickMidiFile(WidgetRef ref) async {
  try {
    return await pickFile(
      purpose: FilePickerPurpose.midi,
      title: tr('source-choose-midi'),
      filters: [
        FileTypeFilter(
          label: tr('common-file-type-midi'),
          extensions: const ['mid', 'midi'],
        ),
      ],
    );
  } catch (error, stackTrace) {
    AppLogger.error('Could not select a MIDI file: $error');
    ref
        .read(notificationProvider.notifier)
        .error(
          error,
          title: tr('source-could-not-select-midi'),
          stackTrace: stackTrace,
        );
    return null;
  }
}
