import 'package:karbeat/core/file_picker/file_picker.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/shared/models/export_audio.dart';

export 'package:karbeat/core/file_picker/file_type_filter.dart'
    show withFileExtension;

/// Native file extension for DigiDAW projects.
const dgdawProjectExtension = 'dgdaw';

/// Extension used by projects saved before the `.dgdaw` format.
const karbeatProjectExtension = 'karbeat';

/// Project save filter.
FileTypeFilter get dgdawProjectTypeGroup => FileTypeFilter(
  label: tr('workspace-file-type-project'),
  extensions: const [dgdawProjectExtension],
);

/// Legacy project filter, kept so old `.karbeat` projects can still be opened.
FileTypeFilter get karbeatProjectTypeGroup => FileTypeFilter(
  label: tr('workspace-file-type-karbeat-project'),
  extensions: const [karbeatProjectExtension],
);

/// File extension for mixer channel templates.
const channelTemplateExtension = 'effch';

/// Channel template filter.
FileTypeFilter get channelTemplateTypeGroup => FileTypeFilter(
  label: tr('workspace-file-type-channel-template'),
  extensions: const [channelTemplateExtension],
);

/// Whether [path] names a project file this app can open.
bool isSupportedProjectFile(String path) {
  final lower = path.toLowerCase();
  return lower.endsWith('.$dgdawProjectExtension') ||
      lower.endsWith('.$karbeatProjectExtension');
}

/// Opens the project chooser, restricted to supported project files and
/// starting in [initialDirectory] when given.
///
/// Returns `null` when the user cancels.
Future<String?> pickProjectFileToOpen({String? initialDirectory}) async {
  final path = await pickFile(
    purpose: FilePickerPurpose.project,
    title: tr('workspace-file-open-project'),
    filters: [dgdawProjectTypeGroup, karbeatProjectTypeGroup],
    initialDirectory: initialDirectory,
  );
  return path != null && isSupportedProjectFile(path) ? path : null;
}

/// Opens the save chooser, starting in [initialDirectory] when given, and
/// returns a path ending in `.dgdaw`.
///
/// Returns `null` when the user cancels.
Future<String?> pickProjectFileToSave({String? initialDirectory}) {
  return pickSaveFile(
    purpose: FilePickerPurpose.project,
    title: tr('workspace-file-save-project'),
    filter: dgdawProjectTypeGroup,
    suggestedName: 'untitled.$dgdawProjectExtension',
    initialDirectory: initialDirectory,
  );
}

/// File dialog filter for an export format.
FileTypeFilter audioExportTypeGroup(String extension) {
  final normalizedExtension = extension.toLowerCase();
  return FileTypeFilter(
    label: normalizedExtension == ExportFormat.midi.extension
        ? ExportFormat.midi.label
        : tr('workspace-file-type-audio', {
            'format': normalizedExtension.toUpperCase(),
            'extension': normalizedExtension,
          }),
    extensions: [normalizedExtension],
  );
}

/// Opens the export save chooser locked to [extension], starting in
/// [initialDirectory] when given, and returns a matching path.
///
/// Returns `null` when the user cancels.
Future<String?> pickAudioExportFileToSave({
  required String fileName,
  required String extension,
  String? initialDirectory,
}) {
  return pickSaveFile(
    purpose: FilePickerPurpose.audioExport,
    title: tr('workspace-export-title'),
    filter: audioExportTypeGroup(extension),
    suggestedName: withFileExtension(fileName, extension),
    confirmLabel: tr('workspace-file-export'),
    initialDirectory: initialDirectory,
  );
}

/// Suggested file name for a template of the channel called [channelName].
///
/// Characters that file systems reject in a name are replaced.
String channelTemplateFileName(String channelName) {
  final name = channelName.replaceAll(RegExp(r'[/\\:*?"<>|]'), '_');
  return '$name.$channelTemplateExtension';
}

/// Opens the save chooser for a channel template and returns a path ending in
/// `.effch`.
///
/// Returns `null` when the user cancels.
Future<String?> pickChannelTemplateFileToSave(String channelName) {
  return pickSaveFile(
    purpose: FilePickerPurpose.channelTemplate,
    title: tr('workspace-file-save-template'),
    filter: channelTemplateTypeGroup,
    suggestedName: channelTemplateFileName(channelName),
  );
}

/// Opens the chooser for a channel template to load.
///
/// Returns `null` when the user cancels.
Future<String?> pickChannelTemplateFileToOpen() {
  return pickFile(
    purpose: FilePickerPurpose.channelTemplate,
    title: tr('workspace-file-open-template'),
    filters: [channelTemplateTypeGroup],
  );
}
