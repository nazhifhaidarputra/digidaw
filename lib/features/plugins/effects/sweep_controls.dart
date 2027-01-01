import 'package:flutter/material.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/sweep_graphs.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/telemetry_numbers.dart';
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;
import 'package:karbeat/src/rust/api/plugins/opaque.dart';

/// Parameters of the movement that the chorus, flanger, and phaser share.
typedef SweepSpecs = ({
  plugin_api.UiPluginParameter sync,
  plugin_api.UiPluginParameter division,
  plugin_api.UiPluginParameter rate,
  plugin_api.UiPluginParameter depth,
  plugin_api.UiPluginParameter stereo,
});

/// The moving part of the chorus, flanger, and phaser screens.
mixin SweepControls<T extends AbstractPluginScreen> on PluginControls<T> {
  static const double graphHeight = 260;

  /// Place in the sweep that the engine is at, in turns.
  final ValueNotifier<double> sweepPhase = ValueNotifier(0);

  @override
  List<String> getRequestedZeroCopyBuffers() => ['sweep'];

  @override
  void onZeroCopyBuffersReceived(Map<String, ZeroCopyHandle> buffers) {
    final numbers = switch (buffers['sweep']) {
      final handle? => takeNumbers(handle),
      null => null,
    };
    if (numbers != null && numbers.isNotEmpty) sweepPhase.value = numbers.first;
  }

  @override
  void dispose() {
    super.dispose();
    sweepPhase.dispose();
  }

  /// Graph of the notches. Dragging it sideways moves [spec] to what [valueAt]
  /// returns for the frequency under the pointer.
  Widget sweptResponse(
    SweptResponsePainter painter, {
    required plugin_api.UiPluginParameter spec,
    required double Function(double hz) valueAt,
  }) {
    final title = tr('plugins-frequency-response');

    return PluginSection(
      title: title,
      child: PluginGraph(
        height: graphHeight,
        semanticLabel: title,
        painter: painter,
        drag: GraphDrag(
          onStart: (_) => beginParameterEdit(spec.id),
          onMove: (position, _) =>
              moveTo(spec, valueAt(SweptResponsePainter.hzAt(position.dx))),
          onEnd: () => endParameterEdit(spec.id),
        ),
      ),
    );
  }

  Widget sweepSection(SweepSpecs specs) {
    final synced = flagOf(specs.sync);

    return PluginSection(
      title: specs.rate.group,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 16,
        children: [
          Align(
            alignment: Alignment.centerLeft,
            child: SizedBox(width: 200, child: toggle(specs.sync)),
          ),
          Wrap(
            runSpacing: 16,
            children: [
              if (synced)
                SizedBox(
                  height: 88,
                  child: Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 8),
                    child: choiceMenu(specs.division, width: 112),
                  ),
                )
              else
                knob(
                  specs.rate,
                  format: formatSlowHz,
                  taper: KnobTaper.logarithmic,
                ),
              knob(specs.depth, format: formatPercent),
              // The engine moves the channels up to half a turn apart.
              knob(specs.stereo, format: (spread) => formatPhase(0.5 * spread)),
            ],
          ),
        ],
      ),
    );
  }

  Widget mixSection(plugin_api.UiPluginParameter mix) => PluginSection(
    title: tr('plugins-section-output'),
    child: Align(
      alignment: Alignment.centerLeft,
      child: knob(mix, format: formatPercent),
    ),
  );
}
