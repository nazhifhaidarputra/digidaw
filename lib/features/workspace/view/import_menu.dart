import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/input/input.dart';
import 'package:karbeat/core/input/shortcut_models.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';
import 'package:karbeat/features/source/services/audio_source_import.dart';
import 'package:karbeat/features/source/services/midi_file_import.dart';
import 'package:karbeat/generated/shortcuts/shortcut_keys.dart';
import 'package:karbeat/shared/models/menu_group.dart';

/// The rows of the Import submenu: audio into the source list, and MIDI files
/// as new sampler tracks. Every row acts through [run], which closes the menus
/// first.
List<DropdownEntry> importEntries(WidgetRef ref, DawToolbarMenuRunner run) {
  final chord = ref.watch(
    activeShortcutChordProvider(WorkspaceShortcutKeys.importAudio),
  );
  return [
    DropdownItem(
      key: const ValueKey('import-audio'),
      label: tr('app-menu-import-audio'),
      leading: const Icon(Icons.audio_file, size: 18),
      trailing: chord == null ? null : Text(shortcutLabel(chord)),
      onSelected: () => run(importAudioSource),
    ),
    DropdownItem(
      key: const ValueKey('import-midi'),
      label: tr('app-menu-import-midi'),
      leading: const Icon(Icons.piano, size: 18),
      onSelected: () => run(importMidiFileWithPicker),
    ),
  ];
}
