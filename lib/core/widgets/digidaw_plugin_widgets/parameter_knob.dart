import 'dart:math' as math;
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:karbeat/core/utils/oklch.dart';

import 'param_style.dart';

/// A rotary knob for continuous or discrete Digidaw DAW parameters.
/// Mirrors the fader's visual language (metallic dome, cyan value indicator)
/// so knobs and sliders read as the same instrument family.
class DigidawParameterKnob extends StatefulWidget {
  final double value;
  final double min;
  final double max;
  final double defaultValue;
  final double step;
  final double diameter;
  final ValueChanged<double> onChanged;
  final ValueChanged<double>? onChangeStart;
  final ValueChanged<double>? onChangeEnd;

  /// Vertical pixels of drag needed to sweep the full min→max range.
  /// Lower = more sensitive.
  final double sensitivity;

  final Color? activeColor;
  final Color? inactiveColor;

  /// Taper, value text and name of the knob. A styled knob also takes
  /// keyboard focus: the arrow keys step it.
  final DawParamStyle? style;

  const DigidawParameterKnob({
    super.key,
    required this.value,
    required this.min,
    required this.max,
    required this.defaultValue,
    this.step = 0.0,
    this.diameter = 52.0,
    required this.onChanged,
    this.onChangeStart,
    this.onChangeEnd,
    this.sensitivity = 150.0,
    this.activeColor,
    this.inactiveColor,
    this.style,
  });

  @override
  State<DigidawParameterKnob> createState() => _DigidawParameterKnobState();
}

class _DigidawParameterKnobState extends State<DigidawParameterKnob> {
  bool _dragging = false;
  bool _focused = false;

  /// Unquantized drag position from 0 to 1, so small moves accumulate across
  /// steps.
  double _dragPosition = 0;

  double get _range => widget.max - widget.min;

  KnobTaper get _taper => widget.style?.taper ?? KnobTaper.linear;

  double get _position =>
      _taper.toPosition(widget.value, widget.min, widget.max);

  double _quantize(double v) {
    if (widget.step <= 0) return v.clamp(widget.min, widget.max);
    final snapped = (v / widget.step).round() * widget.step;
    return snapped.clamp(widget.min, widget.max);
  }

  void _applyDelta(double dyDelta) {
    // Hold Shift for fine control, as in other DAWs.
    final fine = HardwareKeyboard.instance.isShiftPressed ? 0.2 : 1.0;
    final delta = -(dyDelta / widget.sensitivity) * fine;
    _dragPosition = (_dragPosition + delta).clamp(0.0, 1.0);
    final next = _quantize(
      _taper.toValue(_dragPosition, widget.min, widget.max),
    );
    if (next != widget.value) widget.onChanged(next);
  }

  /// The value one notch up or down: a step, or a hundredth of a turn where
  /// a logarithmic knob moves further than a step.
  double _nudged(int direction) {
    final increment = widget.step > 0 ? widget.step : _range * 0.01;
    final stepped = _quantize(
      (widget.value + increment * direction).clamp(widget.min, widget.max),
    );
    if (_taper == KnobTaper.linear) return stepped;

    final turned = _quantize(
      _taper.toValue(_position + 0.01 * direction, widget.min, widget.max),
    );
    return direction > 0
        ? math.max(stepped, turned)
        : math.min(stepped, turned);
  }

  void _nudge(int direction) {
    final next = _nudged(direction);
    widget.onChangeStart?.call(widget.value);
    widget.onChanged(next);
    widget.onChangeEnd?.call(next);
  }

  KeyEventResult _handleKey(FocusNode node, KeyEvent event) {
    if (event is KeyUpEvent) return KeyEventResult.ignored;
    final direction = switch (event.logicalKey) {
      LogicalKeyboardKey.arrowUp || LogicalKeyboardKey.arrowRight => 1,
      LogicalKeyboardKey.arrowDown || LogicalKeyboardKey.arrowLeft => -1,
      _ => 0,
    };
    if (direction == 0) return KeyEventResult.ignored;
    _nudge(direction);
    return KeyEventResult.handled;
  }

  @override
  Widget build(BuildContext context) {
    final knob = _buildKnob(context);
    final style = widget.style;
    if (style == null) return knob;

    return Semantics(
      slider: true,
      label: style.label,
      value: style.format(widget.value),
      increasedValue: style.format(_nudged(1)),
      decreasedValue: style.format(_nudged(-1)),
      onIncrease: () => _nudge(1),
      onDecrease: () => _nudge(-1),
      child: Focus(
        onKeyEvent: _handleKey,
        onFocusChange: (focused) => setState(() => _focused = focused),
        child: knob,
      ),
    );
  }

  Widget _buildKnob(BuildContext context) {
    final colors = Theme.of(context).colorScheme;

    return Listener(
      onPointerSignal: (event) {
        if (event is! PointerScrollEvent || event.scrollDelta.dy == 0) return;
        // Claims the wheel, so a scrollable page does not move as well.
        GestureBinding.instance.pointerSignalResolver.register(
          event,
          (_) => _nudge(event.scrollDelta.dy > 0 ? -1 : 1),
        );
      },
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onVerticalDragStart: (_) {
          _dragging = true;
          _dragPosition = _position;
          widget.onChangeStart?.call(widget.value);
          setState(() {});
        },
        onVerticalDragUpdate: (details) => _applyDelta(details.delta.dy),
        onVerticalDragEnd: (_) {
          _dragging = false;
          widget.onChangeEnd?.call(widget.value);
          setState(() {});
        },
        onDoubleTap: () {
          widget.onChangeStart?.call(widget.value);
          widget.onChanged(widget.defaultValue);
          widget.onChangeEnd?.call(widget.defaultValue);
        },
        child: SizedBox(
          width: widget.diameter,
          height: widget.diameter,
          child: CustomPaint(
            painter: _StudioKnobPainter(
              t: _position,
              pressed: _dragging,
              focusColor: _focused ? colors.onSurface : null,
              activeColor: widget.activeColor ?? colors.primary,
              inactiveColor:
                  widget.inactiveColor ?? colors.surfaceContainerHighest,
              range: widget.style?.range,
              rangeColor: colors.secondary,
            ),
          ),
        ),
      ),
    );
  }
}

class _StudioKnobPainter extends CustomPainter {
  final double t; // 0..1 normalized value
  final bool pressed;
  final Color activeColor;
  final Color inactiveColor;

  /// Ring drawn while the knob has keyboard focus.
  final Color? focusColor;

  /// What modulation covers, drawn inside the track.
  final KnobRange? range;
  final Color rangeColor;

  // 270° sweep, leaving a 90° gap at the bottom like a hardware knob.
  static const double _startAngle = 0.75 * math.pi; // 135°
  static const double _sweepAngle = 1.5 * math.pi; // 270°

  _StudioKnobPainter({
    required this.t,
    required this.pressed,
    required this.activeColor,
    required this.inactiveColor,
    required this.rangeColor,
    this.focusColor,
    this.range,
  });

  @override
  void paint(Canvas canvas, Size size) {
    final center = size.center(Offset.zero);
    final outerRadius = size.width / 2;
    const trackWidth = 3.5;
    final trackRadius = outerRadius - trackWidth;
    final trackRect = Rect.fromCircle(center: center, radius: trackRadius);

    // Inactive track (full sweep)
    canvas.drawArc(
      trackRect,
      _startAngle,
      _sweepAngle,
      false,
      Paint()
        ..color = inactiveColor
        ..style = PaintingStyle.stroke
        ..strokeWidth = trackWidth
        ..strokeCap = StrokeCap.round,
    );

    // Active arc (glow + solid, matching the fader's cyan)
    if (t > 0) {
      canvas.drawArc(
        trackRect,
        _startAngle,
        _sweepAngle * t,
        false,
        Paint()
          ..color = activeColor.withAlpha(90)
          ..style = PaintingStyle.stroke
          ..strokeWidth = trackWidth + 3
          ..strokeCap = StrokeCap.round
          ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 2),
      );
      canvas.drawArc(
        trackRect,
        _startAngle,
        _sweepAngle * t,
        false,
        Paint()
          ..color = activeColor
          ..style = PaintingStyle.stroke
          ..strokeWidth = trackWidth
          ..strokeCap = StrokeCap.round,
      );
    }

    if (range case final range?) {
      canvas.drawArc(
        Rect.fromCircle(center: center, radius: trackRadius - 4),
        _startAngle + _sweepAngle * range.from,
        _sweepAngle * (range.to - range.from),
        false,
        Paint()
          ..color = rangeColor
          ..style = PaintingStyle.stroke
          ..strokeWidth = 3,
      );
    }

    // Tick marks at min / center / max, just outside the track
    for (final frac in [0.0, 0.5, 1.0]) {
      final angle = _startAngle + _sweepAngle * frac;
      final p1 =
          center + Offset(math.cos(angle), math.sin(angle)) * (outerRadius + 1);
      final p2 =
          center + Offset(math.cos(angle), math.sin(angle)) * (outerRadius + 4);
      canvas.drawLine(
        p1,
        p2,
        Paint()
          ..color = Colors.grey.shade600
          ..strokeWidth = 1.5,
      );
    }

    // Knob cap, with the same dome gradient as the fader thumb
    final capRadius = trackRadius - 6;
    final capRect = Rect.fromCircle(center: center, radius: capRadius);
    final capPaint = Paint()
      ..shader = OklchGradient.linear(
        begin: Alignment.topCenter,
        end: Alignment.bottomCenter,
        colors: pressed
            ? [Colors.grey.shade500, Colors.grey.shade800, Colors.grey.shade900]
            : [
                Colors.grey.shade400,
                Colors.grey.shade300,
                Colors.grey.shade700,
                Colors.grey.shade900,
              ],
        stops: pressed ? const [0.0, 0.5, 1.0] : const [0.0, 0.45, 0.55, 1.0],
      ).createShader(capRect);
    canvas.drawCircle(center, capRadius, capPaint);
    canvas.drawCircle(
      center,
      capRadius,
      Paint()
        ..color = Colors.black
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.5,
    );

    // Pointer showing the current rotation
    final pointerAngle = _startAngle + _sweepAngle * t;
    final dir = Offset(math.cos(pointerAngle), math.sin(pointerAngle));
    canvas.drawLine(
      center + dir * (capRadius * 0.15),
      center + dir * (capRadius * 0.82),
      Paint()
        ..color = activeColor
        ..strokeWidth = 3.0
        ..strokeCap = StrokeCap.round,
    );

    final focusColor = this.focusColor;
    if (focusColor != null) {
      canvas.drawCircle(
        center,
        outerRadius + 3,
        Paint()
          ..color = focusColor
          ..style = PaintingStyle.stroke
          ..strokeWidth = 2,
      );
    }
  }

  @override
  bool shouldRepaint(covariant _StudioKnobPainter oldDelegate) {
    return oldDelegate.t != t ||
        oldDelegate.pressed != pressed ||
        oldDelegate.activeColor != activeColor ||
        oldDelegate.inactiveColor != inactiveColor ||
        oldDelegate.focusColor != focusColor ||
        oldDelegate.range != range ||
        oldDelegate.rangeColor != rangeColor;
  }
}
