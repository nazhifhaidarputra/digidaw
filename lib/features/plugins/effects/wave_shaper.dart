import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/curve_points.dart';
import 'package:karbeat/features/plugins/effects/shaper_controls.dart';
import 'package:karbeat/features/plugins/effects/transfer_curve.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_menu.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/generated/plugins/wave_shaper.dart';
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;

typedef _PointSpecs = ({
  plugin_api.UiPluginParameter on,
  plugin_api.UiPluginParameter x,
  plugin_api.UiPluginParameter y,
  plugin_api.UiPluginParameter bend,
});

/// Wave shaper: an editor for the curve from input to output.
///
/// A double click adds a point, or removes the one below it. The buttons and
/// knobs under the curve do the same from the keyboard.
class DigidawWaveShaper extends AbstractPluginScreen {
  const DigidawWaveShaper({super.key, required super.target});

  @override
  ConsumerState<DigidawWaveShaper> createState() => DigidawWaveShaperState();
}

class DigidawWaveShaperState
    extends AbstractPluginScreenState<DigidawWaveShaper>
    with PluginControls<DigidawWaveShaper>, ShaperControls<DigidawWaveShaper> {
  /// How close to a point a press has to be to take it, in pixels.
  static const double _reach = 16;

  /// A curve needs a line to be more than one constant level.
  static const int _fewestPoints = 2;

  static final List<_PointSpecs> _specs = _pointSpecs();

  /// Place of the point that the knobs belong to.
  int _selected = 0;
  bool _dragging = false;

  @override
  String get pluginName => DigidawWaveShaperSpecs.name;

  @override
  ShaperSpecs get shaper => (
    drive: DigidawWaveShaperSpecs.drive,
    bias: DigidawWaveShaperSpecs.bias,
    filterPosition: DigidawWaveShaperSpecs.filterPosition,
    filterType: DigidawWaveShaperSpecs.filterType,
    cutoff: DigidawWaveShaperSpecs.filterCutoff,
    resonance: DigidawWaveShaperSpecs.filterResonance,
    output: DigidawWaveShaperSpecs.output,
    mix: DigidawWaveShaperSpecs.mix,
    oversampling: DigidawWaveShaperSpecs.oversampling,
  );

  static List<_PointSpecs> _pointSpecs() {
    final byPath = {
      for (final spec in DigidawWaveShaperSpecs.allParameters) spec.path: spec,
    };
    return [
      for (var place = 0; byPath.containsKey('point$place/on'); place++)
        (
          on: byPath['point$place/on']!,
          x: byPath['point$place/x']!,
          y: byPath['point$place/y']!,
          bend: byPath['point$place/bend']!,
        ),
    ];
  }

  // ==========================================================================
  // POINTS
  // ==========================================================================

  List<PlacedPoint> get _points => sortedPoints([
    for (final (place, specs) in _specs.indexed)
      if (flagOf(specs.on))
        (
          place: place,
          point: (
            x: valueOf(specs.x),
            y: valueOf(specs.y),
            bend: valueOf(specs.bend),
          ),
        ),
  ]);

  /// Index of the selected point in [points]. Undo can take it away, and then
  /// the first one is selected.
  int _selectedIn(List<PlacedPoint> points) {
    final index = points.indexWhere((entry) => entry.place == _selected);
    return index == -1 ? 0 : index;
  }

  int? _pointAt(List<PlacedPoint> points, Offset at, Size size) {
    int? nearest;
    var distance = _reach;
    for (final (index, entry) in points.indexed) {
      final place = TransferCurvePainter.toView(
        Offset(entry.point.x, entry.point.y),
        size,
      );
      final away = (place - at).distance;
      if (away <= distance) {
        nearest = index;
        distance = away;
      }
    }
    return nearest;
  }

  /// Sets several parameters as one undo step.
  void _setTogether(Map<plugin_api.UiPluginParameter, double> values) {
    final changed = [
      for (final MapEntry(key: spec, :value) in values.entries)
        if (value != valueOf(spec)) (spec, value),
    ];
    for (final (spec, _) in changed) {
      beginParameterEdit(spec.id);
    }
    for (final (spec, value) in changed) {
      moveTo(spec, value);
    }
    for (final (spec, _) in changed) {
      endParameterEdit(spec.id);
    }
  }

  Map<plugin_api.UiPluginParameter, double> _placed(
    int place,
    CurvePoint point,
  ) {
    final specs = _specs[place];
    return {
      specs.x: point.x,
      specs.y: point.y,
      specs.bend: point.bend,
      specs.on: 1,
    };
  }

  int get _freePlace => _specs.indexWhere((specs) => !flagOf(specs.on));

  void _add(Offset at) {
    final place = _freePlace;
    if (place == -1) return;
    setState(() => _selected = place);
    _setTogether(_placed(place, (x: at.dx, y: at.dy, bend: 0)));
  }

  /// Adds a point halfway to the next one, or to the one before the last.
  void _addBeside(List<PlacedPoint> points, int selected) {
    if (points.length < 2) {
      _add(Offset.zero);
      return;
    }
    final first = selected == points.length - 1 ? selected - 1 : selected;
    final from = points[first].point;
    final to = points[first + 1].point;
    _add(Offset((from.x + to.x) / 2, (from.y + to.y) / 2));
  }

  void _remove(List<PlacedPoint> points, int index) {
    if (points.length <= _fewestPoints) return;
    final next = index == 0 ? 1 : index - 1;
    setState(() => _selected = points[next].place);
    setOnce(_specs[points[index].place].on, 0);
  }

  void _startFrom(List<CurvePoint> curve) {
    setState(() => _selected = 0);
    _setTogether({
      for (final (place, specs) in _specs.indexed)
        if (place < curve.length)
          ..._placed(place, curve[place])
        else
          specs.on: 0,
    });
  }

  // ==========================================================================
  // DRAGGING
  // ==========================================================================

  void _startDrag(int place) {
    setState(() => _selected = place);
    _dragging = true;
    beginParameterEdit(_specs[place].x.id);
    beginParameterEdit(_specs[place].y.id);
  }

  /// Moves the selected point, which cannot pass its neighbours.
  void _drag(Offset to) {
    if (!_dragging) return;
    final points = _points;
    final index = _selectedIn(points);
    final specs = _specs[_selected];

    // Two points at the same input would swap if their places are the other
    // way round.
    double gap(PlacedPoint before, PlacedPoint after) =>
        before.place < after.place ? 0 : specs.x.step;
    final lowest = index == 0
        ? specs.x.min
        : points[index - 1].point.x + gap(points[index - 1], points[index]);
    final highest = index == points.length - 1
        ? specs.x.max
        : points[index + 1].point.x - gap(points[index], points[index + 1]);

    if (lowest <= highest) moveTo(specs.x, to.dx.clamp(lowest, highest));
    moveTo(specs.y, to.dy);
  }

  void _endDrag() {
    if (!_dragging) return;
    _dragging = false;
    endParameterEdit(_specs[_selected].x.id);
    endParameterEdit(_specs[_selected].y.id);
  }

  // ==========================================================================
  // LAYOUT
  // ==========================================================================

  @override
  Widget buildInterface(BuildContext context) {
    final points = _points;

    return pluginPage([
      PluginColumns(
        flex: const [3, 2],
        minWidth: 280,
        children: [
          _buildCurve(context, points),
          Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: 28,
            children: [driveSection(), filterSection(), outputSection()],
          ),
        ],
      ),
    ]);
  }

  Widget _buildCurve(BuildContext context, List<PlacedPoint> points) {
    final selected = _selectedIn(points);

    return PluginSection(
      title: tr('plugins-transfer-curve'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 16,
        children: [
          Wrap(
            spacing: 20,
            runSpacing: 12,
            crossAxisAlignment: WrapCrossAlignment.end,
            children: [
              _buildStartMenu(points),
              SizedBox(
                width: 180,
                child: toggle(DigidawWaveShaperSpecs.mirror),
              ),
            ],
          ),
          SizedBox(height: 380, child: _buildGraph(context, points, selected)),
          if (points.isNotEmpty) _buildPointKnobs(points[selected].place),
          _buildPointButtons(context, points, selected),
        ],
      ),
    );
  }

  Widget _buildStartMenu(List<PlacedPoint> points) {
    final drawn = [for (final entry in points) entry.point];
    final chosen = startingCurves.entries
        .where((entry) => sameCurve(entry.value, drawn))
        .firstOrNull
        ?.key;

    return PluginMenuButton(
      label: tr('plugins-curve-start'),
      value: tr(chosen ?? 'plugins-curve-custom'),
      width: 180,
      entries: (_) => [
        for (final MapEntry(key: name, value: curve) in startingCurves.entries)
          DropdownItem(
            label: tr(name),
            isChecked: name == chosen,
            onSelected: () => _startFrom(curve),
          ),
      ],
    );
  }

  Widget _buildGraph(
    BuildContext context,
    List<PlacedPoint> points,
    int selected,
  ) {
    final drawn = [for (final entry in points) entry.point];
    final mirrored = flagOf(DigidawWaveShaperSpecs.mirror);

    return LayoutBuilder(
      builder: (context, constraints) {
        final size = constraints.biggest;

        void start(DragStartDetails details) {
          final index = _pointAt(points, details.localPosition, size);
          if (index != null) _startDrag(points[index].place);
        }

        void move(DragUpdateDetails details) =>
            _drag(TransferCurvePainter.toPoint(details.localPosition, size));

        void end(DragEndDetails _) => _endDrag();

        return GestureDetector(
          behavior: HitTestBehavior.opaque,
          dragStartBehavior: DragStartBehavior.down,
          onTapUp: (details) {
            final index = _pointAt(points, details.localPosition, size);
            if (index != null) setState(() => _selected = points[index].place);
          },
          onDoubleTapDown: (details) {
            final at = details.localPosition;
            final index = _pointAt(points, at, size);
            index == null
                ? _add(TransferCurvePainter.toPoint(at, size))
                : _remove(points, index);
          },
          // Without this, the double tap is not recognized.
          onDoubleTap: () {},
          onHorizontalDragStart: start,
          onHorizontalDragUpdate: move,
          onHorizontalDragEnd: end,
          onVerticalDragStart: start,
          onVerticalDragUpdate: move,
          onVerticalDragEnd: end,
          child: PluginGraph(
            height: size.height,
            semanticLabel: tr('plugins-transfer-curve'),
            painter: TransferCurvePainter(
              curve: (input) => mirrored
                  ? mirroredCurveAt(drawn, input)
                  : curveAt(drawn, input),
              // A list only equals itself, and every build makes a new one.
              curveKey: drawn,
              input: inputRange,
              ink: graphInkOf(context),
              drive: driveFactor,
              bias: valueOf(shaper.bias),
              corners: [for (final point in drawn) Offset(point.x, point.y)],
              selected: selected,
            ),
          ),
        );
      },
    );
  }

  Widget _buildPointKnobs(int place) {
    final specs = _specs[place];

    return Wrap(
      key: ValueKey(place),
      runSpacing: 16,
      children: [
        knob(specs.x, format: formatNumber),
        knob(specs.y, format: formatNumber),
        knob(specs.bend, format: formatNumber),
      ],
    );
  }

  Widget _buildPointButtons(
    BuildContext context,
    List<PlacedPoint> points,
    int selected,
  ) {
    void select(int index) => setState(() => _selected = points[index].place);

    return Wrap(
      spacing: 4,
      runSpacing: 8,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        IconButton(
          onPressed: selected > 0 ? () => select(selected - 1) : null,
          tooltip: tr('plugins-curve-previous-point'),
          icon: const Icon(Icons.chevron_left),
        ),
        SizedBox(
          width: 120,
          child: Text(
            tr('plugins-curve-point', {
              'number': points.isEmpty ? 0 : selected + 1,
              'count': points.length,
            }),
            textAlign: TextAlign.center,
            style: TextStyle(
              color: Theme.of(context).colorScheme.onSurface,
              fontSize: 12,
            ),
          ),
        ),
        IconButton(
          onPressed: selected < points.length - 1
              ? () => select(selected + 1)
              : null,
          tooltip: tr('plugins-curve-next-point'),
          icon: const Icon(Icons.chevron_right),
        ),
        const SizedBox(width: 8),
        OutlinedButton(
          onPressed: _freePlace == -1
              ? null
              : () => _addBeside(points, selected),
          child: Text(tr('plugins-curve-add-point')),
        ),
        TextButton(
          onPressed: points.length > _fewestPoints
              ? () => _remove(points, selected)
              : null,
          child: Text(tr('plugins-curve-remove-point')),
        ),
      ],
    );
  }
}
