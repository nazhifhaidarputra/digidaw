import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';

/// Compact latching button for channel flags such as mute (M) and solo (S).
class ChannelToggleButton extends StatelessWidget {
  static const double defaultHeight = 22;

  final String label;
  final bool isActive;
  final Color activeColor;
  final VoidCallback onTap;

  final double height;

  /// Hover text describing the action.
  final String? tooltip;

  const ChannelToggleButton({
    super.key,
    required this.label,
    required this.isActive,
    required this.activeColor,
    required this.onTap,
    this.tooltip,
    this.height = defaultHeight,
  });

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final activeForeground =
        ThemeData.estimateBrightnessForColor(activeColor) == Brightness.dark
        ? Colors.white
        : Colors.black;
    final button = GestureDetector(
      onTap: onTap,
      child: Container(
        width: 26,
        height: height,
        decoration: BoxDecoration(
          color: isActive
              ? activeColor.withValues(alpha: 0.85)
              : colors.surfaceContainerHighest,
          borderRadius: AppRadius.circular(AppRadius.xs),
          border: Border.all(
            color: isActive ? colors.accentBorder(activeColor) : colors.border,
            width: 1,
          ),
        ),
        alignment: Alignment.center,
        child: Text(
          label,
          style: TextStyle(
            color: isActive ? activeForeground : colors.onSurfaceVariant,
            fontSize: 10,
            // No extra line spacing, so the label fits a low button.
            height: 1,
            fontWeight: FontWeight.bold,
          ),
        ),
      ),
    );

    return Semantics(
      button: true,
      toggled: isActive,
      label: tooltip ?? label,
      child: MouseRegion(
        cursor: SystemMouseCursors.click,
        child: tooltip == null
            ? button
            : Tooltip(message: tooltip!, child: button),
      ),
    );
  }
}
