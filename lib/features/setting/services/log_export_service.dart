import 'dart:io';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/file_picker/file_picker.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/log_models.dart';
import 'package:karbeat/core/utils/result_type.dart';

class LogExportService {
  Future<Result<String?>> export(IList<AppLogEntry> entries) {
    return attemptAsync(() async {
      final path = await pickSaveFile(
        purpose: FilePickerPurpose.log,
        title: tr('settings-logs-export-dialog'),
        suggestedName: 'digidaw.log',
        filter: FileTypeFilter(
          label: tr('common-file-type-log'),
          extensions: const ['log', 'txt'],
        ),
      );
      if (path == null) return null;
      await File(path).writeAsString(format(entries));
      return path;
    });
  }

  static String format(Iterable<AppLogEntry> entries) {
    return entries
        .map((entry) {
          final error = entry.errorSummary;
          final target = entry.target;
          return '${entry.timestamp.toIso8601String()} '
              '[${entry.source.label.toUpperCase()}] '
              '[${entry.level.name.toUpperCase()}] '
              '${target == null ? '' : '$target: '}${entry.message}'
              '${error == null ? '' : ' | $error'}';
        })
        .join('\n');
  }
}

final logExportServiceProvider = Provider<LogExportService>((ref) {
  return LogExportService();
});
