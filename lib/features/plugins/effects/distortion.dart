import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/shaper_controls.dart';
import 'package:karbeat/features/plugins/effects/transfer_curve.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/generated/plugins/distortion.dart';

/// Distortion: the curve of the chosen type with its drive and bias, and the
/// part of it that the sound reaches.
class DigidawDistortion extends AbstractPluginScreen {
  const DigidawDistortion({super.key, required super.target});

  @override
  ConsumerState<DigidawDistortion> createState() => DigidawDistortionState();
}

class DigidawDistortionState
    extends AbstractPluginScreenState<DigidawDistortion>
    with PluginControls<DigidawDistortion>, ShaperControls<DigidawDistortion> {
  /// Where a drag on the curve is, before it is rounded to steps.
  double _drive = 0;
  double _bias = 0;

  @override
  String get pluginName => DigidawDistortionSpecs.name;

  @override
  ShaperSpecs get shaper => (
    drive: DigidawDistortionSpecs.drive,
    bias: DigidawDistortionSpecs.bias,
    filterPosition: DigidawDistortionSpecs.filterPosition,
    filterType: DigidawDistortionSpecs.filterType,
    cutoff: DigidawDistortionSpecs.filterCutoff,
    resonance: DigidawDistortionSpecs.filterResonance,
    output: DigidawDistortionSpecs.output,
    mix: DigidawDistortionSpecs.mix,
    oversampling: DigidawDistortionSpecs.oversampling,
  );

  @override
  Widget buildInterface(BuildContext context) {
    return pluginPage([
      choice(
        DigidawDistortionSpecs.type,
        glyph: (index, color) =>
            TransferGlyph(shape: TransferShape.values[index], color: color),
      ),
      PluginColumns(
        flex: const [3, 2],
        minWidth: 280,
        children: [
          Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: 28,
            children: [_buildCurve(context), outputSection()],
          ),
          Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: 28,
            children: [driveSection(), filterSection()],
          ),
        ],
      ),
    ]);
  }

  Widget _buildCurve(BuildContext context) {
    final title = tr('plugins-transfer-curve');
    final shape = TransferShape.values[choiceOf(DigidawDistortionSpecs.type)];
    final drive = driveFactor;
    final bias = valueOf(shaper.bias);

    return PluginSection(
      title: title,
      child: PluginGraph(
        height: 380,
        semanticLabel: title,
        painter: TransferCurvePainter(
          curve: (input) => shape.at(input * drive + bias),
          curveKey: (shape, drive, bias),
          input: inputRange,
          ink: graphInkOf(context),
        ),
        drag: _drag(),
      ),
    );
  }

  /// Dragging up adds drive, and dragging sideways moves the curve.
  GraphDrag _drag() {
    final specs = [shaper.drive, shaper.bias];

    return GraphDrag(
      onStart: (_) {
        _drive = valueOf(shaper.drive);
        _bias = valueOf(shaper.bias);
        for (final spec in specs) {
          beginParameterEdit(spec.id);
        }
      },
      onMove: (_, delta) {
        _drive -= delta.dy * shaper.drive.max;
        _bias -= delta.dx * 2;
        moveTo(shaper.drive, _drive);
        moveTo(shaper.bias, _bias);
      },
      onEnd: () {
        for (final spec in specs) {
          endParameterEdit(spec.id);
        }
      },
    );
  }
}
