import 'dart:math' as math;
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/input/intents/workspace/action_history_intent.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_curve_editor.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/wavi.dart' as wavi_api;

/// Editor for the wavetable of one oscillator: its frames in a row, and the
/// chosen one as a wave to draw, as harmonics, and as a formula.
class WaviTableEditor extends ConsumerStatefulWidget {
  const WaviTableEditor({
    super.key,
    required this.ctx,
    required this.generatorId,
    required this.oscillator,
    required this.builtin,
  });

  final DawContext ctx;
  final int generatorId;
  final int oscillator;

  /// The built-in table that is shown until the first edit copies it.
  final int builtin;

  @override
  ConsumerState<WaviTableEditor> createState() => _WaviTableEditorState();
}

class _WaviTableEditorState extends ConsumerState<WaviTableEditor> {
  static const int _maxFrames = 256;

  final TextEditingController _formula = TextEditingController(
    text: 'sin(2*pi*x)',
  );

  wavi_api.UiWaviTable? _table;
  int _frame = 0;

  /// Wave and harmonics of the chosen frame. A drag changes them here first.
  Float32List _samples = Float32List(0);
  Float32List _harmonics = Float32List(0);
  int _harmonic = 0;

  Exception? _loadError;
  String? _formulaError;
  bool _isBusy = false;

  /// Last point of the stroke being drawn.
  Offset? _stroke;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _formula.dispose();
    super.dispose();
  }

  // ==========================================================================
  // DATA
  // ==========================================================================

  Future<void> _load() async {
    final result = await attemptAsync(() async {
      final table = await wavi_api.getWaviTable(
        ctx: widget.ctx,
        generatorId: widget.generatorId,
        oscillator: widget.oscillator,
        builtin: widget.builtin,
      );
      final chosen = _frame.clamp(0, table.frames - 1);
      final frame = await _fetchFrame(chosen);
      return (table, chosen, frame);
    });
    if (!mounted) return;
    setState(() {
      switch (result) {
        case Ok(value: (final table, final chosen, final frame)):
          _table = table;
          _frame = chosen;
          _show(frame);
          _loadError = null;
        case Error(:final error):
          _loadError = error;
      }
    });
  }

  Future<wavi_api.UiWaviFrame> _fetchFrame(int frame) => wavi_api.getWaviFrame(
    ctx: widget.ctx,
    generatorId: widget.generatorId,
    oscillator: widget.oscillator,
    builtin: widget.builtin,
    frame: frame,
  );

  void _show(wavi_api.UiWaviFrame frame) {
    _samples = Float32List.fromList(frame.samples);
    _harmonics = Float32List.fromList(frame.harmonics);
  }

  Future<void> _choose(int index) async {
    setState(() => _frame = index);
    final result = await attemptAsync(() => _fetchFrame(index));
    if (!mounted || _frame != index) return;
    switch (result) {
      case Ok(:final value):
        setState(() => _show(value));
      case Error(:final error):
        _report(error);
    }
  }

  /// Runs [edit] and shows the table after it with [frame] chosen.
  Future<Exception?> _edit(wavi_api.UiWaviTableEdit edit, {int? frame}) async {
    if (_isBusy) return null;
    setState(() => _isBusy = true);
    final result = await attemptAsync(
      () => wavi_api.editWaviTable(
        ctx: widget.ctx,
        generatorId: widget.generatorId,
        oscillator: widget.oscillator,
        edit: edit,
      ),
    );
    if (!mounted) return null;
    if (result.isOk() && frame != null) _frame = frame;
    await _load();
    if (mounted) setState(() => _isBusy = false);
    return result.isOk() ? null : result.err();
  }

  Future<void> _editOrReport(
    wavi_api.UiWaviTableEdit edit, {
    int? frame,
  }) async {
    final error = await _edit(edit, frame: frame);
    if (error != null) _report(error);
  }

  Future<void> _applyFormula({required bool toAll}) async {
    final error = await _edit(
      wavi_api.UiWaviTableEdit.formula(
        frame: toAll ? null : _frame,
        text: _formula.text,
      ),
    );
    if (!mounted) return;
    setState(() => _formulaError = error == null ? null : '$error');
  }

  void _report(Exception error) => ref
      .read(notificationProvider.notifier)
      .error(error, title: tr('plugins-wavi-table-failed'));

  Future<void> _stepHistory({required bool undo}) async {
    final project = ref.read(projectProvider.notifier);
    await (undo ? project.undoLastAction() : project.redoLastAction());
    if (mounted) await _load();
  }

  // ==========================================================================
  // DRAWING
  // ==========================================================================

  /// Draws a line from the last point of the stroke to [position], given as
  /// shares of the graph.
  void _draw(Offset position) {
    final from = _stroke ?? position;
    final count = _samples.length;
    if (count == 0) return;
    final start = (from.dx * (count - 1)).round();
    final end = (position.dx * (count - 1)).round();
    final step = end >= start ? 1 : -1;
    setState(() {
      for (var index = start; ; index += step) {
        final share = end == start ? 1.0 : (index - start) / (end - start);
        final height = from.dy + (position.dy - from.dy) * share;
        _samples[index] = 1 - 2 * height;
        if (index == end) break;
      }
      _stroke = position;
    });
  }

  void _drawHarmonic(Offset position) {
    final count = _harmonics.length;
    if (count == 0) return;
    setState(() {
      _harmonic = (position.dx * count).floor().clamp(0, count - 1);
      _harmonics[_harmonic] = HarmonicsPainter.amplitudeAt(position.dy);
    });
  }

  void _commitHarmonics() => _editOrReport(
    wavi_api.UiWaviTableEdit.harmonics(frame: _frame, amplitudes: _harmonics),
  );

  // ==========================================================================
  // LAYOUT
  // ==========================================================================

  @override
  Widget build(BuildContext context) {
    final table = _table;
    return Actions(
      actions: {
        UndoIntent: CallbackAction<UndoIntent>(
          onInvoke: (_) => _stepHistory(undo: true),
        ),
        RedoIntent: CallbackAction<RedoIntent>(
          onInvoke: (_) => _stepHistory(undo: false),
        ),
      },
      child: Focus(
        autofocus: true,
        child: Scaffold(
          appBar: AppBar(
            title: Text(
              table == null
                  ? tr('plugins-wavi-edit-table')
                  : '${tr('plugins-wavi-edit-table')}: ${table.name}',
              style: const TextStyle(fontSize: 14, fontWeight: FontWeight.bold),
            ),
            actions: [
              HistoryButtons(
                onUndo: () => _stepHistory(undo: true),
                onRedo: () => _stepHistory(undo: false),
              ),
            ],
          ),
          body: switch ((table, _loadError)) {
            (_, final error?) => Center(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                spacing: 12,
                children: [
                  Text(
                    '$error',
                    style: TextStyle(
                      color: Theme.of(context).colorScheme.error,
                    ),
                  ),
                  OutlinedButton(
                    onPressed: _load,
                    child: Text(tr('plugins-wavi-try-again')),
                  ),
                ],
              ),
            ),
            (final table?, _) => SingleChildScrollView(
              padding: const EdgeInsets.all(20),
              child: Center(
                child: ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: 1120),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    spacing: 24,
                    children: [
                      _buildFrames(context, table),
                      _buildWave(context),
                      _buildHarmonics(context),
                      _buildFormula(context),
                    ],
                  ),
                ),
              ),
            ),
            _ => const Center(child: CircularProgressIndicator()),
          },
        ),
      ),
    );
  }

  Widget _buildFrames(BuildContext context, wavi_api.UiWaviTable table) {
    final count = table.frames;
    final canAdd = !_isBusy && count < _maxFrames;
    final ink = graphInkOf(context);

    return PluginSection(
      title: tr('plugins-wavi-frame', {'number': _frame + 1, 'count': count}),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 10,
        children: [
          SizedBox(
            height: 72,
            child: ReorderableList(
              scrollDirection: Axis.horizontal,
              itemCount: count,
              onReorderItem: (from, to) => _editOrReport(
                wavi_api.UiWaviTableEdit.move(from: from, to: to),
                frame: to,
              ),
              itemBuilder: (context, index) =>
                  ReorderableDelayedDragStartListener(
                    key: ValueKey(index),
                    index: index,
                    child: _FrameTile(
                      number: index + 1,
                      isChosen: index == _frame,
                      onPressed: () => _choose(index),
                      painter: _FramePainter(
                        table: table,
                        frame: index,
                        ink: ink,
                      ),
                    ),
                  ),
            ),
          ),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              OutlinedButton(
                onPressed: canAdd
                    ? () => _editOrReport(
                        wavi_api.UiWaviTableEdit.duplicate(frame: _frame),
                        frame: _frame + 1,
                      )
                    : null,
                child: Text(tr('plugins-wavi-duplicate-frame')),
              ),
              OutlinedButton(
                onPressed: !_isBusy && _frame > 0
                    ? () => _editOrReport(
                        wavi_api.UiWaviTableEdit.move(
                          from: _frame,
                          to: _frame - 1,
                        ),
                        frame: _frame - 1,
                      )
                    : null,
                child: Text(tr('plugins-wavi-move-left')),
              ),
              OutlinedButton(
                onPressed: !_isBusy && _frame < count - 1
                    ? () => _editOrReport(
                        wavi_api.UiWaviTableEdit.move(
                          from: _frame,
                          to: _frame + 1,
                        ),
                        frame: _frame + 1,
                      )
                    : null,
                child: Text(tr('plugins-wavi-move-right')),
              ),
              TextButton(
                onPressed: !_isBusy && count > 1
                    ? () => _editOrReport(
                        wavi_api.UiWaviTableEdit.remove(frame: _frame),
                        frame: math.max(0, _frame - 1),
                      )
                    : null,
                child: Text(tr('plugins-wavi-remove-frame')),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildWave(BuildContext context) => PluginSection(
    title: tr('plugins-wavi-wave'),
    child: PluginGraph(
      height: 220,
      semanticLabel: tr('plugins-wavi-wave'),
      painter: _WavePainter(
        samples: List.unmodifiable(_samples),
        ink: graphInkOf(context),
      ),
      drag: GraphDrag(
        onStart: (position) {
          _stroke = null;
          _draw(position);
        },
        onMove: (position, _) => _draw(position),
        onEnd: () {
          _stroke = null;
          _editOrReport(
            wavi_api.UiWaviTableEdit.draw(frame: _frame, samples: _samples),
          );
        },
      ),
    ),
  );

  Widget _buildHarmonics(BuildContext context) => PluginSection(
    title: tr('plugins-wavi-harmonics'),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: 12,
      children: [
        PluginGraph(
          height: 160,
          semanticLabel: tr('plugins-wavi-harmonics'),
          painter: HarmonicsPainter(
            amplitudes: List.unmodifiable(_harmonics),
            selected: _harmonic,
            ink: graphInkOf(context),
          ),
          drag: GraphDrag(
            onStart: _drawHarmonic,
            onMove: (position, _) => _drawHarmonic(position),
            onEnd: _commitHarmonics,
          ),
        ),
        if (_harmonics.isNotEmpty)
          Wrap(
            spacing: 8,
            children: [
              LabelledKnob(
                label: tr('plugins-wavi-harmonic'),
                value: _harmonic + 1,
                min: 1,
                max: _harmonics.length.toDouble(),
                defaultValue: 1,
                step: 1,
                format: formatCount,
                onChanged: (number) =>
                    setState(() => _harmonic = number.round() - 1),
                onEnd: () {},
              ),
              LabelledKnob(
                label: tr('plugins-wavi-harmonic-level'),
                value: _harmonics[_harmonic],
                min: 0,
                max: 1,
                defaultValue: 0,
                step: 0.01,
                format: formatPercent,
                onChanged: (level) =>
                    setState(() => _harmonics[_harmonic] = level),
                onEnd: _commitHarmonics,
              ),
            ],
          ),
      ],
    ),
  );

  Widget _buildFormula(BuildContext context) => PluginSection(
    title: tr('plugins-wavi-formula'),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: 12,
      children: [
        TextField(
          controller: _formula,
          decoration: InputDecoration(
            border: const OutlineInputBorder(),
            labelText: tr('plugins-wavi-formula-label'),
            helperText: tr('plugins-wavi-formula-help'),
            errorText: _formulaError,
          ),
          onSubmitted: (_) => _applyFormula(toAll: false),
        ),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            OutlinedButton(
              onPressed: _isBusy ? null : () => _applyFormula(toAll: false),
              child: Text(tr('plugins-wavi-formula-frame')),
            ),
            OutlinedButton(
              onPressed: _isBusy ? null : () => _applyFormula(toAll: true),
              child: Text(tr('plugins-wavi-formula-all')),
            ),
          ],
        ),
      ],
    ),
  );
}

/// Undo and redo, which the main window's menus cannot reach while another
/// page covers them.
class HistoryButtons extends StatelessWidget {
  const HistoryButtons({super.key, required this.onUndo, required this.onRedo});

  final VoidCallback onUndo;
  final VoidCallback onRedo;

  @override
  Widget build(BuildContext context) => Row(
    mainAxisSize: MainAxisSize.min,
    children: [
      IconButton(
        onPressed: onUndo,
        tooltip: tr('app-menu-undo'),
        icon: const Icon(Icons.undo, size: 20),
      ),
      IconButton(
        onPressed: onRedo,
        tooltip: tr('app-menu-redo'),
        icon: const Icon(Icons.redo, size: 20),
      ),
      const SizedBox(width: 8),
    ],
  );
}

class _FrameTile extends StatelessWidget {
  const _FrameTile({
    required this.number,
    required this.isChosen,
    required this.onPressed,
    required this.painter,
  });

  final int number;
  final bool isChosen;
  final VoidCallback onPressed;
  final CustomPainter painter;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.only(right: 6),
      child: Semantics(
        button: true,
        selected: isChosen,
        label: '$number',
        child: Material(
          color: isChosen
              ? colors.primaryContainer
              : colors.surfaceContainerLowest,
          shape: RoundedRectangleBorder(
            borderRadius: AppRadius.circular(AppRadius.xs),
            side: BorderSide(
              color: isChosen ? colors.primary : colors.border,
              width: isChosen ? 2 : 1,
            ),
          ),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            onTap: onPressed,
            focusColor: colors.onSurface.withValues(alpha: 0.24),
            child: SizedBox(
              width: 72,
              child: Column(
                children: [
                  Expanded(
                    child: CustomPaint(
                      painter: painter,
                      child: const SizedBox.expand(),
                    ),
                  ),
                  ExcludeSemantics(
                    child: Text(
                      '$number',
                      style: TextStyle(
                        color: isChosen
                            ? colors.onPrimaryContainer
                            : colors.onSurfaceVariant,
                        fontSize: 11,
                      ),
                    ),
                  ),
                  const SizedBox(height: 4),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// A frame of the table's overview.
class _FramePainter extends CustomPainter {
  const _FramePainter({
    required this.table,
    required this.frame,
    required this.ink,
  });

  final wavi_api.UiWaviTable table;
  final int frame;
  final GraphInk ink;

  @override
  void paint(Canvas canvas, Size size) {
    final points = table.points;
    final first = frame * points;
    _paintWave(
      canvas,
      size,
      count: points,
      at: (index) => table.overview[first + index],
      color: ink.line,
      width: 1.5,
    );
  }

  @override
  bool shouldRepaint(covariant _FramePainter old) =>
      old.table != table || old.frame != frame || old.ink != ink;
}

class _WavePainter extends CustomPainter {
  const _WavePainter({required this.samples, required this.ink});

  final List<double> samples;
  final GraphInk ink;

  @override
  void paint(Canvas canvas, Size size) {
    for (var part = 1; part < 8; part++) {
      final x = part / 8 * size.width;
      canvas.drawLine(
        Offset(x, 0),
        Offset(x, size.height),
        Paint()..color = ink.grid,
      );
    }
    final middle = size.height / 2;
    canvas.drawLine(
      Offset(0, middle),
      Offset(size.width, middle),
      Paint()..color = ink.axis,
    );
    _paintWave(
      canvas,
      size,
      count: samples.length,
      at: (index) => samples[index],
      color: ink.line,
      width: 2,
    );
  }

  @override
  bool shouldRepaint(covariant _WavePainter old) =>
      old.samples != samples || old.ink != ink;
}

void _paintWave(
  Canvas canvas,
  Size size, {
  required int count,
  required double Function(int index) at,
  required Color color,
  required double width,
}) {
  if (count < 2) return;
  final reach = size.height / 2 - 4;
  final path = Path();
  for (var index = 0; index < count; index++) {
    final x = index / (count - 1) * size.width;
    final y = size.height / 2 - at(index) * reach;
    index == 0 ? path.moveTo(x, y) : path.lineTo(x, y);
  }
  canvas.drawPath(
    path,
    Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeJoin = StrokeJoin.round
      ..strokeWidth = width,
  );
}

/// Bars for the harmonics of a wave. The heights are in decibels, so that
/// quiet harmonics are visible.
class HarmonicsPainter extends CustomPainter {
  const HarmonicsPainter({
    required this.amplitudes,
    required this.selected,
    required this.ink,
  });

  static const double _floorDb = -60;

  final List<double> amplitudes;
  final int selected;
  final GraphInk ink;

  /// Amplitude at a height of the graph, where 0 is the top.
  static double amplitudeAt(double height) =>
      height >= 0.99 ? 0 : math.pow(10, _floorDb * height / 20).toDouble();

  static double _heightOf(double amplitude) => amplitude <= 0
      ? 0
      : (1 - 20 * math.log(amplitude) / math.ln10 / _floorDb).clamp(0.0, 1.0);

  @override
  void paint(Canvas canvas, Size size) {
    final width = size.width / math.max(1, amplitudes.length);
    for (final db in const [-20.0, -40.0]) {
      final y = db / _floorDb * size.height;
      canvas.drawLine(
        Offset(0, y),
        Offset(size.width, y),
        Paint()..color = ink.grid,
      );
      paintGraphLabel(
        canvas,
        '${db.round()} dB',
        Offset(size.width - 4, y),
        ink.label,
        anchor: Alignment.bottomRight,
      );
    }
    for (final (index, amplitude) in amplitudes.indexed) {
      final height = _heightOf(amplitude) * size.height;
      canvas.drawRect(
        Rect.fromLTWH(
          index * width,
          size.height - height,
          math.max(1, width - 1),
          height,
        ),
        Paint()..color = index == selected ? ink.second : ink.line,
      );
    }
  }

  @override
  bool shouldRepaint(covariant HarmonicsPainter old) =>
      old.amplitudes != amplitudes ||
      old.selected != selected ||
      old.ink != ink;
}
