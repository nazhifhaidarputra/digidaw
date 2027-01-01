import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/widgets/builtin/bent_line.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/src/rust/api/wavi.dart' as wavi_api;

/// Editor for the drawing of an LFO: a shape over one cycle, or a closed path
/// on a plane.
///
/// A double click adds a point, or removes the one below it. The buttons and
/// knobs under the drawing do the same from the keyboard.
class WaviCurveEditor extends StatefulWidget {
  const WaviCurveEditor({
    super.key,
    required this.points,
    required this.isPath,
    required this.semanticLabel,
    required this.onChanged,
  });

  static const int maxPoints = 64;

  final List<wavi_api.UiWaviPoint> points;
  final bool isPath;
  final String semanticLabel;

  /// Receives the drawing when an edit is complete.
  final ValueChanged<List<wavi_api.UiWaviPoint>> onChanged;

  @override
  State<WaviCurveEditor> createState() => _WaviCurveEditorState();
}

class _WaviCurveEditorState extends State<WaviCurveEditor> {
  /// How close to a point a press has to be to take it, in pixels.
  static const double _reach = 16;

  late List<wavi_api.UiWaviPoint> _points = widget.points.toList();
  int _selected = 0;
  bool _dragging = false;

  double get _lowest => widget.isPath ? 0 : -1;

  @override
  void didUpdateWidget(WaviCurveEditor old) {
    super.didUpdateWidget(old);
    if (_dragging || old.points == widget.points) return;
    _points = widget.points.toList();
    _selected = _points.isEmpty ? 0 : _selected.clamp(0, _points.length - 1);
  }

  Offset _toView(wavi_api.UiWaviPoint point, Size size) => Offset(
    point.x * size.width,
    (1 - (point.y - _lowest) / (1 - _lowest)) * size.height,
  );

  wavi_api.UiWaviPoint _toPoint(Offset at, Size size, double tension) =>
      wavi_api.UiWaviPoint(
        x: (at.dx / size.width).clamp(0.0, 1.0),
        y: (_lowest + (1 - at.dy / size.height) * (1 - _lowest)).clamp(
          _lowest,
          1.0,
        ),
        tension: tension,
      );

  int? _pointAt(Offset at, Size size) {
    int? nearest;
    var distance = _reach;
    for (final (index, point) in _points.indexed) {
      final away = (_toView(point, size) - at).distance;
      if (away <= distance) {
        nearest = index;
        distance = away;
      }
    }
    return nearest;
  }

  void _commit() => widget.onChanged(List.unmodifiable(_points));

  /// Replaces the selected point. The points of a shape keep their order, so
  /// one cannot pass its neighbours.
  void _place(wavi_api.UiWaviPoint point) {
    var x = point.x;
    if (!widget.isPath) {
      final before = _selected == 0 ? 0.0 : _points[_selected - 1].x;
      final after = _selected == _points.length - 1
          ? 1.0
          : _points[_selected + 1].x;
      x = x.clamp(before, after);
    }
    setState(() => _points[_selected] = point.copyWith(x: x));
  }

  void _insert(wavi_api.UiWaviPoint point, int index) {
    if (_points.length >= WaviCurveEditor.maxPoints) return;
    setState(() {
      _points.insert(index, point);
      _selected = index;
    });
    _commit();
  }

  void _addAt(Offset at, Size size) {
    final point = _toPoint(at, size, 0);
    if (widget.isPath) {
      _insert(point, _nearestSide(at, size) + 1);
      return;
    }
    final later = _points.indexWhere((other) => other.x > point.x);
    _insert(point, later == -1 ? _points.length : later);
  }

  /// The side of the path that [at] is nearest to.
  int _nearestSide(Offset at, Size size) {
    var nearest = _points.length - 1;
    var distance = double.infinity;
    for (var side = 0; side < _points.length; side++) {
      final from = _toView(_points[side], size);
      final to = _toView(_points[(side + 1) % _points.length], size);
      final line = to - from;
      final length = line.distanceSquared;
      final along = length == 0
          ? 0.0
          : (((at - from).dx * line.dx + (at - from).dy * line.dy) / length)
                .clamp(0.0, 1.0);
      final away = (from + line * along - at).distance;
      if (away < distance) {
        nearest = side;
        distance = away;
      }
    }
    return nearest;
  }

  /// Adds a point halfway to the next one.
  void _addAfterSelected() {
    if (_points.isEmpty) {
      _insert(const wavi_api.UiWaviPoint(x: 0.5, y: 0.5, tension: 0), 0);
      return;
    }
    final from = _points[_selected];
    final isLast = _selected == _points.length - 1;
    final to = !isLast
        ? _points[_selected + 1]
        : widget.isPath
        ? _points.first
        : from.copyWith(x: 1);
    _insert(
      wavi_api.UiWaviPoint(
        x: (from.x + to.x) / 2,
        y: (from.y + to.y) / 2,
        tension: 0,
      ),
      _selected + 1,
    );
  }

  bool get _canRemove => _points.length > 1;

  void _remove(int index) {
    if (!_canRemove) return;
    setState(() {
      _points.removeAt(index);
      _selected = _selected.clamp(0, _points.length - 1);
    });
    _commit();
  }

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: 12,
      children: [
        if (widget.isPath)
          Center(child: SizedBox.square(dimension: 240, child: _buildDrawing()))
        else
          SizedBox(height: 180, child: _buildDrawing()),
        _buildPointControls(context),
      ],
    );
  }

  Widget _buildDrawing() {
    return LayoutBuilder(
      builder: (context, constraints) {
        final size = constraints.biggest;
        final colors = Theme.of(context).colorScheme;

        void start(DragStartDetails details) {
          final point = _pointAt(details.localPosition, size);
          if (point == null) return;
          setState(() {
            _selected = point;
            _dragging = true;
          });
        }

        void move(DragUpdateDetails details) {
          if (!_dragging) return;
          _place(
            _toPoint(details.localPosition, size, _points[_selected].tension),
          );
        }

        void end(DragEndDetails _) {
          if (!_dragging) return;
          _dragging = false;
          _commit();
        }

        return Semantics(
          image: true,
          label: widget.semanticLabel,
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            dragStartBehavior: DragStartBehavior.down,
            onTapUp: (details) {
              final point = _pointAt(details.localPosition, size);
              if (point != null) setState(() => _selected = point);
            },
            onDoubleTapDown: (details) {
              final point = _pointAt(details.localPosition, size);
              point == null
                  ? _addAt(details.localPosition, size)
                  : _remove(point);
            },
            // Without this, the double tap is not recognized.
            onDoubleTap: () {},
            onHorizontalDragStart: start,
            onHorizontalDragUpdate: move,
            onHorizontalDragEnd: end,
            onVerticalDragStart: start,
            onVerticalDragUpdate: move,
            onVerticalDragEnd: end,
            child: DecoratedBox(
              decoration: BoxDecoration(
                color: colors.surfaceContainerLowest,
                border: Border.all(color: colors.border),
                borderRadius: AppRadius.circular(AppRadius.sm),
              ),
              child: CustomPaint(
                size: size,
                painter: WaviCurvePainter(
                  points: List.unmodifiable(_points),
                  selected: _selected,
                  isPath: widget.isPath,
                  ink: graphInkOf(context),
                ),
              ),
            ),
          ),
        );
      },
    );
  }

  Widget _buildPointControls(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final count = _points.length;
    return Wrap(
      spacing: 4,
      runSpacing: 8,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        IconButton(
          onPressed: _selected > 0 ? () => setState(() => _selected--) : null,
          tooltip: tr('plugins-wavi-previous-point'),
          icon: const Icon(Icons.chevron_left),
        ),
        SizedBox(
          width: 96,
          child: Text(
            tr('plugins-wavi-point', {
              'number': count == 0 ? 0 : _selected + 1,
              'count': count,
            }),
            textAlign: TextAlign.center,
            style: TextStyle(color: colors.onSurface, fontSize: 12),
          ),
        ),
        IconButton(
          onPressed: _selected < count - 1
              ? () => setState(() => _selected++)
              : null,
          tooltip: tr('plugins-wavi-next-point'),
          icon: const Icon(Icons.chevron_right),
        ),
        const SizedBox(width: 8),
        if (count > 0) ...[
          _knob(
            tr('plugins-wavi-point-x'),
            _points[_selected].x,
            min: 0,
            set: (point, value) => point.copyWith(x: value),
          ),
          _knob(
            tr('plugins-wavi-point-y'),
            _points[_selected].y,
            min: _lowest,
            set: (point, value) => point.copyWith(y: value),
          ),
          if (!widget.isPath)
            _knob(
              tr('plugins-wavi-point-bend'),
              _points[_selected].tension,
              min: -1,
              set: (point, value) => point.copyWith(tension: value),
            ),
        ],
        OutlinedButton(
          onPressed: count < WaviCurveEditor.maxPoints
              ? _addAfterSelected
              : null,
          child: Text(tr('plugins-wavi-add-point')),
        ),
        TextButton(
          onPressed: _canRemove ? () => _remove(_selected) : null,
          child: Text(tr('plugins-wavi-remove-point')),
        ),
      ],
    );
  }

  Widget _knob(
    String label,
    double value, {
    required double min,
    required wavi_api.UiWaviPoint Function(wavi_api.UiWaviPoint, double) set,
  }) => LabelledKnob(
    label: label,
    value: value,
    min: min,
    max: 1,
    defaultValue: 0,
    step: 0.01,
    format: formatNumber,
    onChanged: (next) => _place(set(_points[_selected], next)),
    onEnd: _commit,
  );
}

/// Knob for a value that is not a plugin parameter, with its name above and
/// its value below.
class LabelledKnob extends StatelessWidget {
  const LabelledKnob({
    super.key,
    required this.label,
    required this.value,
    required this.min,
    required this.max,
    required this.defaultValue,
    required this.step,
    required this.format,
    required this.onChanged,
    required this.onEnd,
    this.diameter = 40,
  });

  final String label;
  final double value;
  final double min;
  final double max;
  final double defaultValue;
  final double step;
  final String Function(double value) format;
  final ValueChanged<double> onChanged;

  /// Called once after the changes of a turn.
  final VoidCallback onEnd;
  final double diameter;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return SizedBox(
      width: diameter + 36,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          ExcludeSemantics(
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(color: colors.onSurfaceVariant, fontSize: 12),
            ),
          ),
          const SizedBox(height: 6),
          DigidawParameterKnob(
            value: value.clamp(min, max),
            min: min,
            max: max,
            defaultValue: defaultValue,
            step: step,
            diameter: diameter,
            style: DawParamStyle(label: label, format: format),
            onChanged: onChanged,
            onChangeEnd: (_) => onEnd(),
          ),
          const SizedBox(height: 4),
          ExcludeSemantics(
            child: Text(
              format(value),
              maxLines: 1,
              style: TextStyle(
                color: colors.onSurface,
                fontSize: 12,
                fontFeatures: const [FontFeature.tabularFigures()],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class WaviCurvePainter extends CustomPainter {
  const WaviCurvePainter({
    required this.points,
    required this.selected,
    required this.isPath,
    required this.ink,
  });

  final List<wavi_api.UiWaviPoint> points;
  final int selected;
  final bool isPath;
  final GraphInk ink;

  @override
  void paint(Canvas canvas, Size size) {
    final grid = Paint()..color = ink.grid;
    for (var part = 1; part < 8; part++) {
      final x = part / 8 * size.width;
      canvas.drawLine(Offset(x, 0), Offset(x, size.height), grid);
    }
    for (var part = 1; part < 4; part++) {
      final y = part / 4 * size.height;
      canvas.drawLine(
        Offset(0, y),
        Offset(size.width, y),
        part == 2 ? (Paint()..color = ink.axis) : grid,
      );
    }
    if (points.isEmpty) return;

    final lowest = isPath ? 0.0 : -1.0;
    Offset at(wavi_api.UiWaviPoint point) => Offset(
      point.x * size.width,
      (1 - (point.y - lowest) / (1 - lowest)) * size.height,
    );

    final corners = [for (final point in points) at(point)];
    final line = Path();
    if (isPath) {
      line.addPolygon(corners, true);
    } else {
      line
        ..moveTo(0, corners.first.dy)
        ..lineTo(corners.first.dx, corners.first.dy);
      for (var index = 1; index < corners.length; index++) {
        _addSide(
          line,
          corners[index - 1],
          corners[index],
          points[index - 1].tension,
        );
      }
      line.lineTo(size.width, corners.last.dy);
    }
    canvas.drawPath(
      line,
      Paint()
        ..color = ink.line
        ..style = PaintingStyle.stroke
        ..strokeJoin = StrokeJoin.round
        ..strokeWidth = 2,
    );

    for (final (index, corner) in corners.indexed) {
      if (index == selected) {
        paintGraphHandle(canvas, corner, ink);
      } else {
        canvas.drawCircle(corner, 4, Paint()..color = ink.line);
      }
    }
  }

  static void _addSide(Path line, Offset from, Offset to, double tension) {
    if (tension.abs() < 0.001) {
      line.lineTo(to.dx, to.dy);
      return;
    }
    const steps = 24;
    for (var step = 1; step <= steps; step++) {
      final progress = step / steps;
      line.lineTo(
        from.dx + (to.dx - from.dx) * progress,
        from.dy + (to.dy - from.dy) * bent(progress, tension),
      );
    }
  }

  @override
  bool shouldRepaint(covariant WaviCurvePainter old) =>
      old.points != points ||
      old.selected != selected ||
      old.isPath != isPath ||
      old.ink != ink;
}
