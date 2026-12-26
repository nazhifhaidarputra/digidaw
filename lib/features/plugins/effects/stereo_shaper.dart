import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/stereo_field.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/generated/plugins/stereo_shaper.dart';

/// Stereo Shaper: a view of the stereo field that can be turned and widened
/// by dragging, beside the stages of the signal path.
class DigidawStereoShaper extends AbstractPluginScreen {
  const DigidawStereoShaper({super.key, required super.target});

  @override
  ConsumerState<DigidawStereoShaper> createState() =>
      DigidawStereoShaperState();
}

class DigidawStereoShaperState
    extends AbstractPluginScreenState<DigidawStereoShaper>
    with PluginControls<DigidawStereoShaper> {
  /// Width and rotation of the drag in progress, before rounding to steps.
  double _dragWidth = 0;
  double _dragRotation = 0;

  @override
  String get pluginName => DigidawStereoShaperSpecs.name;

  StereoSettings get _settings => (
    source: StereoSource.values[choiceOf(DigidawStereoShaperSpecs.source)],
    invertLeft: flagOf(DigidawStereoShaperSpecs.invertLeft),
    invertRight: flagOf(DigidawStereoShaperSpecs.invertRight),
    width: valueOf(DigidawStereoShaperSpecs.width),
    midDb: valueOf(DigidawStereoShaperSpecs.midDb),
    sideDb: valueOf(DigidawStereoShaperSpecs.sideDb),
    rotation: valueOf(DigidawStereoShaperSpecs.rotation),
    balance: valueOf(DigidawStereoShaperSpecs.balance),
    outputDb: valueOf(DigidawStereoShaperSpecs.outputDb),
  );

  @override
  Widget buildInterface(BuildContext context) {
    return pluginPage([
      PluginColumns(
        flex: const [4, 5],
        minWidth: 320,
        children: [
          _buildField(context),
          Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: 28,
            children: [_buildInput(), _buildImage(), _buildOutput()],
          ),
        ],
      ),
      PluginColumns(
        minWidth: 320,
        children: [_buildBass(context), _buildSpace(context)],
      ),
    ]);
  }

  Widget _buildField(BuildContext context) {
    const width = DigidawStereoShaperSpecs.width;
    const rotation = DigidawStereoShaperSpecs.rotation;

    return PluginSection(
      title: tr('plugins-section-stereo-field'),
      hint: tr('plugins-stereo-field-hint'),
      child: PluginGraph(
        height: 340,
        semanticLabel: tr('plugins-section-stereo-field'),
        painter: StereoFieldPainter(
          settings: _settings,
          ink: graphInkOf(context),
        ),
        drag: GraphDrag(
          onStart: (_) {
            _dragWidth = valueOf(width);
            _dragRotation = valueOf(rotation);
            beginParameterEdit(width.id);
            beginParameterEdit(rotation.id);
          },
          onMove: (_, delta) {
            _dragWidth = (_dragWidth - delta.dy * (width.max - width.min))
                .clamp(width.min, width.max);
            _dragRotation =
                (_dragRotation + delta.dx * (rotation.max - rotation.min))
                    .clamp(rotation.min, rotation.max);
            moveTo(width, _dragWidth);
            moveTo(rotation, _dragRotation);
          },
          onEnd: () {
            endParameterEdit(width.id);
            endParameterEdit(rotation.id);
          },
        ),
      ),
    );
  }

  Widget _buildInput() {
    return PluginSection(
      title: DigidawStereoShaperSpecs.source.group,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: 8,
        children: [
          choice(DigidawStereoShaperSpecs.source),
          Wrap(
            spacing: 28,
            children: [
              SizedBox(
                width: 150,
                child: toggle(DigidawStereoShaperSpecs.invertLeft),
              ),
              SizedBox(
                width: 150,
                child: toggle(DigidawStereoShaperSpecs.invertRight),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildImage() {
    return PluginSection(
      title: DigidawStereoShaperSpecs.width.group,
      child: Wrap(
        runSpacing: 16,
        children: [
          knob(DigidawStereoShaperSpecs.width, format: formatPercent),
          knob(DigidawStereoShaperSpecs.midDb, format: formatDb),
          knob(DigidawStereoShaperSpecs.sideDb, format: formatDb),
          knob(DigidawStereoShaperSpecs.rotation, format: formatDegrees),
        ],
      ),
    );
  }

  Widget _buildOutput() {
    return PluginSection(
      title: DigidawStereoShaperSpecs.balance.group,
      child: Wrap(
        runSpacing: 16,
        children: [
          knob(DigidawStereoShaperSpecs.balance, format: formatBalance),
          knob(DigidawStereoShaperSpecs.outputDb, format: formatDb),
        ],
      ),
    );
  }

  Widget _buildBass(BuildContext context) {
    const spec = DigidawStereoShaperSpecs.bassMonoHz;

    return PluginSection(
      title: DigidawStereoShaperSpecs.bassMono.name,
      trailing: headerSwitch(DigidawStereoShaperSpecs.bassMono),
      child: Row(
        spacing: 12,
        children: [
          Expanded(
            child: PluginGraph(
              height: 112,
              semanticLabel: '${spec.name}: ${formatHz(valueOf(spec))}',
              painter: MonoBassPainter(
                isOn: flagOf(DigidawStereoShaperSpecs.bassMono),
                monoBelowHz: valueOf(spec),
                ink: graphInkOf(context),
              ),
              drag: GraphDrag(
                onStart: (_) => beginParameterEdit(spec.id),
                onMove: (position, _) =>
                    moveTo(spec, MonoBassPainter.hzAt(position.dx)),
                onEnd: () => endParameterEdit(spec.id),
              ),
            ),
          ),
          knob(spec, format: formatHz, taper: KnobTaper.logarithmic),
        ],
      ),
    );
  }

  Widget _buildSpace(BuildContext context) {
    const spec = DigidawStereoShaperSpecs.haasMs;

    return PluginSection(
      title: spec.group,
      child: Row(
        spacing: 12,
        children: [
          Expanded(
            child: PluginGraph(
              height: 112,
              semanticLabel: '${spec.name}: ${formatMs(valueOf(spec))}',
              painter: HaasPainter(
                haasMs: valueOf(spec),
                maxMs: spec.max,
                ink: graphInkOf(context),
              ),
            ),
          ),
          knob(spec, format: formatHaas),
        ],
      ),
    );
  }
}
