import 'package:flutter/material.dart';

/// One choice of a [PopupSelect].
class PopupSelectItem<T> {
  const PopupSelectItem({required this.value, required this.label});

  final T value;
  final String label;
}

/// A compact select button whose menu opens where it fits.
///
/// Use it instead of `DropdownButton`. A `DropdownButton` always lines its
/// selected item up over the button, so near an edge of the view (a toolbar
/// above the control dock, a floating panel) the menu cannot fit and is laid
/// out in the wrong place. This menu opens over the button and is moved
/// inside the view when it would overflow, so it stays beside the button.
///
/// Items are chosen by position, so a `null` value is a real choice rather
/// than a dismissed menu.
class PopupSelect<T> extends StatelessWidget {
  const PopupSelect({
    super.key,
    required this.value,
    required this.items,
    required this.onChanged,
    this.hint,
    this.style,
    this.icon,
    this.tooltip,
    this.menuMaxHeight,
    this.isExpanded = false,
  });

  /// The selected value. When no item holds it, the button shows [hint].
  final T? value;

  final List<PopupSelectItem<T>> items;

  /// Called with the picked value; null disables the button.
  final ValueChanged<T>? onChanged;

  /// Shown when [value] is not one of [items].
  final Widget? hint;

  /// Style of the selected label on the button.
  final TextStyle? style;

  /// Trailing icon; a drop-down arrow by default.
  final Widget? icon;

  /// Tooltip of the button; none by default.
  final String? tooltip;

  final double? menuMaxHeight;

  /// Whether the button fills the width it is given, ellipsizing the label.
  final bool isExpanded;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final selectedIndex = items.indexWhere((item) => item.value == value);
    final enabled = onChanged != null && items.isNotEmpty;
    final labelStyle =
        style ?? TextStyle(color: colors.onSurface, fontSize: 12);
    final itemStyle = labelStyle.copyWith(
      color: colors.onSurface,
      fontWeight: FontWeight.normal,
    );

    final Widget label = selectedIndex < 0
        ? hint ?? const SizedBox.shrink()
        : Text(
            items[selectedIndex].label,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: labelStyle,
          );

    return PopupMenuButton<int>(
      tooltip: tooltip ?? '',
      enabled: enabled,
      initialValue: selectedIndex < 0 ? null : selectedIndex,
      color: colors.surfaceContainerHigh,
      constraints: menuMaxHeight == null
          ? null
          : BoxConstraints(maxHeight: menuMaxHeight!),
      onSelected: (index) => onChanged?.call(items[index].value),
      itemBuilder: (context) => [
        for (var index = 0; index < items.length; index++)
          PopupMenuItem<int>(
            value: index,
            height: 32,
            child: Text(items[index].label, style: itemStyle),
          ),
      ],
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: 4),
        child: Row(
          mainAxisSize: isExpanded ? MainAxisSize.max : MainAxisSize.min,
          children: [
            if (isExpanded) Expanded(child: label) else label,
            Opacity(
              opacity: enabled ? 1 : 0.4,
              child:
                  icon ??
                  Icon(
                    Icons.arrow_drop_down,
                    size: 18,
                    color: colors.onSurfaceVariant,
                  ),
            ),
          ],
        ),
      ),
    );
  }
}
