import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/sweep_controls.dart';
import 'package:karbeat/features/plugins/effects/sweep_graphs.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/generated/plugins/chorus.dart';

/// Chorus: the delay of every voice over one sweep.
class DigidawChorus extends AbstractPluginScreen {
  const DigidawChorus({super.key, required super.target});

  @override
  ConsumerState<DigidawChorus> createState() => DigidawChorusState();
}

class DigidawChorusState extends AbstractPluginScreenState<DigidawChorus>
    with PluginControls<DigidawChorus>, SweepControls<DigidawChorus> {
  @override
  String get pluginName => DigidawChorusSpecs.name;

  @override
  Widget buildInterface(BuildContext context) {
    return pluginPage([
      _buildDelays(context),
      PluginColumns(
        flex: const [3, 2, 1],
        minWidth: 200,
        children: [
          sweepSection((
            sync: DigidawChorusSpecs.sync,
            division: DigidawChorusSpecs.division,
            rate: DigidawChorusSpecs.rate,
            depth: DigidawChorusSpecs.depth,
            stereo: DigidawChorusSpecs.stereo,
          )),
          PluginSection(
            title: DigidawChorusSpecs.voices.group,
            child: Wrap(
              runSpacing: 16,
              children: [
                knob(DigidawChorusSpecs.voices, format: formatCount),
                knob(DigidawChorusSpecs.delay, format: formatMs),
              ],
            ),
          ),
          mixSection(DigidawChorusSpecs.mix),
        ],
      ),
    ]);
  }

  Widget _buildDelays(BuildContext context) {
    const delay = DigidawChorusSpecs.delay;
    final title = tr('plugins-chorus-delays');

    return PluginSection(
      title: title,
      child: PluginGraph(
        height: SweepControls.graphHeight,
        semanticLabel: title,
        painter: ChorusPainter(
          settings: (
            delayMs: valueOf(delay),
            depth: valueOf(DigidawChorusSpecs.depth),
            stereo: valueOf(DigidawChorusSpecs.stereo),
            voices: valueOf(DigidawChorusSpecs.voices).round(),
          ),
          phase: sweepPhase,
          ink: graphInkOf(context),
        ),
        drag: GraphDrag(
          onStart: (_) => beginParameterEdit(delay.id),
          onMove: (position, _) =>
              moveTo(delay, (1 - position.dy) * ChorusPainter.longestMs),
          onEnd: () => endParameterEdit(delay.id),
        ),
      ),
    );
  }
}
