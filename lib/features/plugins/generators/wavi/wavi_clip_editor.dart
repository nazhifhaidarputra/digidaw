import 'dart:math' as math;

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_curve_editor.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_menu.dart';
import 'package:karbeat/src/rust/api/wavi.dart' as wavi_api;

/// Small piano roll for a clip of Wavi.
///
/// A double click adds a note, or removes the one below it. Dragging a note
/// moves it, and dragging its end changes its length. The controls under the
/// roll do the same from the keyboard.
class WaviClipEditor extends StatefulWidget {
  const WaviClipEditor({
    super.key,
    required this.clip,
    required this.semanticLabel,
    required this.onChanged,
  });

  static const int maxNotes = 256;

  /// Lengths a clip can have, in beats.
  static const List<double> lengths = [1, 2, 4, 8, 16, 32, 64];

  final wavi_api.UiWaviClip clip;
  final String semanticLabel;

  /// Receives the clip when an edit is complete.
  final ValueChanged<wavi_api.UiWaviClip> onChanged;

  @override
  State<WaviClipEditor> createState() => _WaviClipEditorState();
}

enum _Grip { move, resize }

class _WaviClipEditorState extends State<WaviClipEditor> {
  static const double _rowHeight = 14;
  static const double _keyWidth = 44;

  /// Width of a note's end that changes its length, in pixels.
  static const double _endWidth = 10;

  /// Notes start and end on sixteenths.
  static const double _step = 0.25;

  static const int _lowestKey = 24;
  static const int _highestKey = 96;
  static const int _rows = _highestKey - _lowestKey + 1;

  /// Shows the octave around the key that plays a clip as it is drawn.
  final ScrollController _scroll = ScrollController(
    initialScrollOffset: (_highestKey - 72) * _rowHeight,
  );

  late double _beats = widget.clip.beats;
  late List<wavi_api.UiWaviNote> _notes = widget.clip.notes.toList();
  int? _selected;

  _Grip? _grip;

  /// Distance from the start of the dragged note to the pointer, in beats.
  double _offset = 0;

  @override
  void didUpdateWidget(WaviClipEditor old) {
    super.didUpdateWidget(old);
    if (_grip != null || old.clip == widget.clip) return;
    _beats = widget.clip.beats;
    final selected = _selected;
    final note = selected == null || selected >= _notes.length
        ? null
        : _notes[selected];
    _notes = widget.clip.notes.toList();
    // The engine sorts the notes, so the chosen one may have another place.
    final place = note == null ? -1 : _notes.indexOf(note);
    _selected = place == -1 ? null : place;
  }

  @override
  void dispose() {
    _scroll.dispose();
    super.dispose();
  }

  void _commit() => widget.onChanged(
    wavi_api.UiWaviClip(beats: _beats, notes: List.unmodifiable(_notes)),
  );

  static double _snapped(double beats) => (beats / _step).round() * _step;

  double _beatAt(double x, double width) => x / width * _beats;

  int _keyAt(double y) =>
      (_highestKey - y ~/ _rowHeight).clamp(_lowestKey, _highestKey);

  int? _noteAt(Offset at, double width) {
    final beat = _beatAt(at.dx, width);
    final key = _keyAt(at.dy);
    final place = _notes.lastIndexWhere(
      (note) =>
          note.key == key && beat >= note.beat && beat < note.beat + note.beats,
    );
    return place == -1 ? null : place;
  }

  void _replace(int index, wavi_api.UiWaviNote note) => setState(() {
    final beat = note.beat.clamp(0.0, _beats - _step);
    _notes[index] = note.copyWith(
      beat: beat,
      beats: note.beats.clamp(_step, _beats - beat),
      key: note.key.clamp(_lowestKey, _highestKey),
    );
  });

  void _add(double beat, int key) {
    if (_notes.length >= WaviClipEditor.maxNotes) return;
    setState(() {
      _notes.add(
        wavi_api.UiWaviNote(
          beat: beat.clamp(0.0, _beats - _step),
          beats: math.min(0.5, _beats - beat).clamp(_step, _beats),
          key: key,
          velocity: 100,
        ),
      );
      _selected = _notes.length - 1;
    });
    _commit();
  }

  /// Adds a note after the chosen one, or at the start of an empty clip.
  void _addAfterSelected() {
    final selected = _selected;
    if (selected == null) return _add(0, 60);
    final note = _notes[selected];
    final next = note.beat + note.beats;
    _add(next >= _beats ? 0 : next, note.key);
  }

  void _remove(int index) {
    setState(() {
      _notes.removeAt(index);
      _selected = null;
    });
    _commit();
  }

  void _select(int direction) {
    if (_notes.isEmpty) return;
    final selected = _selected;
    setState(
      () => _selected = selected == null
          ? 0
          : (selected + direction) % _notes.length,
    );
  }

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    spacing: 12,
    children: [_buildRoll(context), _buildControls(context)],
  );

  Widget _buildRoll(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    const height = _rows * _rowHeight;
    final ink = graphInkOf(context);

    return Semantics(
      image: true,
      label: widget.semanticLabel,
      child: Container(
        height: 260,
        decoration: BoxDecoration(
          color: colors.surfaceContainerLowest,
          border: Border.all(color: colors.border),
          borderRadius: AppRadius.circular(AppRadius.sm),
        ),
        clipBehavior: Clip.antiAlias,
        child: Scrollbar(
          controller: _scroll,
          child: SingleChildScrollView(
            controller: _scroll,
            child: SizedBox(
              height: height,
              child: Row(
                children: [
                  CustomPaint(
                    size: const Size(_keyWidth, height),
                    painter: _KeysPainter(ink: ink),
                  ),
                  Expanded(
                    child: LayoutBuilder(
                      builder: (context, constraints) =>
                          _buildGrid(Size(constraints.maxWidth, height), ink),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildGrid(Size size, GraphInk ink) {
    void start(DragStartDetails details) {
      final at = details.localPosition;
      final index = _noteAt(at, size.width);
      if (index == null) return;
      final note = _notes[index];
      final end = (note.beat + note.beats) / _beats * size.width;
      setState(() => _selected = index);
      _grip = end - at.dx < _endWidth ? _Grip.resize : _Grip.move;
      _offset = _beatAt(at.dx, size.width) - note.beat;
    }

    void move(DragUpdateDetails details) {
      final selected = _selected;
      if (_grip == null || selected == null) return;
      final note = _notes[selected];
      final beat = _beatAt(details.localPosition.dx, size.width);
      _replace(
        selected,
        _grip == _Grip.resize
            ? note.copyWith(beats: _snapped(beat - note.beat))
            : note.copyWith(
                beat: _snapped(beat - _offset),
                key: _keyAt(details.localPosition.dy),
              ),
      );
    }

    void end(DragEndDetails _) {
      if (_grip == null) return;
      _grip = null;
      _commit();
    }

    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      dragStartBehavior: DragStartBehavior.down,
      onTapUp: (details) => setState(
        () => _selected = _noteAt(details.localPosition, size.width),
      ),
      onDoubleTapDown: (details) {
        final index = _noteAt(details.localPosition, size.width);
        if (index != null) return _remove(index);
        final beat = _beatAt(details.localPosition.dx, size.width);
        _add((beat / _step).floor() * _step, _keyAt(details.localPosition.dy));
      },
      // Without this, the double tap is not recognized.
      onDoubleTap: () {},
      onPanStart: start,
      onPanUpdate: move,
      onPanEnd: end,
      child: CustomPaint(
        size: size,
        painter: _RollPainter(
          beats: _beats,
          notes: List.unmodifiable(_notes),
          selected: _selected,
          ink: ink,
        ),
      ),
    );
  }

  Widget _buildControls(BuildContext context) {
    final selected = _selected;
    final note = selected == null ? null : _notes[selected];
    final length = WaviClipEditor.lengths.indexOf(_beats);

    return Wrap(
      spacing: 8,
      runSpacing: 12,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        PluginMenu(
          label: tr('plugins-wavi-clip-length'),
          width: 112,
          options: [
            for (final beats in WaviClipEditor.lengths)
              tr('plugins-wavi-beats', {'count': beats.round()}),
          ],
          selected: length == -1 ? null : length,
          onSelected: (index) {
            setState(() {
              _beats = WaviClipEditor.lengths[index];
              _notes.removeWhere((note) => note.beat >= _beats);
              _selected = null;
            });
            _commit();
          },
        ),
        IconButton(
          onPressed: _notes.isEmpty ? null : () => _select(-1),
          tooltip: tr('plugins-wavi-previous-note'),
          icon: const Icon(Icons.chevron_left),
        ),
        IconButton(
          onPressed: _notes.isEmpty ? null : () => _select(1),
          tooltip: tr('plugins-wavi-next-note'),
          icon: const Icon(Icons.chevron_right),
        ),
        if (selected != null && note != null) ...[
          _knob(
            tr('plugins-wavi-note-key'),
            note.key.toDouble(),
            min: _lowestKey.toDouble(),
            max: _highestKey.toDouble(),
            step: 1,
            format: (key) => formatNoteName(key.round()),
            set: (value) => note.copyWith(key: value.round()),
          ),
          _knob(
            tr('plugins-wavi-note-start'),
            note.beat,
            min: 0,
            max: _beats - _step,
            step: _step,
            format: formatNumber,
            set: (value) => note.copyWith(beat: value),
          ),
          _knob(
            tr('plugins-wavi-note-length'),
            note.beats,
            min: _step,
            max: math.max(_beats - note.beat, 2 * _step),
            step: _step,
            format: formatNumber,
            set: (value) => note.copyWith(beats: value),
          ),
          _knob(
            tr('plugins-wavi-note-velocity'),
            note.velocity.toDouble(),
            min: 1,
            max: 127,
            step: 1,
            format: formatCount,
            set: (value) => note.copyWith(velocity: value.round()),
          ),
        ],
        OutlinedButton(
          onPressed: _notes.length < WaviClipEditor.maxNotes
              ? _addAfterSelected
              : null,
          child: Text(tr('plugins-wavi-add-note')),
        ),
        TextButton(
          onPressed: selected == null ? null : () => _remove(selected),
          child: Text(tr('plugins-wavi-remove-note')),
        ),
      ],
    );
  }

  Widget _knob(
    String label,
    double value, {
    required double min,
    required double max,
    required double step,
    required String Function(double value) format,
    required wavi_api.UiWaviNote Function(double value) set,
  }) => LabelledKnob(
    label: label,
    value: value,
    min: min,
    max: max,
    defaultValue: value,
    step: step,
    format: format,
    onChanged: (next) {
      final selected = _selected;
      if (selected != null) _replace(selected, set(next));
    },
    onEnd: _commit,
  );
}

bool _isBlack(int key) => const {1, 3, 6, 8, 10}.contains(key % 12);

/// The keys at the left of the roll, with the name of every C.
class _KeysPainter extends CustomPainter {
  const _KeysPainter({required this.ink});

  final GraphInk ink;

  @override
  void paint(Canvas canvas, Size size) {
    const row = _WaviClipEditorState._rowHeight;
    for (var index = 0; index < _WaviClipEditorState._rows; index++) {
      final key = _WaviClipEditorState._highestKey - index;
      final top = index * row;
      if (_isBlack(key)) {
        canvas.drawRect(
          Rect.fromLTWH(0, top, size.width, row),
          Paint()..color = ink.axis,
        );
      }
      if (key % 12 == 0) {
        paintGraphLabel(
          canvas,
          formatNoteName(key),
          Offset(6, top + row / 2),
          ink.label,
          anchor: Alignment.centerLeft,
        );
      }
    }
  }

  @override
  bool shouldRepaint(covariant _KeysPainter old) => old.ink != ink;
}

class _RollPainter extends CustomPainter {
  const _RollPainter({
    required this.beats,
    required this.notes,
    required this.selected,
    required this.ink,
  });

  final double beats;
  final List<wavi_api.UiWaviNote> notes;
  final int? selected;
  final GraphInk ink;

  @override
  void paint(Canvas canvas, Size size) {
    const row = _WaviClipEditorState._rowHeight;
    final grid = Paint()..color = ink.grid;
    final strong = Paint()..color = ink.axis;
    for (var index = 0; index < _WaviClipEditorState._rows; index++) {
      final key = _WaviClipEditorState._highestKey - index;
      final top = index * row;
      if (_isBlack(key)) {
        canvas.drawRect(Rect.fromLTWH(0, top, size.width, row), grid);
      }
      if (key % 12 == 0) {
        canvas.drawLine(
          Offset(0, top + row),
          Offset(size.width, top + row),
          strong,
        );
      }
    }

    // Long clips show beats only; sixteenths would fill the grid.
    final lines = beats > 16 ? beats.round() : (beats * 4).round();
    for (var line = 1; line < lines; line++) {
      final x = line / lines * size.width;
      final isBeat = (line * beats / lines) % 1 == 0;
      canvas.drawLine(
        Offset(x, 0),
        Offset(x, size.height),
        isBeat ? strong : grid,
      );
    }

    for (final (index, note) in notes.indexed) {
      final rect = Rect.fromLTWH(
        note.beat / beats * size.width,
        (_WaviClipEditorState._highestKey - note.key) * row,
        math.max(3, note.beats / beats * size.width - 1),
        row - 1,
      );
      final box = RRect.fromRectAndRadius(rect, const Radius.circular(2));
      // Quiet notes are paler, as in the main piano roll.
      final strength = 0.4 + 0.6 * note.velocity / 127;
      canvas.drawRRect(
        box,
        Paint()..color = ink.line.withValues(alpha: strength),
      );
      if (index == selected) {
        canvas.drawRRect(
          box,
          Paint()
            ..color = ink.handle
            ..style = PaintingStyle.stroke
            ..strokeWidth = 2,
        );
      }
    }
  }

  @override
  bool shouldRepaint(covariant _RollPainter old) =>
      old.beats != beats ||
      old.notes != notes ||
      old.selected != selected ||
      old.ink != ink;
}
