import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';

/// Colors and label style of a plugin graph, taken from the theme.
typedef GraphInk = ({
  Color grid,
  Color axis,
  Color line,
  Color fill,
  Color second,
  Color handle,
  TextStyle label,
});

GraphInk graphInkOf(BuildContext context) {
  final theme = Theme.of(context);
  final colors = theme.colorScheme;
  return (
    grid: colors.onSurface.withValues(alpha: 0.08),
    axis: colors.onSurface.withValues(alpha: 0.32),
    line: colors.primary,
    fill: colors.primary.withValues(alpha: 0.16),
    second: colors.secondary,
    handle: colors.onSurface,
    label: (theme.textTheme.labelSmall ?? const TextStyle()).copyWith(
      color: colors.onSurfaceVariant,
      fontSize: 11,
      letterSpacing: 0,
    ),
  );
}

/// Draws [text] at [at], which is the point of the text that [anchor] names.
/// The text is kept between 0 and [maxWidth] when that is given.
void paintGraphLabel(
  Canvas canvas,
  String text,
  Offset at,
  TextStyle style, {
  Alignment anchor = Alignment.topLeft,
  double? maxWidth,
}) {
  final painter = TextPainter(
    text: TextSpan(text: text, style: style),
    textDirection: TextDirection.ltr,
  )..layout();
  var left = at.dx - painter.width * (anchor.x + 1) / 2;
  if (maxWidth != null && maxWidth > painter.width) {
    left = left.clamp(0.0, maxWidth - painter.width);
  }
  painter.paint(
    canvas,
    Offset(left, at.dy - painter.height * (anchor.y + 1) / 2),
  );
  painter.dispose();
}

/// A round drag handle.
void paintGraphHandle(Canvas canvas, Offset at, GraphInk ink) {
  canvas.drawCircle(at, 6, Paint()..color = ink.line);
  canvas.drawCircle(
    at,
    6,
    Paint()
      ..color = ink.handle
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2,
  );
}

/// A drag on a [PluginGraph]. Positions are shares of the graph's size, from
/// the top left.
class GraphDrag {
  const GraphDrag({required this.onStart, required this.onMove, this.onEnd});

  final ValueChanged<Offset> onStart;

  /// Receives the position and how far it moved since the last call.
  final void Function(Offset position, Offset delta) onMove;
  final VoidCallback? onEnd;
}

/// Framed drawing of what a plugin does to the sound, optionally draggable.
///
/// Every value a drag changes also has its own control, so the graph is only
/// described to screen readers, not operated by them.
class PluginGraph extends StatelessWidget {
  const PluginGraph({
    super.key,
    required this.painter,
    required this.semanticLabel,
    this.height = 180,
    this.drag,
    this.radius = AppRadius.sm,
  });

  final CustomPainter painter;
  final String semanticLabel;
  final double height;
  final GraphDrag? drag;
  final double radius;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final drag = this.drag;
    final drawing = RepaintBoundary(
      child: CustomPaint(painter: painter, child: const SizedBox.expand()),
    );

    return Semantics(
      image: true,
      label: semanticLabel,
      child: Container(
        height: height,
        decoration: BoxDecoration(
          color: colors.surfaceContainerLowest,
          border: Border.all(color: colors.border),
          borderRadius: AppRadius.circular(radius),
        ),
        child: ClipRRect(
          borderRadius: AppRadius.inner(radius, 1),
          child: drag == null
              ? drawing
              : MouseRegion(
                  cursor: SystemMouseCursors.grab,
                  child: _GraphDragArea(drag: drag, child: drawing),
                ),
        ),
      ),
    );
  }
}

/// Follows drags in both directions. It listens to horizontal and vertical
/// drags rather than pans, because a pan loses to the scrolling page on touch.
class _GraphDragArea extends StatefulWidget {
  const _GraphDragArea({required this.drag, required this.child});

  final GraphDrag drag;
  final Widget child;

  @override
  State<_GraphDragArea> createState() => _GraphDragAreaState();
}

class _GraphDragAreaState extends State<_GraphDragArea> {
  Offset _last = Offset.zero;

  Offset _share(Offset local) {
    final size = context.size ?? Size.zero;
    if (size.isEmpty) return Offset.zero;
    return Offset(
      (local.dx / size.width).clamp(0.0, 1.0),
      (local.dy / size.height).clamp(0.0, 1.0),
    );
  }

  void _start(DragStartDetails details) {
    _last = _share(details.localPosition);
    widget.drag.onStart(_last);
  }

  void _move(DragUpdateDetails details) {
    final position = _share(details.localPosition);
    final delta = position - _last;
    _last = position;
    widget.drag.onMove(position, delta);
  }

  void _end(DragEndDetails details) => widget.drag.onEnd?.call();

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      // Starts where the pointer went down. By the time a movement counts as a
      // drag, the pointer can already be off the handle.
      dragStartBehavior: DragStartBehavior.down,
      onHorizontalDragStart: _start,
      onHorizontalDragUpdate: _move,
      onHorizontalDragEnd: _end,
      onVerticalDragStart: _start,
      onVerticalDragUpdate: _move,
      onVerticalDragEnd: _end,
      child: widget.child,
    );
  }
}
