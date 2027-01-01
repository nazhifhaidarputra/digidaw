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
import 'package:karbeat/generated/plugins/flanger.dart';

/// Flanger: the row of notches that the moving delay cuts.
class DigidawFlanger extends AbstractPluginScreen {
  const DigidawFlanger({super.key, required super.target});

  @override
  ConsumerState<DigidawFlanger> createState() => DigidawFlangerState();
}

class DigidawFlangerState extends AbstractPluginScreenState<DigidawFlanger>
    with PluginControls<DigidawFlanger>, SweepControls<DigidawFlanger> {
  @override
  String get pluginName => DigidawFlangerSpecs.name;

  FlangerSettings get _settings => (
    delayMs: valueOf(DigidawFlangerSpecs.delay),
    depth: valueOf(DigidawFlangerSpecs.depth),
    feedback: valueOf(DigidawFlangerSpecs.feedback),
    stereo: valueOf(DigidawFlangerSpecs.stereo),
    mix: valueOf(DigidawFlangerSpecs.mix),
  );

  @override
  Widget buildInterface(BuildContext context) {
    return pluginPage([
      sweptResponse(
        FlangerResponsePainter(
          settings: _settings,
          phase: sweepPhase,
          ink: graphInkOf(context),
        ),
        spec: DigidawFlangerSpecs.delay,
        valueAt: FlangerResponsePainter.delayMsAt,
      ),
      PluginColumns(
        flex: const [3, 2, 1],
        minWidth: 200,
        children: [
          sweepSection((
            sync: DigidawFlangerSpecs.sync,
            division: DigidawFlangerSpecs.division,
            rate: DigidawFlangerSpecs.rate,
            depth: DigidawFlangerSpecs.depth,
            stereo: DigidawFlangerSpecs.stereo,
          )),
          PluginSection(
            title: DigidawFlangerSpecs.delay.group,
            child: Wrap(
              runSpacing: 16,
              children: [
                knob(
                  DigidawFlangerSpecs.delay,
                  format: formatFineMs,
                  taper: KnobTaper.logarithmic,
                ),
                knob(DigidawFlangerSpecs.feedback, format: formatPercent),
              ],
            ),
          ),
          mixSection(DigidawFlangerSpecs.mix),
        ],
      ),
    ]);
  }
}
