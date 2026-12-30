import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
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
import 'package:karbeat/generated/plugins/multiband_compressor.dart';
import 'package:karbeat/src/rust/api/plugin.dart';
import 'package:karbeat/src/rust/api/plugins/opaque.dart';

typedef _BandSpecs = ({
  UiPluginParameter active,
  UiPluginParameter solo,
  UiPluginParameter threshold,
  UiPluginParameter ratio,
  UiPluginParameter knee,
  UiPluginParameter attack,
  UiPluginParameter release,
  UiPluginParameter makeup,
});

UiPluginParameter _specAt(String path) => DigidawMultibandCompressorSpecs
    .allParameters
    .firstWhere((spec) => spec.path == path);

final List<_BandSpecs> _bandSpecs = [
  for (var band = 0; band < DigidawMultibandCompressorSpecs.bands.max; band++)
    (
      active: _specAt('band$band/active'),
      solo: _specAt('band$band/solo'),
      threshold: _specAt('band$band/threshold'),
      ratio: _specAt('band$band/ratio'),
      knee: _specAt('band$band/knee'),
      attack: _specAt('band$band/attack'),
      release: _specAt('band$band/release'),
      makeup: _specAt('band$band/makeup'),
    ),
];

const List<UiPluginParameter> _splitSpecs = [
  DigidawMultibandCompressorSpecs.crossover0Freq,
  DigidawMultibandCompressorSpecs.crossover1Freq,
  DigidawMultibandCompressorSpecs.crossover2Freq,
  DigidawMultibandCompressorSpecs.crossover3Freq,
  DigidawMultibandCompressorSpecs.crossover4Freq,
];

/// Multiband compressor: all bands on one graph, and the controls of the band
/// that is selected.
class DigidawMultibandCompressor extends AbstractPluginScreen {
  const DigidawMultibandCompressor({super.key, required super.target});

  @override
  ConsumerState<DigidawMultibandCompressor> createState() =>
      DigidawMultibandCompressorState();
}

class DigidawMultibandCompressorState
    extends AbstractPluginScreenState<DigidawMultibandCompressor>
    with PluginControls<DigidawMultibandCompressor> {
  static const UiPluginParameter _count = DigidawMultibandCompressorSpecs.bands;

  final GainMeters _meters = GainMeters(_bandSpecs.length);
  int _selected = 0;
  MultibandHandle? _dragged;

  @override
  String get pluginName => DigidawMultibandCompressorSpecs.name;

  @override
  List<String> getRequestedZeroCopyBuffers() => ['meters'];

  @override
  void onZeroCopyBuffersReceived(Map<String, ZeroCopyHandle> buffers) {
    final numbers = switch (buffers['meters']) {
      final handle? => takeNumbers(handle),
      null => null,
    };
    if (numbers != null) _meters.receive(numbers);
  }

  @override
  void dispose() {
    super.dispose();
    _meters.dispose();
  }

  int get _bandCount => valueOf(_count).round();

  List<double> get _splits =>
      orderedSplits(_splitSpecs.take(_bandCount - 1).map(valueOf));

  @override
  Widget buildInterface(BuildContext context) {
    final selected = _selected.clamp(0, _bandCount - 1);

    return pluginPage([
      _buildBands(context, selected),
      _buildSelectedBand(selected),
      PluginColumns(
        minWidth: 280,
        children: [_buildCrossovers(), _buildOutput()],
      ),
    ]);
  }

  Widget _buildBands(BuildContext context, int selected) {
    final bands = _bandSpecs.take(_bandCount);
    final anySolo = bands.any((band) => flagOf(band.solo));

    return PluginSection(
      title: tr('plugins-section-bands'),
      trailing: Semantics(
        container: true,
        label: _count.name,
        child: PluginSegments(
          labels: [
            for (var bands = _count.min; bands <= _count.max; bands++)
              formatCount(bands),
          ],
          selected: (_bandCount - _count.min).round(),
          onSelected: (index) => setOnce(_count, _count.min + index),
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
                isActive: flagOf(band.active),
                isHeard: flagOf(band.solo) || !anySolo,
              ),
          ],
          selected: selected,
          meters: _meters,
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

  UiPluginParameter _specOf(MultibandHandle handle) => handle.isSplit
      ? _splitSpecs[handle.index]
      : _bandSpecs[handle.index].threshold;

  void _startDrag(Offset position) {
    final handle = MultibandPainter.handleAt(_splits, position);

    setState(() {
      _dragged = handle;
      if (!handle.isSplit) _selected = handle.index;
    });
    beginParameterEdit(_specOf(handle).id);
  }

  void _moveDrag(Offset position, Offset _) {
    final handle = _dragged;
    if (handle == null) return;

    if (!handle.isSplit) {
      moveTo(_specOf(handle), MultibandPainter.dbAt(position.dy));
      return;
    }

    // A split stays between its neighbours.
    final splits = _splits;
    final index = handle.index;
    final lowest = index > 0 ? splits[index - 1] : _specOf(handle).min;
    final highest = index + 1 < splits.length
        ? splits[index + 1]
        : _specOf(handle).max;
    moveTo(
      _specOf(handle),
      MultibandPainter.hzAt(position.dx).clamp(lowest, highest),
    );
  }

  void _endDrag() {
    final handle = _dragged;
    if (handle != null) endParameterEdit(_specOf(handle).id);
    _dragged = null;
  }

  // ==========================================================================
  // CONTROLS
  // ==========================================================================

  Widget _buildSelectedBand(int selected) {
    final band = _bandSpecs[selected];

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: 12,
      children: [
        PluginSegments(
          labels: [
            for (var number = 1; number <= _bandCount; number++)
              tr('plugins-band', {'number': '$number'}),
          ],
          selected: selected,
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
                GainMeterBars(meters: _meters, band: selected),
              ],
            ),
            Wrap(
              alignment: WrapAlignment.center,
              runSpacing: 16,
              children: [
                knob(band.threshold, format: formatDb),
                knob(
                  band.ratio,
                  format: formatRatio,
                  taper: KnobTaper.logarithmic,
                ),
                knob(band.knee, format: formatDbSpan),
                knob(
                  band.attack,
                  format: formatMs,
                  taper: KnobTaper.logarithmic,
                ),
                knob(
                  band.release,
                  format: formatMs,
                  taper: KnobTaper.logarithmic,
                ),
                knob(band.makeup, format: formatDb),
              ],
            ),
          ],
        ),
      ],
    );
  }

  Widget _buildCrossovers() {
    return PluginSection(
      title: tr('plugins-section-crossovers'),
      child: Wrap(
        runSpacing: 16,
        children: [
          for (final split in _splitSpecs.take(_bandCount - 1))
            knob(split, format: formatHz, taper: KnobTaper.logarithmic),
        ],
      ),
    );
  }

  Widget _buildOutput() {
    return PluginSection(
      title: tr('plugins-section-output'),
      child: Wrap(
        runSpacing: 16,
        children: [
          knob(DigidawMultibandCompressorSpecs.lookahead, format: formatMs),
          knob(DigidawMultibandCompressorSpecs.wetMix, format: formatPercent),
          knob(DigidawMultibandCompressorSpecs.dryMix, format: formatPercent),
        ],
      ),
    );
  }
}
