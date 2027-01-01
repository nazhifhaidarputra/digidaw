import 'package:flutter/material.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';

/// Named button that shows the chosen one of [options] and opens the others.
class PluginMenu extends StatelessWidget {
  const PluginMenu({
    super.key,
    required this.label,
    required this.options,
    required this.selected,
    required this.onSelected,
    this.width = 148,
  });

  final String label;
  final List<String> options;

  /// Index of the chosen option; `null` when none of them applies.
  final int? selected;
  final ValueChanged<int> onSelected;
  final double width;

  @override
  Widget build(BuildContext context) {
    final selected = this.selected;
    return PluginMenuButton(
      label: label,
      value: selected == null ? '' : options[selected],
      width: width,
      entries: (_) => [
        for (final (index, option) in options.indexed)
          DropdownItem(
            label: option,
            isChecked: index == selected,
            onSelected: () => onSelected(index),
          ),
      ],
    );
  }
}

/// Button that shows [value] and opens [entries]. Screen readers call it
/// [label], which nothing on the screen says.
class PluginDropdownButton extends StatelessWidget {
  const PluginDropdownButton({
    super.key,
    required this.label,
    required this.value,
    required this.entries,
    this.isEnabled = true,
  });

  final String label;
  final String value;
  final DropdownEntriesBuilder entries;
  final bool isEnabled;

  @override
  Widget build(BuildContext context) => RecursiveDropdown(
    entries: entries,
    builder: (context, toggle) => Semantics(
      label: label,
      value: value,
      child: OutlinedButton(
        style: OutlinedButton.styleFrom(
          padding: const EdgeInsets.only(left: 10, right: 4),
          minimumSize: const Size(0, 36),
        ),
        onPressed: isEnabled ? toggle : null,
        child: Row(
          children: [
            Expanded(
              child: Text(
                value,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: const TextStyle(fontSize: 13),
              ),
            ),
            const Icon(Icons.arrow_drop_down, size: 20),
          ],
        ),
      ),
    ),
  );
}

/// Button with a name above it that opens [entries].
class PluginMenuButton extends StatelessWidget {
  const PluginMenuButton({
    super.key,
    required this.label,
    required this.value,
    required this.entries,
    this.width = 148,
  });

  final String label;
  final String value;
  final DropdownEntriesBuilder entries;
  final double width;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;

    return SizedBox(
      width: width,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        spacing: 6,
        children: [
          ExcludeSemantics(
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(color: colors.onSurfaceVariant, fontSize: 12),
            ),
          ),
          PluginDropdownButton(label: label, value: value, entries: entries),
        ],
      ),
    );
  }
}
