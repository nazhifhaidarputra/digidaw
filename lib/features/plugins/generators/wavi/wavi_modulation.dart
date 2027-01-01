import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';

/// A row of Wavi's modulation matrix.
typedef WaviRow = ({
  int index,
  bool enabled,
  int source,
  int destination,
  double amount,
});

/// Places of the sources in the catalog.
abstract final class WaviSource {
  static const int firstEnvelope = 1;

  /// Each LFO has two sources, its output and its second one.
  static const int firstLfo = 5;
  static const int firstMacro = 13;
  static const int velocity = 21;
  static const int key = 22;
  static const int random = 23;
  static const int pitchBend = 25;
}

/// Whether [source] moves a control both ways. Envelopes, macros, velocity,
/// the wheel, and pressure only push in one direction.
bool isBipolarSource(int source) =>
    (source >= WaviSource.firstLfo && source < WaviSource.firstMacro) ||
    source == WaviSource.key ||
    source == WaviSource.random ||
    source == WaviSource.pitchBend;

/// The stretch of a knob at [position] that [rows] can move it through.
KnobRange? modulatedRange(double position, List<WaviRow> rows) {
  var down = 0.0;
  var up = 0.0;
  for (final row in rows.where((row) => row.enabled)) {
    final reach = row.amount.abs();
    if (isBipolarSource(row.source)) {
      down += reach;
      up += reach;
    } else if (row.amount < 0) {
      down += reach;
    } else {
      up += reach;
    }
  }
  if (down == 0 && up == 0) return null;
  return (
    from: (position - down).clamp(0.0, 1.0),
    to: (position + up).clamp(0.0, 1.0),
  );
}

/// A modulation source that can be dragged onto a knob. Pressing it runs
/// [onPressed], which shows the source's own settings.
class ModulationSourceChip extends StatelessWidget {
  const ModulationSourceChip({
    super.key,
    required this.source,
    required this.name,
    this.onPressed,
    this.affinity,
  });

  final int source;
  final String name;
  final VoidCallback? onPressed;

  /// Direction that starts a drag, for a chip in a list that scrolls the
  /// other way.
  final Axis? affinity;

  @override
  Widget build(BuildContext context) {
    return Draggable<int>(
      data: source,
      affinity: affinity,
      dragAnchorStrategy: pointerDragAnchorStrategy,
      feedback: Material(
        color: Colors.transparent,
        child: _face(context, lifted: true),
      ),
      child: MouseRegion(
        cursor: SystemMouseCursors.grab,
        child: _face(context),
      ),
    );
  }

  Widget _face(BuildContext context, {bool lifted = false}) {
    final colors = Theme.of(context).colorScheme;
    return Material(
      color: lifted ? colors.secondaryContainer : colors.surfaceContainerHigh,
      shape: RoundedRectangleBorder(
        borderRadius: AppRadius.circular(AppRadius.xs),
        side: BorderSide(color: lifted ? colors.secondary : colors.border),
      ),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: lifted ? null : onPressed,
        canRequestFocus: onPressed != null,
        focusColor: colors.onSurface.withValues(alpha: 0.24),
        child: Padding(
          padding: const EdgeInsets.fromLTRB(4, 6, 10, 6),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            spacing: 4,
            children: [
              Icon(
                Icons.drag_indicator,
                size: 14,
                color: colors.onSurfaceVariant,
              ),
              Text(
                name,
                style: TextStyle(
                  color: lifted
                      ? colors.onSecondaryContainer
                      : colors.onSurface,
                  fontSize: 12,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// Accepts modulation sources for the control below it, and lists the ones
/// that move it.
class ModulationTarget extends StatelessWidget {
  const ModulationTarget({
    super.key,
    required this.name,
    required this.rows,
    required this.sources,
    required this.onAssign,
    required this.onAmount,
    required this.onAmountStart,
    required this.onAmountEnd,
    required this.onRemove,
    required this.child,
  });

  final String name;
  final List<WaviRow> rows;

  /// Names of all sources.
  final List<String> sources;
  final ValueChanged<int> onAssign;
  final void Function(int row, double amount) onAmount;
  final ValueChanged<int> onAmountStart;
  final ValueChanged<int> onAmountEnd;
  final ValueChanged<int> onRemove;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return DragTarget<int>(
      onAcceptWithDetails: (details) => onAssign(details.data),
      builder: (context, candidates, _) => DecoratedBox(
        position: DecorationPosition.foreground,
        decoration: BoxDecoration(
          borderRadius: AppRadius.circular(AppRadius.xs),
          border: Border.all(
            color: candidates.isEmpty ? Colors.transparent : colors.secondary,
            width: 2,
          ),
        ),
        child: Stack(
          children: [
            child,
            if (rows.isNotEmpty)
              Positioned(top: 18, right: 0, child: _buildBadge(context)),
          ],
        ),
      ),
    );
  }

  /// Number of sources, which opens their amounts.
  Widget _buildBadge(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final label = tr('plugins-wavi-modulation-of', {'name': name});
    return MenuAnchor(
      menuChildren: [
        Padding(
          padding: const EdgeInsets.fromLTRB(12, 8, 12, 4),
          child: Text(
            label,
            style: TextStyle(
              color: colors.onSurface,
              fontSize: 13,
              fontWeight: FontWeight.w600,
            ),
          ),
        ),
        for (final row in rows) _buildRow(context, row),
      ],
      builder: (context, controller, _) => Tooltip(
        message: label,
        child: Material(
          color: colors.secondaryContainer,
          borderRadius: AppRadius.circular(AppRadius.xs),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            focusColor: colors.onSurface.withValues(alpha: 0.24),
            onTap: () =>
                controller.isOpen ? controller.close() : controller.open(),
            child: SizedBox.square(
              dimension: 24,
              child: Center(
                child: Text(
                  '${rows.length}',
                  style: TextStyle(
                    color: colors.onSecondaryContainer,
                    fontSize: 11,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildRow(BuildContext context, WaviRow row) {
    final source = sources[row.source];
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 12),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          SizedBox(
            width: 84,
            child: Text(source, style: const TextStyle(fontSize: 12)),
          ),
          SizedBox(
            width: 180,
            child: AmountSlider(
              label: source,
              amount: row.amount,
              onStart: () => onAmountStart(row.index),
              onChanged: (amount) => onAmount(row.index, amount),
              onEnd: () => onAmountEnd(row.index),
            ),
          ),
          IconButton(
            onPressed: () => onRemove(row.index),
            tooltip: tr('plugins-wavi-remove-modulation', {'source': source}),
            icon: const Icon(Icons.close, size: 16),
          ),
        ],
      ),
    );
  }
}

/// Slider for how far a source moves a control, either way.
class AmountSlider extends StatelessWidget {
  const AmountSlider({
    super.key,
    required this.label,
    required this.amount,
    required this.onStart,
    required this.onChanged,
    required this.onEnd,
  });

  final String label;
  final double amount;
  final VoidCallback onStart;
  final ValueChanged<double> onChanged;
  final VoidCallback onEnd;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Row(
      children: [
        Expanded(
          child: Semantics(
            label: label,
            child: Slider(
              value: amount.clamp(-1.0, 1.0),
              min: -1,
              divisions: 200,
              semanticFormatterCallback: formatPercent,
              onChangeStart: (_) => onStart(),
              onChanged: onChanged,
              onChangeEnd: (_) => onEnd(),
            ),
          ),
        ),
        SizedBox(
          width: 48,
          child: Text(
            formatPercent(amount),
            textAlign: TextAlign.end,
            style: TextStyle(
              color: colors.onSurface,
              fontSize: 12,
              fontFeatures: const [FontFeature.tabularFigures()],
            ),
          ),
        ),
      ],
    );
  }
}
