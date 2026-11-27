import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/input/input.dart';
import 'package:karbeat/core/input/shortcut_models.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/source/services/audio_source_import.dart';
import 'package:karbeat/features/source/services/midi_file_import.dart';
import 'package:karbeat/generated/shortcuts/shortcut_keys.dart';
import 'package:karbeat/shared/models/menu_group.dart';

/// The items of the Import submenu: audio into the source list, and MIDI
/// files as new sampler tracks. Every item acts through [run], which closes
/// the menus first.
class ImportMenuItems extends ConsumerWidget {
  const ImportMenuItems({super.key, required this.run});

  /// Closes the menus and runs a callback.
  final void Function(DawToolbarMenuActionCallback callback) run;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final chord = ref.watch(
      activeShortcutChordProvider(WorkspaceShortcutKeys.importAudio),
    );
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        MenuItemButton(
          key: const ValueKey('import-audio'),
          leadingIcon: const Icon(Icons.audio_file, size: 18),
          trailingIcon: chord == null ? null : Text(shortcutLabel(chord)),
          onPressed: () => run(importAudioSource),
          child: Text(tr('app-menu-import-audio')),
        ),
        MenuItemButton(
          key: const ValueKey('import-midi'),
          leadingIcon: const Icon(Icons.piano, size: 18),
          onPressed: () => run(importMidiFileWithPicker),
          child: Text(tr('app-menu-import-midi')),
        ),
      ],
    );
  }
}
