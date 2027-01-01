import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/gain_meters.dart';
import 'package:karbeat/features/plugins/effects/limiter_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/telemetry_numbers.dart';
import 'package:karbeat/generated/plugins/limiter.dart';
import 'package:karbeat/src/rust/api/plugins/opaque.dart';

/// Limiter: what it took off over the last seconds, under a ceiling that can
/// be dragged.
class DigidawLimiter extends AbstractPluginScreen {
  const DigidawLimiter({super.key, required super.target});

  @override
  ConsumerState<DigidawLimiter> createState() => DigidawLimiterState();
}

class DigidawLimiterState extends AbstractPluginScreenState<DigidawLimiter>
    with PluginControls<DigidawLimiter> {
  final GainMeters _meters = GainMeters(1);
  final LimiterHistory _history = LimiterHistory();

  @override
  String get pluginName => DigidawLimiterSpecs.name;

  @override
  List<String> getRequestedZeroCopyBuffers() => ['meters'];

  @override
  void onZeroCopyBuffersReceived(Map<String, ZeroCopyHandle> buffers) {
    final numbers = switch (buffers['meters']) {
      final handle? => takeNumbers(handle),
      null => null,
    };
    if (numbers == null || numbers.length < 2) return;
    _meters.receive(numbers);
    _history.add((levelDb: numbers[0], reductionDb: numbers[1]));
  }

  @override
  void dispose() {
    super.dispose();
    _meters.dispose();
    _history.dispose();
  }

  @override
  Widget buildInterface(BuildContext context) => pluginPage([
    _buildLevel(context),
    PluginColumns(
      flex: const [2, 5],
      minWidth: 200,
      children: [
        Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: 12,
          children: [
            GainMeterBars(meters: _meters),
            toggle(DigidawLimiterSpecs.truePeak),
          ],
        ),
        Wrap(
          alignment: WrapAlignment.center,
          runSpacing: 16,
          children: [
            knob(DigidawLimiterSpecs.input, format: formatDb, diameter: 64),
            knob(DigidawLimiterSpecs.ceiling, format: formatDb, diameter: 64),
            knob(
              DigidawLimiterSpecs.release,
              format: formatMs,
              taper: KnobTaper.logarithmic,
              diameter: 64,
            ),
            knob(DigidawLimiterSpecs.lookahead, format: formatMs, diameter: 64),
            knob(DigidawLimiterSpecs.link, format: formatPercent, diameter: 64),
          ],
        ),
      ],
    ),
  ]);

  Widget _buildLevel(BuildContext context) {
    const ceiling = DigidawLimiterSpecs.ceiling;

    return PluginSection(
      title: tr('plugins-section-level'),
      child: PluginGraph(
        height: 260,
        semanticLabel: tr('plugins-section-level'),
        painter: LimiterPainter(
          history: _history,
          ceilingDb: valueOf(ceiling),
          ink: graphInkOf(context),
        ),
        drag: GraphDrag(
          onStart: (_) => beginParameterEdit(ceiling.id),
          onMove: (position, _) =>
              moveTo(ceiling, LimiterPainter.dbAt(position.dy)),
          onEnd: () => endParameterEdit(ceiling.id),
        ),
      ),
    );
  }
}
