import 'dart:async';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/track_group_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/color.dart';
import 'package:karbeat/core/widgets/color_picker_dialog.dart';
import 'package:karbeat/core/widgets/context_menu.dart';
import 'package:karbeat/core/widgets/rename_dialog.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/track_group.dart';

/// Every action for [group], for its context menu.
List<DawContextAction> trackGroupActions({
  required BuildContext context,
  required WidgetRef ref,
  required UiTrackGroup group,
}) {
  final notifier = ref.read(trackGroupProvider.notifier);
  final collapsed = ref
      .read(trackGroupProvider)
      .collapsedIds
      .contains(group.id);
  return [
    DawContextAction(
      title: collapsed ? tr('track-group-expand') : tr('track-group-collapse'),
      icon: collapsed ? Icons.unfold_more : Icons.unfold_less,
      onTap: () => notifier.toggleCollapsed(group.id),
    ),
    DawContextAction(
      title: tr('track-group-rename'),
      icon: Icons.edit,
      onTap: () => _renameGroup(context, ref, group),
    ),
    DawContextAction(
      title: tr('track-group-change-color'),
      icon: Icons.color_lens,
      onTap: () => _changeGroupColor(context, ref, group),
    ),
    DawContextAction(
      title: tr('track-move-up'),
      icon: Icons.arrow_upward,
      onTap: () => notifier.moveBy(group.id, -1),
    ),
    DawContextAction(
      title: tr('track-move-down'),
      icon: Icons.arrow_downward,
      onTap: () => notifier.moveBy(group.id, 1),
    ),
    DawContextAction(
      title: tr('track-group-route-to-bus'),
      icon: Icons.call_merge,
      onTap: () => showRouteGroupToBusMenu(context, ref, group),
    ),
    DawContextAction(
      title: tr('track-group-delete'),
      icon: Icons.folder_off_outlined,
      onTap: () => notifier.delete(group.id),
    ),
    DawContextAction(
      title: tr('track-group-delete-with-tracks'),
      icon: Icons.delete,
      isDestructive: true,
      onTap: () => confirmDeleteGroupWithTracks(context, ref, group),
    ),
  ];
}

Future<void> _renameGroup(
  BuildContext context,
  WidgetRef ref,
  UiTrackGroup group,
) async {
  final name = await showRenameDialog(
    context,
    title: tr('track-group-rename'),
    label: tr('track-group-name'),
    currentName: group.name,
    maxLength: maxTrackGroupNameLength,
  );
  if (name == null || !context.mounted) return;
  await ref.read(trackGroupProvider.notifier).rename(group.id, name);
}

Future<void> _changeGroupColor(
  BuildContext context,
  WidgetRef ref,
  UiTrackGroup group,
) async {
  final current = group.color.fromRGBorRGBAtoColor();
  final color = await showColorPickerDialog(
    context,
    current,
    title: tr('track-group-change-color'),
  );
  if (color == null ||
      color.toARGB32() == current.toARGB32() ||
      !context.mounted) {
    return;
  }
  await ref.read(trackGroupProvider.notifier).changeColor(group.id, color);
}

/// Lists the buses the tracks of [group] can be sent to, and a new one.
Future<void> showRouteGroupToBusMenu(
  BuildContext context,
  WidgetRef ref,
  UiTrackGroup group,
) {
  final notifier = ref.read(trackGroupProvider.notifier);
  final buses =
      ref.read(projectProvider).value?.mixer.buses.values.toList() ?? [];
  buses.sort((a, b) => a.id.compareTo(b.id));
  return showDawContextMenu(
    context: context,
    title: tr('track-group-route-title', {'group': group.name}),
    actions: [
      for (final bus in buses)
        DawContextAction(
          title: bus.name,
          icon: Icons.call_merge,
          onTap: () => notifier.routeToBus(group.id, bus.id),
        ),
      DawContextAction(
        title: tr('track-group-route-new-bus', {'group': group.name}),
        icon: Icons.add,
        onTap: () => notifier.routeToBus(group.id, null),
      ),
    ],
  );
}

/// Asks before deleting [group] together with its tracks.
Future<void> confirmDeleteGroupWithTracks(
  BuildContext context,
  WidgetRef ref,
  UiTrackGroup group,
) async {
  final count = ref.read(trackGroupMembersProvider(group.id)).length;
  final confirmed = await showDialog<bool>(
    context: context,
    builder: (dialogContext) {
      final colors = Theme.of(dialogContext).colorScheme;
      return AlertDialog(
        title: Text(
          tr('track-group-delete-with-tracks-title', {'group': group.name}),
        ),
        content: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 420),
          child: Text(
            tr('track-group-delete-with-tracks-body', {'count': count}),
          ),
        ),
        actions: [
          TextButton(
            autofocus: true,
            onPressed: () => Navigator.pop(dialogContext, false),
            child: Text(tr('common-cancel')),
          ),
          FilledButton(
            style: FilledButton.styleFrom(
              backgroundColor: colors.error,
              foregroundColor: colors.onError,
            ),
            onPressed: () => Navigator.pop(dialogContext, true),
            child: Text(tr('track-group-delete-with-tracks')),
          ),
        ],
      );
    },
  );
  if (confirmed != true || !context.mounted) return;
  await ref.read(trackGroupProvider.notifier).deleteWithTracks(group.id);
}

/// Asks for a name and tracks, then groups them. The tracks in [selected] are
/// ticked at first.
Future<void> showGroupTracksDialog(
  BuildContext context,
  WidgetRef ref, {
  required ISet<int> selected,
}) async {
  final project = ref.read(projectProvider).value;
  if (project == null) return;
  final tracks = [...project.tracks.values]
    ..sort((a, b) => a.orderIdx.compareTo(b.orderIdx));

  final names = {for (final group in project.trackGroups.values) group.name};
  var number = 1;
  String suggestion() => tr('track-group-default-name', {'number': number});
  while (names.contains(suggestion())) {
    number++;
  }

  final choice = await showDialog<({String name, List<int> trackIds})>(
    context: context,
    builder: (_) => _GroupTracksDialog(
      tracks: tracks,
      groups: project.trackGroups,
      suggestedName: suggestion(),
      selected: selected,
    ),
  );
  if (choice == null || !context.mounted) return;
  await ref
      .read(trackGroupProvider.notifier)
      .create(choice.name, choice.trackIds);
}

class _GroupTracksDialog extends StatefulWidget {
  const _GroupTracksDialog({
    required this.tracks,
    required this.groups,
    required this.suggestedName,
    required this.selected,
  });

  /// Every track, in arrangement order.
  final List<UiTrack> tracks;
  final IMap<int, UiTrackGroup> groups;
  final String suggestedName;
  final ISet<int> selected;

  @override
  State<_GroupTracksDialog> createState() => _GroupTracksDialogState();
}

class _GroupTracksDialogState extends State<_GroupTracksDialog> {
  late final _name = TextEditingController(text: widget.suggestedName);
  late var _selected = widget.selected;

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  bool get _canGroup => _name.text.trim().isNotEmpty && _selected.isNotEmpty;

  void _submit() {
    if (!_canGroup) return;
    Navigator.pop(context, (
      name: _name.text.trim(),
      trackIds: [
        for (final track in widget.tracks)
          if (_selected.contains(track.id)) track.id,
      ],
    ));
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return AlertDialog(
      title: Text(tr('track-group-create')),
      content: SizedBox(
        width: 360,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            TextField(
              controller: _name,
              autofocus: true,
              maxLength: maxTrackGroupNameLength,
              decoration: InputDecoration(
                labelText: tr('track-group-name'),
                errorText: _name.text.trim().isEmpty
                    ? tr('track-group-name-required')
                    : null,
                border: const OutlineInputBorder(),
              ),
              onChanged: (_) => setState(() {}),
              onSubmitted: (_) => _submit(),
            ),
            const SizedBox(height: 8),
            Flexible(
              // The dialog has no ink surface of its own for the tiles.
              child: Material(
                type: MaterialType.transparency,
                child: ListView(
                  shrinkWrap: true,
                  children: [
                    for (final track in widget.tracks) _trackTile(track),
                  ],
                ),
              ),
            ),
            if (_selected.isEmpty)
              Padding(
                padding: const EdgeInsets.only(top: 8),
                child: Text(
                  tr('track-group-tracks-required'),
                  style: TextStyle(color: colors.error, fontSize: 12),
                ),
              ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(tr('common-cancel')),
        ),
        ElevatedButton(
          onPressed: _canGroup ? _submit : null,
          child: Text(tr('track-group-create')),
        ),
      ],
    );
  }

  Widget _trackTile(UiTrack track) {
    final group = widget.groups[track.groupId ?? -1];
    return CheckboxListTile(
      dense: true,
      contentPadding: EdgeInsets.zero,
      controlAffinity: ListTileControlAffinity.leading,
      title: Text(track.name, maxLines: 1, overflow: TextOverflow.ellipsis),
      // Ticking it takes the track out of that group.
      subtitle: group == null
          ? null
          : Text(tr('track-group-now-in', {'group': group.name})),
      value: _selected.contains(track.id),
      onChanged: (_) => setState(() => _selected = _selected.toggle(track.id)),
    );
  }
}
