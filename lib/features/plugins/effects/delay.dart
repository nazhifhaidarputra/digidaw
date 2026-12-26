import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/delay_echo_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_segments.dart';
import 'package:karbeat/generated/plugins/delay.dart';

/// Delay: a timeline of the echoes a single hit gets, over the beat grid of
/// the project, with the controls that shape it below.
class DigidawDelay extends AbstractPluginScreen {
  const DigidawDelay({super.key, required super.target});

  @override
  ConsumerState<DigidawDelay> createState() => DigidawDelayState();
}

class DigidawDelayState extends AbstractPluginScreenState<DigidawDelay>
    with PluginControls<DigidawDelay> {
  /// Note lengths offered as delay times, in quarter notes.
  static const List<(String, double)> _noteLengths = [
    ('1/2', 2),
    ('1/4', 1),
    ('1/8.', 0.75),
    ('1/8', 0.5),
    ('1/8T', 1 / 3),
    ('1/16', 0.25),
  ];

  /// Length of the timeline while the delay time is dragged on it, so the
  /// scale does not change under the pointer.
  double? _heldWindowMs;

  @override
  String get pluginName => DigidawDelaySpecs.name;

  EchoSettings get _settings => (
    type: DelayType.values[choiceOf(DigidawDelaySpecs.delayType)],
    delayMs: valueOf(DigidawDelaySpecs.delayDelayMs),
    feedback: valueOf(DigidawDelaySpecs.delayFeedback),
    dry: valueOf(DigidawDelaySpecs.delayDryMix),
    wet: valueOf(DigidawDelaySpecs.delayWetMix),
    gain: valueOf(DigidawDelaySpecs.gain),
    tapCount: valueOf(DigidawDelaySpecs.delayTapCount).round(),
    tapDecay: valueOf(DigidawDelaySpecs.delayTapDecay),
  );

  @override
  Widget buildInterface(BuildContext context) {
    final bpm = ref.watch(
      projectProvider.select((state) => state.value?.transport.bpm),
    );
    final beatMs = bpm == null || bpm <= 0 ? null : 60000 / bpm;
    final settings = _settings;

    return pluginPage([
      choice(DigidawDelaySpecs.delayType),
      _buildTimeline(context, settings, beatMs),
      PluginColumns(
        flex: const [5, 3],
        minWidth: 300,
        children: [_buildTime(settings, bpm, beatMs), _buildMix()],
      ),
      _buildTaps(settings),
    ]);
  }

  Widget _buildTimeline(
    BuildContext context,
    EchoSettings settings,
    double? beatMs,
  ) {
    const spec = DigidawDelaySpecs.delayDelayMs;
    final windowMs = _heldWindowMs ?? echoWindowMs(settings.delayMs);

    return PluginSection(
      title: tr('plugins-delay-echoes'),
      hint: settings.type == DelayType.pingPong
          ? tr('plugins-delay-ping-pong-hint')
          : tr('plugins-delay-echoes-hint'),
      child: PluginGraph(
        height: 220,
        semanticLabel: tr('plugins-delay-echoes'),
        painter: EchoPainter(
          settings: settings,
          windowMs: windowMs,
          beatMs: beatMs,
          ink: graphInkOf(context),
        ),
        drag: GraphDrag(
          onStart: (_) {
            beginParameterEdit(spec.id);
            _heldWindowMs = windowMs;
          },
          onMove: (position, _) => moveTo(spec, position.dx * windowMs),
          onEnd: () {
            endParameterEdit(spec.id);
            setState(() => _heldWindowMs = null);
          },
        ),
      ),
    );
  }

  Widget _buildTime(EchoSettings settings, double? bpm, double? beatMs) {
    const spec = DigidawDelaySpecs.delayDelayMs;

    return PluginSection(
      title: spec.group,
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: 12,
        children: [
          knob(
            spec,
            format: formatMs,
            taper: KnobTaper.logarithmic,
            diameter: 76,
          ),
          knob(
            DigidawDelaySpecs.delayFeedback,
            format: formatFinePercent,
            diameter: 76,
          ),
          if (bpm != null && beatMs != null)
            Expanded(child: _buildNoteLengths(settings.delayMs, bpm, beatMs)),
        ],
      ),
    );
  }

  Widget _buildNoteLengths(double delayMs, double bpm, double beatMs) {
    const spec = DigidawDelaySpecs.delayDelayMs;
    double msAt(int index) => _noteLengths[index].$2 * beatMs;
    // The delay time is stored in whole milliseconds.
    final chosen = _noteLengths.indexWhere(
      (length) => (length.$2 * beatMs - delayMs).abs() <= 0.5,
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: 8,
      children: [
        Text(
          tr('plugins-delay-note-lengths', {
            'bpm': bpm.toStringAsFixed(bpm == bpm.roundToDouble() ? 0 : 2),
          }),
          style: TextStyle(
            color: Theme.of(context).colorScheme.onSurfaceVariant,
            fontSize: 12,
          ),
        ),
        PluginSegments(
          labels: [for (final (label, _) in _noteLengths) label],
          selected: chosen < 0 ? null : chosen,
          isEnabled: (index) => msAt(index) <= spec.max,
          onSelected: (index) => setOnce(spec, msAt(index)),
        ),
      ],
    );
  }

  Widget _buildMix() {
    return PluginSection(
      title: tr('plugins-section-mix'),
      child: Column(
        spacing: 4,
        children: [
          fader(DigidawDelaySpecs.delayDryMix, format: formatFinePercent),
          fader(DigidawDelaySpecs.delayWetMix, format: formatFinePercent),
          fader(DigidawDelaySpecs.gain, format: formatPercent),
        ],
      ),
    );
  }

  Widget _buildTaps(EchoSettings settings) {
    return PluginInactive(
      inactive: settings.type != DelayType.multiTap,
      reason: tr('plugins-delay-taps-inactive'),
      child: PluginSection(
        title: DigidawDelaySpecs.delayTapCount.group,
        child: Wrap(
          spacing: 12,
          children: [
            knob(DigidawDelaySpecs.delayTapCount, format: formatCount),
            knob(DigidawDelaySpecs.delayTapDecay, format: formatFinePercent),
          ],
        ),
      ),
    );
  }
}
