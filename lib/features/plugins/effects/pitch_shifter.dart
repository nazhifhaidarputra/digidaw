import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/formatter.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/pitch_ruler.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/generated/plugins/pitch_shifter.dart';

/// Pitch shifter: the shift as a large readout over a two-octave ruler, with
/// buttons for the common steps.
class DigidawPitchShifter extends AbstractPluginScreen {
  const DigidawPitchShifter({super.key, required super.target});

  @override
  ConsumerState<DigidawPitchShifter> createState() =>
      DigidawPitchShifterState();
}

class DigidawPitchShifterState
    extends AbstractPluginScreenState<DigidawPitchShifter>
    with PluginControls<DigidawPitchShifter> {
  static const _cents = PitchShifterSpecs.enginePitchCents;

  /// Semitones the step buttons add.
  static const List<int> _steps = [-12, -1, 1, 12];

  @override
  String get pluginName => PitchShifterSpecs.name;

  @override
  Widget buildInterface(BuildContext context) {
    final cents = valueOf(_cents);

    return pluginPage(maxWidth: 760, [
      _buildReadout(context, cents),
      _buildRuler(context, cents),
      Wrap(
        alignment: WrapAlignment.center,
        crossAxisAlignment: WrapCrossAlignment.center,
        spacing: 32,
        runSpacing: 24,
        children: [
          knob(_cents, format: formatCents, diameter: 68),
          SizedBox(width: 300, child: _buildFormants(context)),
        ],
      ),
    ]);
  }

  Widget _buildReadout(BuildContext context, double cents) {
    final colors = Theme.of(context).colorScheme;
    final semitones = (cents / 100).round();
    final fine = cents - semitones * 100;
    final note = numToMidiKey(60 + semitones);
    const tabular = [FontFeature.tabularFigures()];

    return Column(
      spacing: 4,
      children: [
        Wrap(
          crossAxisAlignment: WrapCrossAlignment.end,
          spacing: 14,
          children: [
            Text(
              formatWholeSemitones(semitones),
              style: TextStyle(
                color: colors.onSurface,
                fontSize: 52,
                height: 1.1,
                fontWeight: FontWeight.w600,
                letterSpacing: -1,
                fontFeatures: tabular,
              ),
            ),
            Padding(
              padding: const EdgeInsets.only(bottom: 8),
              child: Text(
                formatCents(fine),
                style: TextStyle(
                  color: colors.onSurfaceVariant,
                  fontSize: 22,
                  fontFeatures: tabular,
                ),
              ),
            ),
          ],
        ),
        Text(
          tr('plugins-pitch-example', {
            'note': fine == 0 ? note : '$note ${formatCents(fine)}',
          }),
          style: TextStyle(color: colors.onSurfaceVariant, fontSize: 13),
        ),
      ],
    );
  }

  Widget _buildRuler(BuildContext context, double cents) {
    final span = _cents.max - _cents.min;

    void follow(Offset position) {
      final raw = PitchRulerPainter.valueAt(position.dx) * span + _cents.min;
      final isFine = HardwareKeyboard.instance.isShiftPressed;
      moveTo(_cents, isFine ? raw : (raw / 100).round() * 100);
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: 12,
      children: [
        PluginGraph(
          height: 104,
          semanticLabel: '${_cents.name}: ${formatCents(cents)}',
          painter: PitchRulerPainter(
            cents: cents,
            minCents: _cents.min,
            maxCents: _cents.max,
            ink: graphInkOf(context),
          ),
          drag: GraphDrag(
            onStart: (position) {
              beginParameterEdit(_cents.id);
              follow(position);
            },
            onMove: (position, _) => follow(position),
            onEnd: () => endParameterEdit(_cents.id),
          ),
        ),
        Text(
          tr('plugins-pitch-hint'),
          textAlign: TextAlign.center,
          style: TextStyle(
            color: Theme.of(context).colorScheme.onSurfaceVariant,
            fontSize: 12,
          ),
        ),
        _buildSteps(cents),
      ],
    );
  }

  Widget _buildSteps(double cents) {
    final buttons = [
      for (final step in _steps)
        OutlinedButton(
          onPressed: _canStep(cents, step)
              ? () => setOnce(_cents, cents + step * 100)
              : null,
          child: Text(formatWholeSemitones(step)),
        ),
    ];

    return Wrap(
      alignment: WrapAlignment.center,
      spacing: 8,
      runSpacing: 8,
      children: [
        ...buttons.take(2),
        TextButton(
          onPressed: cents == 0 ? null : () => setOnce(_cents, 0),
          child: Text(tr('plugins-pitch-reset')),
        ),
        ...buttons.skip(2),
      ],
    );
  }

  bool _canStep(double cents, int semitones) {
    final next = cents + semitones * 100;
    return next >= _cents.min && next <= _cents.max;
  }

  Widget _buildFormants(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        toggle(PitchShifterSpecs.enginePreserveFormants),
        Text(
          tr('plugins-pitch-formants-hint'),
          style: TextStyle(
            color: Theme.of(context).colorScheme.onSurfaceVariant,
            fontSize: 12,
          ),
        ),
      ],
    );
  }
}
