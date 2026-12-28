import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/reverb_decay_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/generated/plugins/schroeder_reverb.dart';

/// Schroeder reverb: how the tail of a hit dies away, with the decay time,
/// the damping, and the mix below.
class DigidawSchroederReverb extends AbstractPluginScreen {
  const DigidawSchroederReverb({super.key, required super.target});

  @override
  ConsumerState<DigidawSchroederReverb> createState() =>
      DigidawSchroederReverbState();
}

class DigidawSchroederReverbState
    extends AbstractPluginScreenState<DigidawSchroederReverb>
    with PluginControls<DigidawSchroederReverb> {
  /// Length of the timeline while the decay is dragged on it, so the scale
  /// does not change under the pointer.
  double? _heldWindowSeconds;

  @override
  String get pluginName => DigidawSchroederReverbSpecs.name;

  @override
  Widget buildInterface(BuildContext context) {
    return pluginPage([
      _buildTail(context),
      PluginColumns(
        flex: const [2, 5],
        minWidth: 300,
        children: [_buildDecay(), _buildMix()],
      ),
    ]);
  }

  Widget _buildTail(BuildContext context) {
    const spec = DigidawSchroederReverbSpecs.reverbDecay;
    final settings = (
      decaySeconds: valueOf(spec),
      dry: valueOf(DigidawSchroederReverbSpecs.reverbDryMix),
      wet: valueOf(DigidawSchroederReverbSpecs.reverbWetMix),
    );
    final windowSeconds =
        _heldWindowSeconds ?? reverbWindowSeconds(settings.decaySeconds);

    return PluginSection(
      title: tr('plugins-reverb-tail'),
      child: PluginGraph(
        height: 220,
        semanticLabel: tr('plugins-reverb-tail'),
        painter: ReverbDecayPainter(
          settings: settings,
          windowSeconds: windowSeconds,
          ink: graphInkOf(context),
        ),
        drag: GraphDrag(
          onStart: (_) {
            beginParameterEdit(spec.id);
            _heldWindowSeconds = windowSeconds;
          },
          onMove: (position, _) => moveTo(spec, position.dx * windowSeconds),
          onEnd: () {
            endParameterEdit(spec.id);
            setState(() => _heldWindowSeconds = null);
          },
        ),
      ),
    );
  }

  Widget _buildDecay() {
    return PluginSection(
      title: DigidawSchroederReverbSpecs.reverbDecay.group,
      child: Wrap(
        spacing: 12,
        runSpacing: 16,
        children: [
          knob(
            DigidawSchroederReverbSpecs.reverbDecay,
            format: (seconds) => formatMs(seconds * 1000),
            taper: KnobTaper.logarithmic,
            diameter: 76,
          ),
          dampingKnob(DigidawSchroederReverbSpecs.reverbDamping, diameter: 76),
        ],
      ),
    );
  }

  Widget _buildMix() {
    return PluginSection(
      title: tr('plugins-section-mix'),
      child: Column(
        spacing: 4,
        children: [
          fader(
            DigidawSchroederReverbSpecs.reverbDryMix,
            format: formatFinePercent,
          ),
          fader(
            DigidawSchroederReverbSpecs.reverbWetMix,
            format: formatFinePercent,
          ),
        ],
      ),
    );
  }
}
