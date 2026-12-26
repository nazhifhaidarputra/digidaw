import 'package:flutter/material.dart';

/// Titled part of a built-in plugin screen. It has no box of its own; the
/// space around it and its title set it apart.
class PluginSection extends StatelessWidget {
  const PluginSection({
    super.key,
    required this.title,
    required this.child,
    this.trailing,
    this.hint,
  });

  final String title;
  final Widget child;

  /// Control on the title row, such as an on/off switch.
  final Widget? trailing;

  /// Explains the section's graph or controls, below them.
  final String? hint;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final trailing = this.trailing;
    final hint = this.hint;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      mainAxisSize: MainAxisSize.min,
      children: [
        ConstrainedBox(
          constraints: const BoxConstraints(minHeight: 40),
          child: Row(
            children: [
              Expanded(
                child: Semantics(
                  header: true,
                  child: Text(
                    title,
                    style: TextStyle(
                      color: colors.onSurface,
                      fontSize: 14,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
              ),
              ?trailing,
            ],
          ),
        ),
        const SizedBox(height: 8),
        child,
        if (hint != null) ...[
          const SizedBox(height: 8),
          Text(
            hint,
            style: TextStyle(color: colors.onSurfaceVariant, fontSize: 12),
          ),
        ],
      ],
    );
  }
}

/// Places [children] side by side while each gets [minWidth], and below each
/// other otherwise. [flex] weighs the widths side by side.
class PluginColumns extends StatelessWidget {
  const PluginColumns({
    super.key,
    required this.children,
    this.flex,
    this.minWidth = 260,
  });

  static const double _gap = 28;

  final List<Widget> children;
  final List<int>? flex;
  final double minWidth;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final needed =
            minWidth * children.length + _gap * (children.length - 1);

        if (constraints.maxWidth < needed) {
          return Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: _gap,
            children: children,
          );
        }
        return Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: _gap,
          children: [
            for (final (index, child) in children.indexed)
              Expanded(flex: flex?[index] ?? 1, child: child),
          ],
        );
      },
    );
  }
}

/// Dims [child] and blocks it while the current settings leave it without
/// effect; [reason] says which setting brings it back.
class PluginInactive extends StatelessWidget {
  const PluginInactive({
    super.key,
    required this.inactive,
    required this.reason,
    required this.child,
  });

  final bool inactive;
  final String reason;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    return Tooltip(
      message: inactive ? reason : '',
      child: ExcludeFocus(
        excluding: inactive,
        child: IgnorePointer(
          ignoring: inactive,
          child: Opacity(opacity: inactive ? 0.38 : 1, child: child),
        ),
      ),
    );
  }
}
