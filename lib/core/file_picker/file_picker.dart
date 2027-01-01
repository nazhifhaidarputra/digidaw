import 'dart:io';

import 'package:file_picker/file_picker.dart' as native;
import 'package:flutter/material.dart';
import 'package:karbeat/core/file_picker/file_picker_dialog.dart';
import 'package:karbeat/core/file_picker/file_type_filter.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/src/rust/api/settings.dart' as settings_api;

export 'package:karbeat/core/file_picker/file_type_filter.dart';

/// What a picker is opened for. Each remembers its own folder; the names are
/// stored in the settings.
enum FilePickerPurpose {
  project,
  audioExport,
  channelTemplate,
  audio,
  midi,
  sampleFolder,
  pluginFolder,
  defaultFolder,
  image,
  font,
  colorTheme,
  log,
  crashReport,
}

/// Navigator the file picker opens in, so services without a build context can
/// ask for files.
final filePickerNavigatorKey = GlobalKey<NavigatorState>();

/// Whether the app draws the picker itself. Phones and the macOS sandbox only
/// grant access to files chosen in the system's picker.
bool get _drawsPicker => Platform.isLinux || Platform.isWindows;

/// Asks for an existing file. Returns null when the user cancels.
///
/// Opens in [initialDirectory], or else where the last file of this [purpose]
/// was.
Future<String?> pickFile({
  required FilePickerPurpose purpose,
  required String title,
  required List<FileTypeFilter> filters,
  String? initialDirectory,
}) async {
  final paths = await _open(
    purpose: purpose,
    title: title,
    filters: filters,
    initialDirectory: initialDirectory,
    allowsMultiple: false,
  );
  return paths.firstOrNull;
}

/// Asks for one or more existing files. Returns none when the user cancels.
///
/// Opens where the last file of this [purpose] was.
Future<List<String>> pickFiles({
  required FilePickerPurpose purpose,
  required String title,
  required List<FileTypeFilter> filters,
}) => _open(
  purpose: purpose,
  title: title,
  filters: filters,
  allowsMultiple: true,
);

Future<List<String>> _open({
  required FilePickerPurpose purpose,
  required String title,
  required List<FileTypeFilter> filters,
  required bool allowsMultiple,
  String? initialDirectory,
}) async {
  if (_drawsPicker) {
    return _choose(
      purpose: purpose,
      mode: FilePickerMode.open,
      title: title,
      confirmLabel: tr('common-file-open'),
      filters: filters,
      initialDirectory: initialDirectory,
      allowsMultiple: allowsMultiple,
    );
  }
  final audio = filters.every((filter) => filter.isAudio);
  final result = await native.FilePicker.pickFiles(
    dialogTitle: title,
    initialDirectory: initialDirectory,
    type: audio ? native.FileType.audio : native.FileType.custom,
    allowedExtensions: audio ? null : _extensions(filters),
    allowMultiple: allowsMultiple,
  );
  return [...?result?.paths.nonNulls];
}

/// Asks where to save a file. Returns null when the user cancels, or a path
/// ending in an extension of [filter].
///
/// Opens in [initialDirectory], or else where the last file of this [purpose]
/// was.
Future<String?> pickSaveFile({
  required FilePickerPurpose purpose,
  required String title,
  required FileTypeFilter filter,
  required String suggestedName,
  String? confirmLabel,
  String? initialDirectory,
}) async {
  if (_drawsPicker) {
    return _show(
      purpose: purpose,
      mode: FilePickerMode.save,
      title: title,
      confirmLabel: confirmLabel ?? tr('common-save'),
      filters: [filter],
      suggestedName: suggestedName,
      initialDirectory: initialDirectory,
    );
  }
  final path = await native.FilePicker.saveFile(
    dialogTitle: title,
    initialDirectory: initialDirectory,
    fileName: suggestedName,
    type: native.FileType.custom,
    allowedExtensions: filter.extensions,
  );
  return path == null ? null : filter.complete(path);
}

/// Asks for a folder. Returns null when the user cancels.
///
/// Opens in [initialDirectory], or else in the last folder of this [purpose].
Future<String?> pickFolder({
  required FilePickerPurpose purpose,
  required String title,
  String? initialDirectory,
}) {
  if (_drawsPicker) {
    return _show(
      purpose: purpose,
      mode: FilePickerMode.folder,
      title: title,
      confirmLabel: tr('common-file-choose-folder'),
      initialDirectory: initialDirectory,
    );
  }
  return native.FilePicker.getDirectoryPath(
    dialogTitle: title,
    initialDirectory: initialDirectory,
  );
}

List<String> _extensions(List<FileTypeFilter> filters) => [
  for (final filter in filters) ...filter.extensions,
];

Future<String?> _show({
  required FilePickerPurpose purpose,
  required FilePickerMode mode,
  required String title,
  required String confirmLabel,
  List<FileTypeFilter> filters = const [],
  String suggestedName = '',
  String? initialDirectory,
}) async {
  final paths = await _choose(
    purpose: purpose,
    mode: mode,
    title: title,
    confirmLabel: confirmLabel,
    filters: filters,
    suggestedName: suggestedName,
    initialDirectory: initialDirectory,
  );
  return paths.firstOrNull;
}

/// Shows the app's own picker. Returns no paths when the user cancels.
Future<List<String>> _choose({
  required FilePickerPurpose purpose,
  required FilePickerMode mode,
  required String title,
  required String confirmLabel,
  required List<FileTypeFilter> filters,
  String suggestedName = '',
  String? initialDirectory,
  bool allowsMultiple = false,
}) async {
  final startFolder = initialDirectory ?? await _lastFolder(purpose);
  final navigator = filePickerNavigatorKey.currentState;
  if (navigator == null || !navigator.mounted) {
    throw StateError('The file picker has no window to open in');
  }
  final choice = await showDialog<FilePickerChoice>(
    context: navigator.context,
    barrierDismissible: false,
    builder: (context) => FilePickerDialog(
      mode: mode,
      title: title,
      confirmLabel: confirmLabel,
      filters: filters,
      suggestedName: suggestedName,
      startFolder: startFolder,
      allowsMultiple: allowsMultiple,
    ),
  );
  if (choice == null) return const [];

  final saved = await attemptAsync(
    () => settings_api.saveFileDialogFolder(
      kind: purpose.name,
      folder: choice.folder,
    ),
  );
  if (saved case Error(:final error)) {
    AppLogger.warn('Could not remember the folder of the file picker: $error');
  }
  return choice.paths;
}

Future<String?> _lastFolder(FilePickerPurpose purpose) async {
  final folders = await attemptAsync(settings_api.loadFileDialogFolders);
  return switch (folders) {
    Ok(:final value) => value[purpose.name],
    Error() => null,
  };
}
