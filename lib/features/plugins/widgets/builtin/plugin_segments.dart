import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';

/// Row of buttons that picks one of [labels]. Wraps when space runs out.
class PluginSegments extends StatelessWidget {
  const PluginSegments({
    super.key,
    required this.labels,
    required this.selected,
    required this.onSelected,
    this.glyph,
    this.isEnabled,
    this.radius = AppRadius.xs,
  });

  final List<String> labels;

  /// Index of the chosen label; `null` when none of them applies.
  final int? selected;
  final ValueChanged<int> onSelected;

  /// Drawing above a label, in the color the button gives it.
  final Widget Function(int index, Color color)? glyph;
  final bool Function(int index)? isEnabled;
  final double radius;

  @override
  Widget build(BuildContext context) {
    return Wrap(
      spacing: 6,
      runSpacing: 6,
      children: [
        for (var index = 0; index < labels.length; index++)
          _buildSegment(context, index),
      ],
    );
  }

  Widget _buildSegment(BuildContext context, int index) {
    final colors = Theme.of(context).colorScheme;
    final isSelected = index == selected;
    final enabled = isEnabled?.call(index) ?? true;
    final foreground = isSelected
        ? colors.onPrimaryContainer
        : enabled
        ? colors.onSurfaceVariant
        : colors.onSurface.withValues(alpha: 0.38);
    final shape = RoundedRectangleBorder(
      borderRadius: AppRadius.circular(radius),
      side: BorderSide(
        color: isSelected ? colors.primary : colors.border,
        width: isSelected ? 2 : 1,
      ),
    );

    return Semantics(
      button: true,
      selected: isSelected,
      enabled: enabled,
      inMutuallyExclusiveGroup: true,
      child: Material(
        color: isSelected
            ? colors.primaryContainer
            : colors.surfaceContainerHigh,
        shape: shape,
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: enabled ? () => onSelected(index) : null,
          focusColor: colors.onSurface.withValues(alpha: 0.24),
          child: Container(
            constraints: const BoxConstraints(minWidth: 48, minHeight: 36),
            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                if (glyph case final glyph?) ...[
                  glyph(index, foreground),
                  const SizedBox(height: 4),
                ],
                Text(
                  labels[index],
                  style: TextStyle(
                    color: foreground,
                    fontSize: 12,
                    fontWeight: isSelected ? FontWeight.w600 : FontWeight.w400,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
