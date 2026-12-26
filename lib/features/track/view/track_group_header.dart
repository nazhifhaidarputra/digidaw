import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/track_group_state.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/color.dart';
import 'package:karbeat/core/widgets/channel_toggle_button.dart';
import 'package:karbeat/core/widgets/context_menu.dart';
import 'package:karbeat/features/track/models/arranger_row.dart';
import 'package:karbeat/features/track/view/track_group_dialogs.dart';
import 'package:karbeat/features/track/view/track_header.dart';

/// Title row of a track group: its name, fold toggle, mute, solo, and the
/// handle that moves the group with its tracks.
class TrackGroupHeader extends ConsumerWidget {
  const TrackGroupHeader({
    super.key,
    required this.groupId,
    required this.onSelect,
    required this.onDragStarted,
    required this.onDragEnded,
  });

  static const double height = 30;

  final int groupId;
  final VoidCallback onSelect;
  final VoidCallback onDragStarted;
  final ValueChanged<bool> onDragEnded;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final colors = Theme.of(context).colorScheme;
    final group = ref.watch(
      projectProvider.select((s) => s.value?.trackGroups[groupId]),
    );
    if (group == null) return const SizedBox(height: height);
    final trackCount = ref.watch(
      trackGroupMembersProvider(groupId).select((tracks) => tracks.length),
    );
    final (collapsed, isSelected) = ref.watch(
      trackGroupProvider.select(
        (s) => (s.collapsedIds.contains(groupId), s.selectedId == groupId),
      ),
    );
    final notifier = ref.read(trackGroupProvider.notifier);
    final background = group.color.fromRGBorRGBAtoColor();
    final foreground = background.computeLuminance() > 0.5
        ? Colors.black
        : Colors.white;

    return ContextMenuWrapper(
      title: group.name,
      actions: trackGroupActions(context: context, ref: ref, group: group),
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: onSelect,
        child: Container(
          height: height,
          padding: const EdgeInsets.only(right: 10),
          decoration: BoxDecoration(
            color: background,
            border: Border(
              top: BorderSide(color: colors.border),
              bottom: BorderSide(color: colors.border),
              right: BorderSide(color: colors.border),
            ),
          ),
          foregroundDecoration: isSelected
              ? BoxDecoration(border: Border.all(color: foreground, width: 2))
              : null,
          child: Row(
            children: [
              ArrangerDragHandle(
                row: ArrangerRow.group(groupId),
                label: tr('track-group-reorder', {'group': group.name}),
                color: foreground,
                onDragStarted: onDragStarted,
                onDragEnded: onDragEnded,
              ),
              LaneCollapseToggle(
                collapsed: collapsed,
                color: foreground,
                tooltip: collapsed
                    ? tr('track-group-expand')
                    : tr('track-group-collapse'),
                onPressed: () => notifier.toggleCollapsed(groupId),
              ),
              const SizedBox(width: 4),
              Expanded(
                child: Text(
                  group.name,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: foreground,
                    fontSize: 13,
                    fontWeight: FontWeight.bold,
                  ),
                ),
              ),
              if (collapsed)
                Padding(
                  padding: const EdgeInsets.only(left: 6),
                  child: Text(
                    tr('track-group-track-count', {'count': trackCount}),
                    style: TextStyle(color: foreground, fontSize: 11),
                  ),
                ),
              const SizedBox(width: 6),
              ChannelToggleButton(
                label: 'M',
                tooltip: group.mute
                    ? tr('track-group-unmute')
                    : tr('track-group-mute'),
                isActive: group.mute,
                activeColor: colors.error,
                onTap: () => notifier.setMute(groupId, !group.mute),
              ),
              const SizedBox(width: 4),
              ChannelToggleButton(
                label: 'S',
                tooltip: group.solo
                    ? tr('track-group-unsolo')
                    : tr('track-group-solo'),
                isActive: group.solo,
                activeColor: colors.tertiary,
                onTap: () => notifier.setSolo(groupId, !group.solo),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
