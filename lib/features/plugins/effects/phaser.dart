import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/sweep_controls.dart';
import 'package:karbeat/features/plugins/effects/sweep_graphs.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/generated/plugins/phaser.dart';

/// Phaser: the few notches that its stages cut, one for every two.
class DigidawPhaser extends AbstractPluginScreen {
  const DigidawPhaser({super.key, required super.target});

  @override
  ConsumerState<DigidawPhaser> createState() => DigidawPhaserState();
}

class DigidawPhaserState extends AbstractPluginScreenState<DigidawPhaser>
    with PluginControls<DigidawPhaser>, SweepControls<DigidawPhaser> {
  @override
  String get pluginName => DigidawPhaserSpecs.name;

  PhaserSettings get _settings => (
    // Automation can land on an odd number, which the engine rounds down.
    stages: valueOf(DigidawPhaserSpecs.stages).round() ~/ 2 * 2,
    centreHz: valueOf(DigidawPhaserSpecs.centre),
    depth: valueOf(DigidawPhaserSpecs.depth),
    feedback: valueOf(DigidawPhaserSpecs.feedback),
    stereo: valueOf(DigidawPhaserSpecs.stereo),
    mix: valueOf(DigidawPhaserSpecs.mix),
  );

  @override
  Widget buildInterface(BuildContext context) {
    return pluginPage([
      sweptResponse(
        PhaserResponsePainter(
          settings: _settings,
          phase: sweepPhase,
          ink: graphInkOf(context),
        ),
        spec: DigidawPhaserSpecs.centre,
        valueAt: (hz) => hz,
      ),
      PluginColumns(
        flex: const [3, 3, 1],
        minWidth: 200,
        children: [
          sweepSection((
            sync: DigidawPhaserSpecs.sync,
            division: DigidawPhaserSpecs.division,
            rate: DigidawPhaserSpecs.rate,
            depth: DigidawPhaserSpecs.depth,
            stereo: DigidawPhaserSpecs.stereo,
          )),
          PluginSection(
            title: DigidawPhaserSpecs.stages.group,
            child: Wrap(
              runSpacing: 16,
              children: [
                knob(DigidawPhaserSpecs.stages, format: formatCount),
                knob(
                  DigidawPhaserSpecs.centre,
                  format: formatHz,
                  taper: KnobTaper.logarithmic,
                ),
                knob(DigidawPhaserSpecs.feedback, format: formatPercent),
              ],
            ),
          ),
          mixSection(DigidawPhaserSpecs.mix),
        ],
      ),
    ]);
  }
}
