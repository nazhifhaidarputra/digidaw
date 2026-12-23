import 'dart:math';

import 'package:flutter/foundation.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/piano_roll_state.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/popup_select.dart';
import 'package:karbeat/features/piano_roll/services/controller_lane_edit.dart';
import 'package:karbeat/shared/enums/global.dart';
import 'package:karbeat/src/rust/api/pattern.dart';

/// Highest control change a lane can drive; the ones above are channel mode
/// messages.
const maxControllerNumber = 119;

/// The sustain pedal, the lane the editor opens with.
const sustainPedal = UiControllerTarget.control(number: 64);

/// Controllers the lane menu always offers.
const _commonControllers = [
  sustainPedal,
  UiControllerTarget.pitchBend(),
  UiControllerTarget.control(number: 1),
  UiControllerTarget.control(number: 11),
  UiControllerTarget.control(number: 7),
  UiControllerTarget.control(number: 10),
  UiControllerTarget.control(number: 74),
  UiControllerTarget.control(number: 66),
  UiControllerTarget.control(number: 67),
];

/// Name of [target] in the user's language, with its number for a control
/// change.
String controllerLabel(UiControllerTarget target) {
  switch (target) {
    case UiControllerTarget_PitchBend():
      return tr('piano-roll-controller-pitch-bend');
    case UiControllerTarget_Control(:final number):
      final name = switch (number) {
        1 => tr('piano-roll-controller-modulation'),
        7 => tr('piano-roll-controller-volume'),
        10 => tr('piano-roll-pan'),
        11 => tr('piano-roll-controller-expression'),
        64 => tr('piano-roll-controller-sustain'),
        66 => tr('piano-roll-controller-sostenuto'),
        67 => tr('piano-roll-controller-soft'),
        74 => tr('piano-roll-controller-brightness'),
        _ => null,
      };
      return name == null
          ? tr('piano-roll-controller-number', {'number': number})
          : tr('piano-roll-controller-named', {'name': name, 'number': number});
  }
}

/// Lane under the piano roll that draws the pattern's sustain pedal, pitch
/// bend, and control changes, scrolled with the note grid.
///
/// Dragging draws and dragging with the right button, or with the delete tool,
/// erases. Pedals are drawn as spans on the snap step. Other controllers are
/// drawn freehand, or as a straight line on the snap step while Shift is held.
/// The edit commits as one undo step on release.
class ControllerLanePanel extends ConsumerStatefulWidget {
  const ControllerLanePanel({
    super.key,
    required this.target,
    required this.onTargetChanged,
    required this.scrollController,
    required this.zoomX,
    required this.gutterWidth,
  });

  /// The controller shown.
  final UiControllerTarget target;
  final ValueChanged<UiControllerTarget> onTargetChanged;

  /// Horizontal controller of the note grid, so the lane lines up with notes.
  final ScrollController scrollController;

  /// Grid zoom in pixels per tick.
  final double zoomX;

  /// Width of the piano-key column left of the grid.
  final double gutterWidth;

  @override
  ConsumerState<ControllerLanePanel> createState() =>
      _ControllerLanePanelState();
}

/// The drag in progress on the lane.
class _LaneDrag {
  _LaneDrag({
    required this.base,
    required this.erase,
    required this.line,
    required this.startTick,
    required this.startValue,
  }) : lastTick = startTick,
       lastValue = startValue;

  /// The lane before the drag.
  final List<UiControllerPoint> base;
  final bool erase;

  /// Whether the drag draws a straight line instead of freehand.
  final bool line;
  final int startTick;
  final double startValue;
  int lastTick;
  double lastValue;

  /// Freehand values drawn so far, by tick.
  final Map<int, double> stroke = {};
}

class _ControllerLanePanelState extends ConsumerState<ControllerLanePanel> {
  /// Whether drawn points ramp into each other rather than step.
  bool _ramp = true;

  _LaneDrag? _drag;

  /// The lane as edited, shown until the project has the edit.
  List<UiControllerPoint>? _draft;

  /// Value under the pointer during a drag.
  double? _readout;

  @override
  void didUpdateWidget(ControllerLanePanel oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.target != widget.target) _cancelDrag();
  }

  void _cancelDrag() {
    _drag = null;
    _draft = null;
    _readout = null;
  }

  double get _scrollOffset =>
      widget.scrollController.hasClients ? widget.scrollController.offset : 0.0;

  int _tickAt(double x) => max(0, ((x + _scrollOffset) / widget.zoomX).round());

  void _startDrag(
    PointerDownEvent event,
    Size size,
    List<UiControllerPoint> points,
    UiControllerInfo info,
  ) {
    final secondary = event.buttons & kSecondaryButton != 0;
    if (_drag != null || (!secondary && event.buttons & kPrimaryButton == 0)) {
      return;
    }
    final deletes =
        ref.read(pianoRollProvider).tool == PianoRollToolSelection.delete;
    _drag = _LaneDrag(
      base: _draft ?? points,
      erase: secondary || deletes,
      line: HardwareKeyboard.instance.isShiftPressed,
      startTick: _tickAt(event.localPosition.dx),
      startValue: _valueAt(event.localPosition.dy, size),
    );
    _updateDrag(event.localPosition, size, info);
  }

  double _valueAt(double y, Size size) =>
      (1 - y / size.height).clamp(0.0, 1.0).toDouble();

  void _updateDrag(Offset position, Size size, UiControllerInfo info) {
    final drag = _drag;
    if (drag == null) return;
    final tick = _tickAt(position.dx);
    final value = _valueAt(position.dy, size);
    final low = min(drag.startTick, tick);
    final high = max(drag.startTick, tick);
    final step = max(1, ref.read(pianoRollProvider).stepTicks);

    final List<UiControllerPoint> edited;
    if (info.isSwitch) {
      // Whole steps, at least the one under the pointer.
      edited = setControllerSwitch(
        drag.base,
        low ~/ step * step,
        (high ~/ step + 1) * step,
        on: !drag.erase,
      );
    } else if (drag.erase) {
      // Reach a little to both sides, so a point is easy to hit.
      final reach = (4 / widget.zoomX).round();
      edited = eraseControllerPoints(drag.base, low - reach, high + reach);
    } else if (drag.line) {
      int snap(int tick) => (tick / step).round() * step;
      edited = drawControllerStroke(drag.base, {
        snap(drag.startTick): drag.startValue,
        snap(tick): value,
      }, ramp: true);
    } else {
      _extendStroke(drag, tick, value);
      edited = drawControllerStroke(drag.base, drag.stroke, ramp: _ramp);
    }
    drag
      ..lastTick = tick
      ..lastValue = value;
    setState(() {
      _draft = edited;
      _readout = drag.erase ? null : (info.isSwitch ? 1 : value);
    });
  }

  /// Adds the ticks passed since the last pointer event to the stroke, so a
  /// fast drag leaves no gaps.
  void _extendStroke(_LaneDrag drag, int tick, double value) {
    final step = controllerDrawStep(widget.zoomX);
    final from = (drag.lastTick / step).round();
    final to = (tick / step).round();
    final distance = (to - from).abs();
    final direction = to < from ? -1 : 1;
    for (var index = 1; index <= distance; index++) {
      final progress = index / distance;
      drag.stroke[(from + index * direction) * step] =
          drag.lastValue + (value - drag.lastValue) * progress;
    }
    drag.stroke[to * step] = value;
  }

  Future<void> _commitDrag() async {
    if (_drag == null) return;
    final base = _drag!.base;
    _drag = null;
    _readout = null;
    final draft = _draft;
    if (draft == null || listEquals(draft, base)) {
      setState(() => _draft = null);
      return;
    }
    await _save(draft);
    // A drag started meanwhile keeps its own draft.
    if (mounted && identical(_draft, draft)) setState(() => _draft = null);
  }

  Future<void> _save(List<UiControllerPoint> points) => ref
      .read(pianoRollProvider.notifier)
      .setControllerLane(widget.target, points);

  Future<void> _pickTarget(UiControllerTarget? target) async {
    final picked = target ?? await _askControllerNumber(context);
    if (picked != null && mounted) widget.onTargetChanged(picked);
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final patternId = ref.watch(
      pianoRollProvider.select((state) => state.editingPatternId),
    );
    ref.listen(
      pianoRollProvider.select((state) => state.editingPatternId),
      (_, _) => setState(_cancelDrag),
    );
    final lanes = patternId == null
        ? const <UiControllerLane>[]
        : ref.watch(
                projectProvider.select(
                  (project) =>
                      project.value?.patterns[patternId]?.controllerLanes,
                ),
              ) ??
              const <UiControllerLane>[];
    final target = widget.target;
    final info = describeController(target: target);
    final stored =
        lanes.where((lane) => lane.target == target).firstOrNull?.points ??
        const <UiControllerPoint>[];
    final points = _draft ?? stored;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        _LaneHeader(
          target: target,
          lanes: lanes,
          readout: _readout,
          isSwitch: info.isSwitch,
          ramp: _ramp,
          onRampChanged: (ramp) => setState(() => _ramp = ramp),
          onTargetPicked: _pickTarget,
          onClear: stored.isEmpty ? null : () => _save(const []),
        ),
        Divider(height: 1, color: colors.borderSubtle),
        Expanded(
          child: Row(
            children: [
              SizedBox(width: widget.gutterWidth),
              Expanded(
                child: LayoutBuilder(
                  builder: (context, constraints) {
                    final size = constraints.biggest;
                    return Listener(
                      behavior: HitTestBehavior.opaque,
                      onPointerDown: patternId == null
                          ? null
                          : (event) => _startDrag(event, size, stored, info),
                      onPointerMove: (event) =>
                          _updateDrag(event.localPosition, size, info),
                      onPointerUp: (_) => _commitDrag(),
                      onPointerCancel: (_) => setState(_cancelDrag),
                      child: ClipRect(
                        child: CustomPaint(
                          size: size,
                          painter: _ControllerLanePainter(
                            points: points,
                            info: info,
                            isBipolar: target is UiControllerTarget_PitchBend,
                            zoomX: widget.zoomX,
                            scrollController: widget.scrollController,
                            lineColor: colors.primary,
                            guideColor: colors.outlineVariant,
                          ),
                        ),
                      ),
                    );
                  },
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

/// Controller menu, drawing options, and value readout above the lane.
class _LaneHeader extends StatelessWidget {
  const _LaneHeader({
    required this.target,
    required this.lanes,
    required this.readout,
    required this.isSwitch,
    required this.ramp,
    required this.onRampChanged,
    required this.onTargetPicked,
    required this.onClear,
  });

  final UiControllerTarget target;

  /// Lanes of the pattern, marked in the menu.
  final List<UiControllerLane> lanes;
  final double? readout;
  final bool isSwitch;
  final bool ramp;
  final ValueChanged<bool> onRampChanged;

  /// Called with the picked controller, or null to ask for a number.
  final ValueChanged<UiControllerTarget?> onTargetPicked;

  /// Removes the lane; null when it has no points.
  final VoidCallback? onClear;

  String _formatValue(double value) {
    if (isSwitch) {
      return isControllerOn(value) ? tr('common-on') : tr('common-off');
    }
    if (target is UiControllerTarget_PitchBend) {
      final percent = ((value - 0.5) * 200).round();
      return '${percent > 0 ? '+' : ''}$percent%';
    }
    return '${(value * 127).round()}';
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final used = {for (final lane in lanes) lane.target};
    final targets = {..._commonControllers, ...used, target};
    final value = readout;

    return Container(
      height: 34,
      padding: const EdgeInsets.symmetric(horizontal: 10),
      child: Row(
        children: [
          PopupSelect<UiControllerTarget?>(
            value: target,
            menuMaxHeight: 320,
            tooltip: tr('piano-roll-controller-choose'),
            items: [
              for (final target in targets)
                PopupSelectItem(
                  value: target,
                  label: used.contains(target)
                      ? '${controllerLabel(target)} •'
                      : controllerLabel(target),
                ),
              PopupSelectItem(
                value: null,
                label: tr('piano-roll-controller-other'),
              ),
            ],
            onChanged: onTargetPicked,
          ),
          if (!isSwitch)
            IconButton(
              tooltip: ramp
                  ? tr('piano-roll-controller-ramp')
                  : tr('piano-roll-controller-hold'),
              visualDensity: VisualDensity.compact,
              iconSize: 16,
              onPressed: () => onRampChanged(!ramp),
              icon: Icon(ramp ? Icons.show_chart : Icons.stairs_outlined),
            ),
          const SizedBox(width: 12),
          Expanded(
            child: Text(
              isSwitch
                  ? tr('piano-roll-controller-pedal-hint')
                  : tr('piano-roll-controller-draw-hint'),
              overflow: TextOverflow.ellipsis,
              style: TextStyle(color: colors.onSurfaceVariant, fontSize: 11),
            ),
          ),
          if (value != null)
            Text(
              _formatValue(value),
              style: TextStyle(color: colors.onSurface, fontSize: 12),
            ),
          IconButton(
            tooltip: tr('piano-roll-controller-clear'),
            visualDensity: VisualDensity.compact,
            iconSize: 16,
            onPressed: onClear,
            icon: const Icon(Icons.delete_outline),
          ),
        ],
      ),
    );
  }
}

/// Asks for a control change number; null when cancelled.
Future<UiControllerTarget?> _askControllerNumber(BuildContext context) async {
  final number = await showDialog<int>(
    context: context,
    builder: (_) => const _ControllerNumberDialog(),
  );
  return number == null ? null : UiControllerTarget.control(number: number);
}

class _ControllerNumberDialog extends StatefulWidget {
  const _ControllerNumberDialog();

  @override
  State<_ControllerNumberDialog> createState() =>
      _ControllerNumberDialogState();
}

class _ControllerNumberDialogState extends State<_ControllerNumberDialog> {
  int? _number;

  void _submit() {
    if (_number != null) Navigator.pop(context, _number);
  }

  @override
  Widget build(BuildContext context) => AlertDialog(
    title: Text(tr('piano-roll-controller-number-title')),
    content: TextField(
      autofocus: true,
      keyboardType: TextInputType.number,
      inputFormatters: [
        FilteringTextInputFormatter.digitsOnly,
        LengthLimitingTextInputFormatter(3),
      ],
      decoration: InputDecoration(
        labelText: tr('piano-roll-controller-number-label', {
          'max': maxControllerNumber,
        }),
        border: const OutlineInputBorder(),
      ),
      onChanged: (text) {
        final number = int.tryParse(text);
        setState(() {
          _number = number != null && number <= maxControllerNumber
              ? number
              : null;
        });
      },
      onSubmitted: (_) => _submit(),
    ),
    actions: [
      TextButton(
        onPressed: () => Navigator.pop(context),
        child: Text(tr('common-cancel')),
      ),
      FilledButton(
        onPressed: _number == null ? null : _submit,
        child: Text(tr('common-ok')),
      ),
    ],
  );
}

class _ControllerLanePainter extends CustomPainter {
  _ControllerLanePainter({
    required this.points,
    required this.info,
    required this.isBipolar,
    required this.zoomX,
    required this.scrollController,
    required this.lineColor,
    required this.guideColor,
  }) : super(repaint: scrollController);

  static const _ticksPerBeat = 960;

  /// Closest that point handles are drawn to each other, in pixels.
  static const _handleSpacing = 7.0;

  final List<UiControllerPoint> points;
  final UiControllerInfo info;

  /// Whether the value is filled from its neutral line rather than from 0.
  final bool isBipolar;
  final double zoomX;
  final ScrollController scrollController;
  final Color lineColor;
  final Color guideColor;

  @override
  void paint(Canvas canvas, Size size) {
    final scroll = scrollController.hasClients ? scrollController.offset : 0.0;
    double xOf(int tick) => tick * zoomX - scroll;
    double yOf(double value) => 1 + (1 - value) * (size.height - 2);
    _paintGuides(canvas, size, scroll, yOf);

    final stroke = Paint()
      ..color = points.isEmpty ? lineColor.withValues(alpha: 0.4) : lineColor
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.5;
    final fill = Paint()..color = lineColor.withValues(alpha: 0.18);
    final baseline = yOf(isBipolar ? info.neutral : 0);

    // From the value in effect at the left edge to the one at the right edge.
    var index = controllerPointIndexAt(points, (scroll / zoomX).floor());
    double shown(double value) =>
        info.isSwitch ? (isControllerOn(value) ? 1 : 0) : value;
    var x = index < 0 ? 0.0 : xOf(points[index].tick);
    var y = yOf(shown(index < 0 ? info.neutral : points[index].value));
    final startX = x;
    final line = Path()..moveTo(x, y);
    final handles = <Offset>[if (index >= 0) Offset(x, y)];
    while (index + 1 < points.length && x <= size.width) {
      final next = points[index + 1];
      final nextX = xOf(next.tick);
      final nextY = yOf(shown(next.value));
      final ramps = index >= 0 && points[index].ramp && !info.isSwitch;
      if (!ramps) line.lineTo(nextX, y);
      line.lineTo(nextX, nextY);
      (x, y) = (nextX, nextY);
      if (handles.isEmpty || x - handles.last.dx >= _handleSpacing) {
        handles.add(Offset(x, y));
      }
      index++;
    }
    if (x < size.width) {
      x = size.width;
      line.lineTo(x, y);
    }

    final area = Path.from(line)
      ..lineTo(x, baseline)
      ..lineTo(startX, baseline)
      ..close();
    canvas
      ..drawPath(area, fill)
      ..drawPath(line, stroke);
    if (info.isSwitch) return;
    final handle = Paint()..color = lineColor;
    for (final position in handles) {
      canvas.drawCircle(position, 2.5, handle);
    }
  }

  void _paintGuides(
    Canvas canvas,
    Size size,
    double scroll,
    double Function(double) yOf,
  ) {
    final guide = Paint()
      ..color = guideColor.withValues(alpha: 0.5)
      ..strokeWidth = 1;
    // Beats, or as many beats as keep the lines readable when zoomed out.
    var spacing = _ticksPerBeat * zoomX;
    while (spacing < 12) {
      spacing *= 4;
    }
    for (
      var x = (scroll / spacing).ceil() * spacing - scroll;
      x <= size.width;
      x += spacing
    ) {
      canvas.drawLine(Offset(x, 0), Offset(x, size.height), guide);
    }
    if (info.isSwitch) return;
    final neutral = yOf(info.neutral);
    canvas.drawLine(
      Offset(0, neutral),
      Offset(size.width, neutral),
      Paint()
        ..color = guideColor
        ..strokeWidth = 1,
    );
  }

  @override
  bool shouldRepaint(covariant _ControllerLanePainter old) =>
      !listEquals(old.points, points) ||
      old.info != info ||
      old.isBipolar != isBipolar ||
      old.zoomX != zoomX ||
      old.scrollController != scrollController ||
      old.lineColor != lineColor ||
      old.guideColor != guideColor;
}
