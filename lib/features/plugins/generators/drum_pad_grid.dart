import 'dart:math' as math;

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';

/// How loud each drum pad is. Listeners draw it without rebuilding the rest of
/// the screen.
class PadLevels extends ChangeNotifier {
  /// How much of its level a pad keeps from one frame to the next, so that
  /// short hits stay visible.
  static const double _kept = 0.88;

  /// Below this a pad counts as silent.
  static const double _silence = 0.001;

  final List<double> _levels = List.filled(DrumPadGrid.pads, 0);

  /// Peak of [pad], where 1 is full scale.
  double operator [](int pad) => _levels[pad];

  /// Takes over the peak of each pad.
  void receive(List<double> peaks) {
    var changed = false;

    for (var pad = 0; pad < math.min(_levels.length, peaks.length); pad++) {
      final level = math.max(peaks[pad], _levels[pad] * _kept);
      final next = level < _silence ? 0.0 : level;
      changed |= next != _levels[pad];
      _levels[pad] = next;
    }
    if (changed) notifyListeners();
  }
}

/// The sixteen pads, with the first one at the bottom left as on hardware.
/// Pressing one plays it.
class DrumPadGrid extends StatelessWidget {
  const DrumPadGrid({
    super.key,
    required this.names,
    required this.selected,
    required this.levels,
    required this.onPressed,
    required this.onReleased,
  });

  static const int pads = 16;

  /// Key of the first pad; the others follow it.
  static const int firstKey = 36;

  static const int _columns = 4;

  /// Name of the sample on each pad; null for an empty one.
  final List<String?> names;
  final int selected;
  final PadLevels levels;
  final ValueChanged<int> onPressed;
  final ValueChanged<int> onReleased;

  @override
  Widget build(BuildContext context) => Column(
    spacing: 8,
    children: [
      for (var row = pads ~/ _columns - 1; row >= 0; row--)
        Row(
          spacing: 8,
          children: [
            for (var column = 0; column < _columns; column++)
              Expanded(child: _buildPad(row * _columns + column)),
          ],
        ),
    ],
  );

  Widget _buildPad(int pad) => _DrumPad(
    key: ValueKey('drum-pad-$pad'),
    pad: pad,
    name: names[pad],
    isSelected: pad == selected,
    levels: levels,
    onPressed: () => onPressed(pad),
    onReleased: () => onReleased(pad),
  );
}

class _DrumPad extends StatefulWidget {
  const _DrumPad({
    super.key,
    required this.pad,
    required this.name,
    required this.isSelected,
    required this.levels,
    required this.onPressed,
    required this.onReleased,
  });

  final int pad;
  final String? name;
  final bool isSelected;
  final PadLevels levels;
  final VoidCallback onPressed;
  final VoidCallback onReleased;

  @override
  State<_DrumPad> createState() => _DrumPadState();
}

class _DrumPadState extends State<_DrumPad> {
  /// Quietest level the bar shows, in dB.
  static const double _floorDb = -48;

  final _focus = FocusNode();
  bool _isHovered = false;
  bool _isFocused = false;

  @override
  void dispose() {
    _focus.dispose();
    super.dispose();
  }

  KeyEventResult _onKey(FocusNode node, KeyEvent event) {
    final isPlayKey =
        event.logicalKey == LogicalKeyboardKey.space ||
        event.logicalKey == LogicalKeyboardKey.enter;
    if (!isPlayKey) return KeyEventResult.ignored;
    if (event is KeyDownEvent) widget.onPressed();
    if (event is KeyUpEvent) widget.onReleased();
    return KeyEventResult.handled;
  }

  void _onPointerDown(PointerDownEvent event) {
    if (event.buttons != kPrimaryButton) return;
    _focus.requestFocus();
    widget.onPressed();
  }

  /// A tap of a screen reader has no end, so the pad is let go at once.
  void _hit() {
    widget.onPressed();
    widget.onReleased();
  }

  double _share(double level) {
    if (level <= 0) return 0;
    final db = 20 * math.log(level) / math.ln10;
    return (1 - db / _floorDb).clamp(0.0, 1.0);
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final name = widget.name;
    final note = formatNoteName(DrumPadGrid.firstKey + widget.pad);
    final number = '${widget.pad + 1}';
    final border = _isFocused || widget.isSelected
        ? Border.all(
            color: _isFocused ? colors.onSurface : colors.primary,
            width: 2,
          )
        : Border.all(color: colors.border);

    return Semantics(
      button: true,
      selected: widget.isSelected,
      label: '${tr('plugins-pads-pad', {'number': number})}, $note',
      value: name ?? tr('plugins-pads-empty'),
      onTap: _hit,
      excludeSemantics: true,
      child: Focus(
        focusNode: _focus,
        onKeyEvent: _onKey,
        onFocusChange: (isFocused) {
          setState(() => _isFocused = isFocused);
          if (!isFocused) widget.onReleased();
        },
        child: MouseRegion(
          cursor: SystemMouseCursors.click,
          onEnter: (_) => setState(() => _isHovered = true),
          onExit: (_) => setState(() => _isHovered = false),
          // A pad must sound when it is touched. A tap is only recognized
          // once it is clear that the page does not scroll.
          child: Listener(
            onPointerDown: _onPointerDown,
            onPointerUp: (_) => widget.onReleased(),
            onPointerCancel: (_) => widget.onReleased(),
            child: AspectRatio(
              aspectRatio: 1,
              child: Container(
                padding: EdgeInsets.all(
                  widget.isSelected || _isFocused ? 7 : 8,
                ),
                decoration: BoxDecoration(
                  color: _isHovered
                      ? colors.surfaceContainerHighest
                      : colors.surfaceContainerHigh,
                  border: border,
                  borderRadius: AppRadius.circular(AppRadius.sm),
                ),
                child: _buildFace(colors, number: number, note: note),
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildFace(
    ColorScheme colors, {
    required String number,
    required String note,
  }) {
    final quiet = TextStyle(color: colors.onSurfaceVariant, fontSize: 11);

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text(
              number,
              style: quiet.copyWith(
                color: colors.onSurface,
                fontWeight: FontWeight.w600,
              ),
            ),
            Flexible(child: Text(note, maxLines: 1, style: quiet)),
          ],
        ),
        const SizedBox(height: 4),
        Expanded(
          child: Text(
            widget.name ?? tr('plugins-pads-empty'),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: widget.name == null
                ? quiet
                : TextStyle(color: colors.onSurface, fontSize: 12),
          ),
        ),
        RepaintBoundary(
          child: SizedBox(
            height: 4,
            child: ListenableBuilder(
              listenable: widget.levels,
              builder: (context, _) => FractionallySizedBox(
                alignment: Alignment.centerLeft,
                widthFactor: _share(widget.levels[widget.pad]),
                child: ColoredBox(color: colors.secondary),
              ),
            ),
          ),
        ),
      ],
    );
  }
}
