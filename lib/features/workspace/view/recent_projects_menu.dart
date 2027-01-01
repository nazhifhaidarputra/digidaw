import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';
import 'package:karbeat/features/workspace/services/project_file_actions.dart';
import 'package:karbeat/features/workspace/services/recent_projects_service.dart';
import 'package:karbeat/shared/models/menu_group.dart';
import 'package:karbeat/src/rust/api/settings.dart';

/// The rows of the Open recent submenu, laid out like VS Code's: the recent
/// projects by path, most recent first, then Clear Recently Opened.
///
/// The list is read when the submenu opens, so it includes projects opened
/// since the menu was last shown. Every row acts through [run], which closes
/// the menus first.
List<DropdownEntry> recentProjectEntries(
  WidgetRef ref,
  DawToolbarMenuRunner run,
) {
  final projects = ref.watch(recentProjectsProvider);
  final listed = projects.value;

  return [
    ...switch (projects) {
      AsyncData(value: final projects) when projects.isNotEmpty => [
        for (final project in projects)
          DropdownItem(
            key: ValueKey('recent-project-${project.path}'),
            label: project.label,
            onSelected: () => run(
              (context, ref) => project.exists
                  ? openRecentProject(context, ref, project.path)
                  : _offerToForget(context, ref, project),
            ),
          ),
      ],
      AsyncError() => [_note('workspace-recent-read-failed')],
      AsyncData() => [_note('workspace-recent-empty')],
      _ => [_note('common-loading')],
    },
    const DropdownDivider(),
    DropdownItem(
      key: const ValueKey('recent-projects-clear'),
      label: tr('workspace-recent-clear'),
      onSelected: listed == null || listed.isEmpty
          ? null
          : () => run((context, ref) => _forgetAll(ref)),
    ),
  ];
}

/// A row that only says something.
DropdownItem _note(String messageId) =>
    DropdownItem(label: tr(messageId), onSelected: null);

/// Empties the recent projects list.
Future<void> _forgetAll(WidgetRef ref) async {
  final cleared = await ref.read(recentProjectsServiceProvider).clear();
  if (cleared case Error(:final error)) {
    ref
        .read(notificationProvider.notifier)
        .error(error, title: tr('workspace-recent-clear-failed'));
  }
}

/// Tells the user [project] no longer exists and offers to remove it from the
/// list, as VS Code does for a recent entry that cannot be opened.
Future<void> _offerToForget(
  BuildContext context,
  WidgetRef ref,
  UiRecentProject project,
) async {
  final forget = await showDialog<bool>(
    context: context,
    builder: (context) => AlertDialog(
      title: Text(tr('workspace-recent-missing-title')),
      content: Text(
        tr('workspace-recent-missing-message', {'name': project.label}),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(false),
          child: Text(tr('common-cancel')),
        ),
        FilledButton(
          key: const ValueKey('recent-project-forget'),
          onPressed: () => Navigator.of(context).pop(true),
          child: Text(tr('common-remove')),
        ),
      ],
    ),
  );
  if (!(forget ?? false)) return;
  final removed = await ref
      .read(recentProjectsServiceProvider)
      .remove(project.path);
  if (removed case Error(:final error)) {
    ref
        .read(notificationProvider.notifier)
        .error(error, title: tr('workspace-recent-remove-failed'));
  }
}
