import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/reverb_decay_graph.dart';
import 'package:karbeat/features/plugins/effects/reverb_decay_spectrum.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/generated/plugins/hall_reverb.dart';
import 'package:karbeat/generated/plugins/room_reverb.dart';
import 'package:karbeat/src/rust/api/plugin.dart';

/// Parameters of a reverb that imitates a space, and the delays of its early
/// reflections in milliseconds, which are those of the engine at size 1.
typedef SpaceReverbSpecs = ({
  String name,
  UiPluginParameter size,
  UiPluginParameter diffusion,
  UiPluginParameter preDelay,
  UiPluginParameter decay,
  UiPluginParameter bass,
  UiPluginParameter crossover,
  UiPluginParameter damping,
  UiPluginParameter modDepth,
  UiPluginParameter modSpeed,
  UiPluginParameter dry,
  UiPluginParameter early,
  UiPluginParameter wet,
  List<double> earlyMs,
});

class DigidawRoomReverb extends SpaceReverbScreen {
  const DigidawRoomReverb({super.key, required super.target});

  @override
  SpaceReverbSpecs get specs => const (
    name: DigidawRoomReverbSpecs.name,
    size: DigidawRoomReverbSpecs.reverbSpaceSize,
    diffusion: DigidawRoomReverbSpecs.reverbSpaceDiffusion,
    preDelay: DigidawRoomReverbSpecs.reverbSpacePreDelay,
    decay: DigidawRoomReverbSpecs.reverbDecayTime,
    bass: DigidawRoomReverbSpecs.reverbDecayBass,
    crossover: DigidawRoomReverbSpecs.reverbDecayCrossover,
    damping: DigidawRoomReverbSpecs.reverbDecayDamping,
    modDepth: DigidawRoomReverbSpecs.reverbModulationDepth,
    modSpeed: DigidawRoomReverbSpecs.reverbModulationSpeed,
    dry: DigidawRoomReverbSpecs.reverbMixDry,
    early: DigidawRoomReverbSpecs.reverbMixEarly,
    wet: DigidawRoomReverbSpecs.reverbMixWet,
    earlyMs: [3.1, 5.3, 7.9, 11.7, 14.9, 19.3, 24.1, 31.7],
  );
}

class DigidawHallReverb extends SpaceReverbScreen {
  const DigidawHallReverb({super.key, required super.target});

  @override
  SpaceReverbSpecs get specs => const (
    name: DigidawHallReverbSpecs.name,
    size: DigidawHallReverbSpecs.reverbSpaceSize,
    diffusion: DigidawHallReverbSpecs.reverbSpaceDiffusion,
    preDelay: DigidawHallReverbSpecs.reverbSpacePreDelay,
    decay: DigidawHallReverbSpecs.reverbDecayTime,
    bass: DigidawHallReverbSpecs.reverbDecayBass,
    crossover: DigidawHallReverbSpecs.reverbDecayCrossover,
    damping: DigidawHallReverbSpecs.reverbDecayDamping,
    modDepth: DigidawHallReverbSpecs.reverbModulationDepth,
    modSpeed: DigidawHallReverbSpecs.reverbModulationSpeed,
    dry: DigidawHallReverbSpecs.reverbMixDry,
    early: DigidawHallReverbSpecs.reverbMixEarly,
    wet: DigidawHallReverbSpecs.reverbMixWet,
    earlyMs: [11.3, 17.9, 23.3, 31.1, 39.7, 48.1, 59.3, 73.9],
  );
}

/// Room and hall reverb: how the space answers a hit over time, and how long
/// each frequency rings, with the controls that shape them.
abstract class SpaceReverbScreen extends AbstractPluginScreen {
  const SpaceReverbScreen({super.key, required super.target});

  SpaceReverbSpecs get specs;

  @override
  ConsumerState<SpaceReverbScreen> createState() => SpaceReverbScreenState();
}

class SpaceReverbScreenState
    extends AbstractPluginScreenState<SpaceReverbScreen>
    with PluginControls<SpaceReverbScreen> {
  static const double _spectrumHeight = 200;

  /// Length of the timeline while the decay is dragged on it, so the scale
  /// does not change under the pointer.
  double? _heldWindowSeconds;

  DecaySpectrumHandle? _spectrumHandle;

  SpaceReverbSpecs get _specs => widget.specs;

  @override
  String get pluginName => _specs.name;

  @override
  Widget buildInterface(BuildContext context) {
    return pluginPage([
      _buildTail(context),
      PluginColumns(
        flex: const [5, 4],
        minWidth: 340,
        children: [
          _buildDecay(context),
          Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: 28,
            children: [_buildSpace(), _buildMix()],
          ),
        ],
      ),
    ]);
  }

  // ==========================================================================
  // GRAPHS
  // ==========================================================================

  Widget _buildTail(BuildContext context) {
    final spec = _specs.decay;
    final startSeconds = valueOf(_specs.preDelay) / 1000;
    final decaySeconds = valueOf(spec);
    final windowSeconds =
        _heldWindowSeconds ?? reverbWindowSeconds(startSeconds + decaySeconds);
    final size = valueOf(_specs.size);

    return PluginSection(
      title: tr('plugins-reverb-tail'),
      child: PluginGraph(
        height: 220,
        semanticLabel: tr('plugins-reverb-tail'),
        painter: ReverbDecayPainter(
          settings: (
            decaySeconds: decaySeconds,
            dry: valueOf(_specs.dry),
            wet: valueOf(_specs.wet),
          ),
          startSeconds: startSeconds,
          reflections: (
            level: valueOf(_specs.early),
            seconds: [for (final ms in _specs.earlyMs) ms * size / 1000],
          ),
          windowSeconds: windowSeconds,
          ink: graphInkOf(context),
        ),
        drag: GraphDrag(
          onStart: (_) {
            beginParameterEdit(spec.id);
            _heldWindowSeconds = windowSeconds;
          },
          onMove: (position, _) =>
              moveTo(spec, position.dx * windowSeconds - startSeconds),
          onEnd: () {
            endParameterEdit(spec.id);
            setState(() => _heldWindowSeconds = null);
          },
        ),
      ),
    );
  }

  Widget _buildDecay(BuildContext context) {
    final dampingHz = valueOf(_specs.damping);
    final DecaySpectrum spectrum = (
      decaySeconds: valueOf(_specs.decay),
      bass: valueOf(_specs.bass),
      crossoverHz: valueOf(_specs.crossover),
      dampingHz: dampingHz >= _specs.damping.max ? null : dampingHz,
    );

    return PluginSection(
      title: tr('plugins-reverb-decay-spectrum'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 16,
        children: [
          PluginGraph(
            height: _spectrumHeight,
            semanticLabel: tr('plugins-reverb-decay-spectrum'),
            painter: DecaySpectrumPainter(
              spectrum: spectrum,
              ink: graphInkOf(context),
            ),
            drag: _spectrumDrag(spectrum),
          ),
          Wrap(
            alignment: WrapAlignment.spaceAround,
            runSpacing: 16,
            children: [
              knob(
                _specs.decay,
                format: (seconds) => formatMs(seconds * 1000),
                taper: KnobTaper.logarithmic,
              ),
              knob(_specs.bass, format: formatMultiple),
              knob(
                _specs.crossover,
                format: formatHz,
                taper: KnobTaper.logarithmic,
              ),
              dampingKnob(_specs.damping),
            ],
          ),
        ],
      ),
    );
  }

  GraphDrag _spectrumDrag(DecaySpectrum spectrum) {
    List<UiPluginParameter> moving() => switch (_spectrumHandle) {
      DecaySpectrumHandle.bass => [_specs.crossover, _specs.bass],
      DecaySpectrumHandle.damping => [_specs.damping],
      null => const [],
    };

    return GraphDrag(
      onStart: (position) {
        _spectrumHandle = DecaySpectrumPainter.nearest(spectrum, position.dx);
        for (final spec in moving()) {
          beginParameterEdit(spec.id);
        }
      },
      onMove: (position, _) {
        final hz = DecaySpectrumPainter.hzAt(position.dx);
        switch (_spectrumHandle) {
          case DecaySpectrumHandle.bass:
            moveTo(_specs.crossover, hz);
            moveTo(
              _specs.bass,
              DecaySpectrumPainter.bassAt(position.dy, _spectrumHeight),
            );
          case DecaySpectrumHandle.damping:
            moveTo(_specs.damping, hz);
          case null:
        }
      },
      onEnd: () {
        for (final spec in moving()) {
          endParameterEdit(spec.id);
        }
        _spectrumHandle = null;
      },
    );
  }

  // ==========================================================================
  // CONTROLS
  // ==========================================================================

  Widget _buildSpace() {
    return Wrap(
      spacing: 28,
      runSpacing: 28,
      children: [
        _knobGroup(_specs.size.group, [
          knob(_specs.size, format: formatPercent),
          knob(_specs.diffusion, format: formatPercent),
          knob(_specs.preDelay, format: formatMs),
        ]),
        _knobGroup(_specs.modDepth.group, [
          knob(_specs.modDepth, format: formatFineMs),
          knob(_specs.modSpeed, format: formatSlowHz),
        ]),
      ],
    );
  }

  Widget _knobGroup(String title, List<Widget> knobs) {
    return IntrinsicWidth(
      child: PluginSection(
        title: title,
        child: Wrap(runSpacing: 16, children: knobs),
      ),
    );
  }

  Widget _buildMix() {
    return PluginSection(
      title: tr('plugins-section-mix'),
      child: Column(
        spacing: 4,
        children: [
          for (final spec in [_specs.dry, _specs.early, _specs.wet])
            fader(spec, format: formatFinePercent),
        ],
      ),
    );
  }
}
