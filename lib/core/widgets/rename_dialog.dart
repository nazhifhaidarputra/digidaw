import 'package:flutter/material.dart';
import 'package:karbeat/core/l10n/localizer.dart';

/// Asks for a new name and resolves with it trimmed, or null when cancelled,
/// left empty, or unchanged from [currentName]. Names stop at [maxLength]
/// characters when it is given.
Future<String?> showRenameDialog(
  BuildContext context, {
  required String title,
  required String label,
  required String currentName,
  int? maxLength,
}) async {
  var pendingName = currentName;
  final newName = await showDialog<String>(
    context: context,
    builder: (dialogContext) => AlertDialog(
      title: Text(title),
      content: TextFormField(
        initialValue: currentName,
        autofocus: true,
        maxLength: maxLength,
        decoration: InputDecoration(
          labelText: label,
          border: const OutlineInputBorder(),
        ),
        onChanged: (value) => pendingName = value,
        onFieldSubmitted: (value) => Navigator.pop(dialogContext, value),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(dialogContext),
          child: Text(tr('common-cancel')),
        ),
        ElevatedButton(
          onPressed: () => Navigator.pop(dialogContext, pendingName),
          child: Text(tr('common-rename')),
        ),
      ],
    ),
  );

  final trimmed = newName?.trim();
  if (trimmed == null || trimmed.isEmpty || trimmed == currentName) {
    return null;
  }
  return trimmed;
}
