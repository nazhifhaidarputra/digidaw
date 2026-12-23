import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/app_update_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/update/view/update_dialog.dart';

/// "New Update" in the top bar once a newer release is known; it opens the
/// update dialog and shows the download while it runs.
class UpdateButton extends ConsumerWidget {
  const UpdateButton({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final update = ref.watch(
      appUpdateProvider.select(
        (state) => (
          tag: state.release?.tag,
          phase: state.phase,
          progress: state.progress,
        ),
      ),
    );
    final tag = update.tag;
    if (tag == null) return const SizedBox.shrink();
    final colors = Theme.of(context).colorScheme;
    final label = switch (update.phase) {
      UpdatePhase.downloading => tr('app-update-downloading', {
        'percent': ((update.progress ?? 0) * 100).round(),
      }),
      UpdatePhase.installing => tr('app-update-installing'),
      UpdatePhase.ready => tr('app-update-ready'),
      UpdatePhase.idle ||
      UpdatePhase.available ||
      UpdatePhase.failed => tr('app-update-available', {'version': tag}),
    };
    final icon = switch (update.phase) {
      UpdatePhase.ready => Icons.restart_alt,
      UpdatePhase.failed => Icons.error_outline,
      _ => Icons.system_update_alt,
    };
    return TextButton.icon(
      key: const ValueKey('update-button'),
      onPressed: () => unawaited(showUpdateDialog(context)),
      icon: Icon(icon, size: 16),
      label: Text(label, style: const TextStyle(fontSize: 12)),
      style: TextButton.styleFrom(
        foregroundColor: colors.primary,
        padding: const EdgeInsets.symmetric(horizontal: 8),
        minimumSize: const Size(0, 24),
        visualDensity: VisualDensity.compact,
        tapTargetSize: MaterialTapTargetSize.shrinkWrap,
      ),
    );
  }
}
