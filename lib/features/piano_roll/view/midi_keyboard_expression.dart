import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/parameter_knob.dart';

TextStyle _labelStyle(ColorScheme colors) => TextStyle(
  color: colors.onSurfaceVariant,
  fontSize: 10,
  fontWeight: FontWeight.bold,
);

/// A wheel beside the on-screen keys, moved by dragging up and down.
///
/// The pitch wheel springs back to [neutral] when let go; other wheels stay
/// where they are left.
class MidiWheel extends StatelessWidget {
  const MidiWheel({
    super.key,
    required this.label,
    required this.tooltip,
    required this.value,
    required this.neutral,
    required this.onChanged,
    this.springsBack = false,
  });

  final String label;
  final String tooltip;

  /// Position from 0 to 1.
  final double value;
  final double neutral;
  final bool springsBack;
  final ValueChanged<double> onChanged;

  static const _thumbHeight = 10.0;

  void _release() {
    if (springsBack) onChanged(neutral);
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Tooltip(
      message: tooltip,
      child: SizedBox(
        width: 36,
        child: Column(
          children: [
            Expanded(
              child: LayoutBuilder(
                builder: (context, constraints) {
                  final travel = constraints.maxHeight - _thumbHeight;
                  return GestureDetector(
                    behavior: HitTestBehavior.opaque,
                    onVerticalDragUpdate: (details) => onChanged(
                      (value - details.delta.dy / travel).clamp(0.0, 1.0),
                    ),
                    onVerticalDragEnd: (_) => _release(),
                    onVerticalDragCancel: _release,
                    onDoubleTap: () => onChanged(neutral),
                    child: Center(
                      child: Container(
                        width: 20,
                        decoration: BoxDecoration(
                          color: colors.surfaceContainerLowest,
                          border: Border.all(color: colors.border),
                          borderRadius: AppRadius.circular(AppRadius.xs),
                        ),
                        child: Align(
                          alignment: Alignment(0, 1 - value * 2),
                          child: Container(
                            height: _thumbHeight,
                            decoration: BoxDecoration(
                              color: value == neutral
                                  ? colors.onSurfaceVariant
                                  : colors.primary,
                              borderRadius: AppRadius.circular(2),
                            ),
                          ),
                        ),
                      ),
                    ),
                  );
                },
              ),
            ),
            const SizedBox(height: 2),
            Text(label, style: _labelStyle(colors), maxLines: 1),
          ],
        ),
      ),
    );
  }
}

/// A knob of the on-screen keyboard with what it moves and its value.
class MidiKeyboardKnob extends StatelessWidget {
  const MidiKeyboardKnob({
    super.key,
    required this.label,
    required this.labelWidth,
    required this.value,
    required this.neutral,
    required this.onChanged,
    this.min = 0,
  });

  /// What the knob moves, such as a name or a menu to choose it.
  final Widget label;
  final double labelWidth;

  /// Position from [min] to 127.
  final double value;
  final double neutral;
  final double min;
  final ValueChanged<double> onChanged;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        DigidawParameterKnob(
          value: value,
          min: min,
          max: 127,
          defaultValue: neutral,
          step: 1,
          diameter: 30,
          onChanged: onChanged,
        ),
        const SizedBox(width: 6),
        SizedBox(
          width: labelWidth,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              label,
              Text(
                '${value.round()}',
                style: TextStyle(
                  color: colors.primary,
                  fontSize: 12,
                  fontWeight: FontWeight.bold,
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

/// Label of a [MidiKeyboardKnob] that always moves the same thing.
class MidiKeyboardLabel extends StatelessWidget {
  const MidiKeyboardLabel(this.text, {super.key});

  final String text;

  @override
  Widget build(BuildContext context) => Text(
    text,
    maxLines: 1,
    overflow: TextOverflow.ellipsis,
    style: _labelStyle(Theme.of(context).colorScheme),
  );
}

/// The sustain pedal of the on-screen keyboard: a click keeps it down until
/// the next click.
class SustainPedalButton extends StatelessWidget {
  const SustainPedalButton({
    super.key,
    required this.isDown,
    required this.onPressed,
  });

  final bool isDown;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Tooltip(
      message: tr('piano-roll-sustain-help'),
      child: SizedBox(
        width: 88,
        child: Material(
          color: isDown ? colors.primary : colors.surfaceContainerLowest,
          shape: RoundedRectangleBorder(
            side: BorderSide(color: isDown ? colors.primary : colors.border),
            borderRadius: AppRadius.circular(AppRadius.xs),
          ),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            canRequestFocus: false,
            onTap: onPressed,
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 10),
              child: Text(
                tr('piano-roll-sustain'),
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                textAlign: TextAlign.center,
                style: _labelStyle(
                  colors,
                ).copyWith(color: isDown ? colors.onPrimary : colors.onSurface),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// The corner of the on-screen keyboard that is dragged to resize it.
class PanelResizeGrip extends StatelessWidget {
  const PanelResizeGrip({
    super.key,
    required this.onStart,
    required this.onDrag,
  });

  static const double extent = 14;

  final VoidCallback onStart;

  /// Called with how far the pointer moved.
  final ValueChanged<Offset> onDrag;

  @override
  Widget build(BuildContext context) => Tooltip(
    message: tr('piano-roll-keyboard-resize'),
    child: MouseRegion(
      cursor: SystemMouseCursors.resizeUpLeftDownRight,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onPanStart: (_) => onStart(),
        onPanUpdate: (details) => onDrag(details.delta),
        child: CustomPaint(
          size: const Size.square(extent),
          painter: _GripPainter(Theme.of(context).colorScheme.onSurfaceVariant),
        ),
      ),
    ),
  );
}

class _GripPainter extends CustomPainter {
  const _GripPainter(this.color);

  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = color
      ..strokeWidth = 1.2;
    for (final inset in const [4.0, 8.0]) {
      canvas.drawLine(
        Offset(size.width - 3, inset),
        Offset(inset, size.height - 3),
        paint,
      );
    }
  }

  @override
  bool shouldRepaint(_GripPainter oldDelegate) => oldDelegate.color != color;
}
