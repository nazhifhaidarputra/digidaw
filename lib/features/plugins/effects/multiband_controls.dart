import 'package:flutter/material.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/gain_meters.dart';
import 'package:karbeat/features/plugins/effects/multiband_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_segments.dart';
import 'package:karbeat/features/plugins/widgets/builtin/telemetry_numbers.dart';
import 'package:karbeat/src/rust/api/plugin.dart';
import 'package:karbeat/src/rust/api/plugins/opaque.dart';

/// Parameters that the graph shows of a band. [lower] is the level below which
/// a band is turned up, if the compressor does that.
typedef GraphBandSpecs = ({
  UiPluginParameter active,
  UiPluginParameter solo,
  UiPluginParameter threshold,
  UiPluginParameter? lower,
});

/// The bands over frequency with their meters, and the splits between them, as
/// the multiband compressors share them.
mixin MultibandControls<T extends AbstractPluginScreen> on PluginControls<T> {
  UiPluginParameter get bandCountSpec;
  List<UiPluginParameter> get splitSpecs;
  List<GraphBandSpecs> get graphBands;

  late final GainMeters meters = GainMeters(graphBands.length);
  int _selected = 0;

  /// The parameter that a drag on the graph moves, and its place if it is a
  /// split.
  UiPluginParameter? _dragged;
  int? _draggedSplit;

  @override
  List<String> getRequestedZeroCopyBuffers() => ['meters'];

  @override
  void onZeroCopyBuffersReceived(Map<String, ZeroCopyHandle> buffers) {
    final numbers = switch (buffers['meters']) {
      final handle? => takeNumbers(handle),
      null => null,
    };
    if (numbers != null) meters.receive(numbers);
  }

  @override
  void dispose() {
    super.dispose();
    meters.dispose();
  }

  int get bandCount => valueOf(bandCountSpec).round();

  int get selectedBand => _selected.clamp(0, bandCount - 1);

  List<double> get _splits =>
      orderedSplits(splitSpecs.take(bandCount - 1).map(valueOf));

  Widget buildBands(BuildContext context) {
    final count = bandCountSpec;
    final bands = graphBands.take(bandCount);
    final anySolo = bands.any((band) => flagOf(band.solo));

    return PluginSection(
      title: tr('plugins-section-bands'),
      trailing: Semantics(
        container: true,
        label: count.name,
        child: PluginSegments(
          labels: [
            for (var bands = count.min; bands <= count.max; bands++)
              formatCount(bands),
          ],
          selected: (bandCount - count.min).round(),
          onSelected: (index) => setOnce(count, count.min + index),
        ),
      ),
      child: PluginGraph(
        height: MultibandPainter.height,
        semanticLabel: tr('plugins-section-bands'),
        painter: MultibandPainter(
          splits: _splits,
          bands: [
            for (final band in bands)
              (
                thresholdDb: valueOf(band.threshold),
                lowerThresholdDb: switch (band.lower) {
                  final lower? => valueOf(lower),
                  null => null,
                },
                isActive: flagOf(band.active),
                isHeard: flagOf(band.solo) || !anySolo,
              ),
          ],
          selected: selectedBand,
          meters: meters,
          ink: graphInkOf(context),
        ),
        drag: GraphDrag(
          onStart: _startDrag,
          onMove: _moveDrag,
          onEnd: _endDrag,
        ),
      ),
    );
  }

  // ==========================================================================
  // DRAGGING ON THE GRAPH
  // ==========================================================================

  void _startDrag(Offset position) {
    final handle = MultibandPainter.handleAt(_splits, position);
    final spec = handle.isSplit
        ? splitSpecs[handle.index]
        : _thresholdAt(graphBands[handle.index], position);

    setState(() {
      _dragged = spec;
      _draggedSplit = handle.isSplit ? handle.index : null;
      if (!handle.isSplit) _selected = handle.index;
    });
    beginParameterEdit(spec.id);
  }

  /// The closest threshold of [band].
  UiPluginParameter _thresholdAt(GraphBandSpecs band, Offset position) {
    final lower = band.lower;
    if (lower == null) return band.threshold;
    final db = MultibandPainter.dbAt(position.dy);
    final isLower =
        (db - valueOf(lower)).abs() < (db - valueOf(band.threshold)).abs();
    return isLower ? lower : band.threshold;
  }

  void _moveDrag(Offset position, Offset _) {
    final spec = _dragged;
    if (spec == null) return;

    final index = _draggedSplit;
    if (index == null) {
      moveTo(spec, MultibandPainter.dbAt(position.dy));
      return;
    }

    // A split stays between its neighbours.
    final splits = _splits;
    final lowest = index > 0 ? splits[index - 1] : spec.min;
    final highest = index + 1 < splits.length ? splits[index + 1] : spec.max;
    moveTo(spec, MultibandPainter.hzAt(position.dx).clamp(lowest, highest));
  }

  void _endDrag() {
    final spec = _dragged;
    if (spec != null) endParameterEdit(spec.id);
    _dragged = null;
  }

  // ==========================================================================
  // CONTROLS
  // ==========================================================================

  /// Chooses the band to edit, above its switches, its meters and [knobs].
  Widget buildSelectedBand({
    required List<Widget> knobs,
    bool showsGain = false,
  }) {
    final band = graphBands[selectedBand];

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: 12,
      children: [
        PluginSegments(
          labels: [
            for (var number = 1; number <= bandCount; number++)
              tr('plugins-band', {'number': '$number'}),
          ],
          selected: selectedBand,
          onSelected: (index) => setState(() => _selected = index),
        ),
        PluginColumns(
          flex: const [2, 5],
          minWidth: 200,
          children: [
            Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              spacing: 12,
              children: [
                toggle(band.active),
                toggle(band.solo),
                GainMeterBars(
                  meters: meters,
                  band: selectedBand,
                  showsGain: showsGain,
                ),
              ],
            ),
            Wrap(
              alignment: WrapAlignment.center,
              runSpacing: 16,
              children: knobs,
            ),
          ],
        ),
      ],
    );
  }

  Widget buildCrossovers() {
    return PluginSection(
      title: tr('plugins-section-crossovers'),
      child: Wrap(
        runSpacing: 16,
        children: [
          for (final split in splitSpecs.take(bandCount - 1))
            knob(split, format: formatHz, taper: KnobTaper.logarithmic),
        ],
      ),
    );
  }
}
