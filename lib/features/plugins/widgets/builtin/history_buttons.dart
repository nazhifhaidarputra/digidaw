import 'package:flutter/material.dart';
import 'package:karbeat/core/l10n/localizer.dart';

/// Undo and redo, which the main window's menus cannot reach while another
/// page covers them.
class HistoryButtons extends StatelessWidget {
  const HistoryButtons({super.key, required this.onUndo, required this.onRedo});

  final VoidCallback onUndo;
  final VoidCallback onRedo;

  @override
  Widget build(BuildContext context) => Row(
    mainAxisSize: MainAxisSize.min,
    children: [
      IconButton(
        onPressed: onUndo,
        tooltip: tr('app-menu-undo'),
        icon: const Icon(Icons.undo, size: 20),
      ),
      IconButton(
        onPressed: onRedo,
        tooltip: tr('app-menu-redo'),
        icon: const Icon(Icons.redo, size: 20),
      ),
      const SizedBox(width: 8),
    ],
  );
}
