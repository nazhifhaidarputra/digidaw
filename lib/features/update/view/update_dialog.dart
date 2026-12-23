import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/app_update_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/workspace/view/unsaved_changes_guard.dart';

/// Shows the dialog that installs the newer release.
Future<void> showUpdateDialog(BuildContext context) {
  return showDialog<void>(
    context: context,
    builder: (context) => const UpdateDialog(),
  );
}

/// Confirms and follows an update: download, install, then restart.
class UpdateDialog extends ConsumerWidget {
  const UpdateDialog({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final update = ref.watch(appUpdateProvider);
    final notifier = ref.read(appUpdateProvider.notifier);
    final release = update.release;
    if (release == null) return const SizedBox.shrink();
    final version = release.tag;
    final close = TextButton(
      onPressed: () => Navigator.of(context).pop(),
      child: Text(tr('app-update-dialog-later')),
    );
    final releasePage = TextButton(
      onPressed: () => unawaited(_openReleasePage(release.page)),
      child: Text(tr('app-update-dialog-release-page')),
    );

    final (Widget content, List<Widget> actions) = switch (update.phase) {
      _ when !update.installsItself => (
        Text(
          tr('app-update-dialog-unsupported', {
            'version': version,
            'package': update.distribution?.marker ?? 'unknown',
          }),
        ),
        [close, releasePage],
      ),
      UpdatePhase.idle || UpdatePhase.available => (
        Text(
          tr('app-update-dialog-message', {
            'version': version,
            'current': update.current?.toString() ?? '?',
          }),
        ),
        [
          releasePage,
          close,
          FilledButton(
            key: const ValueKey('update-install'),
            onPressed: () => unawaited(notifier.install()),
            child: Text(tr('app-update-dialog-install')),
          ),
        ],
      ),
      UpdatePhase.downloading => (
        _Progress(
          label: tr('app-update-downloading', {
            'percent': ((update.progress ?? 0) * 100).round(),
          }),
          value: update.progress,
        ),
        [
          TextButton(
            onPressed: notifier.cancelDownload,
            child: Text(tr('common-cancel')),
          ),
        ],
      ),
      UpdatePhase.installing => (
        _Progress(label: tr('app-update-dialog-installing')),
        const <Widget>[],
      ),
      UpdatePhase.ready => (
        Text(tr('app-update-dialog-ready', {'version': version})),
        [
          close,
          FilledButton(
            key: const ValueKey('update-restart'),
            onPressed: () => unawaited(_restart(context, ref)),
            child: Text(tr('app-update-dialog-restart')),
          ),
        ],
      ),
      UpdatePhase.failed => (
        Text(
          tr('app-update-dialog-failed', {'reason': update.error ?? ''}),
          style: TextStyle(color: Theme.of(context).colorScheme.error),
        ),
        [
          releasePage,
          close,
          FilledButton(
            onPressed: () => unawaited(notifier.install()),
            child: Text(tr('common-retry')),
          ),
        ],
      ),
    };

    return AlertDialog(
      key: const ValueKey('update-dialog'),
      title: Text(tr('app-update-dialog-title', {'version': version})),
      content: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 420),
        child: content,
      ),
      actions: actions,
    );
  }

  /// Asks about unsaved changes, then quits into the new version.
  Future<void> _restart(BuildContext context, WidgetRef ref) async {
    if (!await confirmDiscardUnsavedChanges(context, ref)) return;
    final started = await ref.read(appUpdateProvider.notifier).startRestart();
    if (started.isErr()) return;
    await closeApplication(ref);
  }
}

class _Progress extends StatelessWidget {
  const _Progress({required this.label, this.value});

  final String label;

  /// Fraction done; null shows an indeterminate bar.
  final double? value;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(label),
        const SizedBox(height: 12),
        LinearProgressIndicator(value: value),
      ],
    );
  }
}

/// Opens [page] in the desktop's browser.
Future<void> _openReleasePage(Uri page) async {
  final url = page.toString();
  final opened = await attemptAsync(
    () => Platform.isWindows
        ? Process.run('explorer.exe', [url])
        : Process.run('xdg-open', [url]),
  );
  if (opened case Error(:final error)) {
    AppLogger.warn('Could not open the release page: $error');
  }
}
