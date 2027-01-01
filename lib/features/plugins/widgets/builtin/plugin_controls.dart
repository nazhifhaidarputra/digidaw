import 'package:flutter/material.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/input/intents/workspace/action_history_intent.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/core/widgets/fine_grained_input.dart';
import 'package:karbeat/core/widgets/plugin_parameter_widget.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/widgets/builtin/envelope_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/history_buttons.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_menu.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_preset_bar.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_segments.dart';
import 'package:karbeat/features/plugins/widgets/builtin/preview_keyboard.dart';
import 'package:karbeat/features/plugins/widgets/builtin/waveform_shape.dart';
import 'package:karbeat/features/source/services/audio_waveform_services.dart';
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;

/// Parameters of an attack, decay, sustain and release envelope.
typedef EnvelopeSpecs = ({
  plugin_api.UiPluginParameter attack,
  plugin_api.UiPluginParameter decay,
  plugin_api.UiPluginParameter sustain,
  plugin_api.UiPluginParameter release,
});

/// Parameter access and controls shared by the screens of the built-in
/// plugins. A screen lays them out in [buildInterface]; loading and errors
/// look as on the generated screen.
mixin PluginControls<T extends AbstractPluginScreen>
    on AbstractPluginScreenState<T> {
  EnvelopeHandle? _envelopeHandle;

  /// Counts how often all settings were replaced.
  int _replacements = 0;

  /// The loaded state of the plugin's interface.
  @protected
  Widget buildInterface(BuildContext context);

  @override
  Widget buildPluginBody(BuildContext context) {
    if (isLoading || errorMessage != null) {
      return buildDynamicPluginBody(context);
    }
    return buildInterface(context);
  }

  @override
  List<Widget> buildTitleActions(BuildContext context) => [
    PluginPresetBar(
      target: widget.target,
      revision: _replacements,
      replace: replaceSettings,
    ),
    HistoryButtons(onUndo: undoEdit, onRedo: redoEdit),
  ];

  @override
  Widget build(BuildContext context) => Actions(
    actions: {
      UndoIntent: CallbackAction<UndoIntent>(onInvoke: (_) => undoEdit()),
      RedoIntent: CallbackAction<RedoIntent>(onInvoke: (_) => redoEdit()),
    },
    child: Focus(autofocus: true, child: super.build(context)),
  );

  // ==========================================================================
  // ALL SETTINGS
  // ==========================================================================

  /// Runs [change], which replaces all settings of the plugin, and refreshes
  /// the screen. Returns whether it worked; a failure is reported.
  Future<bool> replaceSettings(Future<void> Function() change) async {
    final result = await attemptAsync(change);
    if (!mounted) return false;
    if (result case Error(:final error)) {
      ref
          .read(notificationProvider.notifier)
          .error(error, title: tr('plugins-preset-load-failed'));
      return false;
    }
    await _refresh();
    return true;
  }

  Future<void> undoEdit() =>
      _stepHistory(ref.read(projectProvider.notifier).undoLastAction);

  Future<void> redoEdit() =>
      _stepHistory(ref.read(projectProvider.notifier).redoLastAction);

  Future<void> _stepHistory(Future<Result<void>> Function() step) async {
    await step();
    if (mounted) await _refresh();
  }

  Future<void> _refresh() async {
    // A preset can bring audio, and undo takes it away again.
    ref.invalidate(audioSourcesProvider);
    setState(() => _replacements++);
    await onSettingsReplaced();
  }

  /// Loads what the screen shows besides the parameters, which follow the
  /// engine by themselves.
  @protected
  Future<void> onSettingsReplaced() async {}

  // ==========================================================================
  // PARAMETER ACCESS
  // ==========================================================================

  /// The parameter of [spec] with its current value.
  plugin_api.UiPluginParameter live(plugin_api.UiPluginParameter spec) =>
      parameterOf(spec.id) ?? spec;

  double valueOf(plugin_api.UiPluginParameter spec) => live(spec).value;

  bool flagOf(plugin_api.UiPluginParameter spec) => valueOf(spec) >= 0.5;

  int choiceOf(plugin_api.UiPluginParameter spec) =>
      valueOf(spec).round().clamp(0, spec.choices.length - 1);

  /// Sets [spec] to [value], rounded to its step and kept in its range.
  /// Wrap repeated calls in [beginParameterEdit] and [endParameterEdit].
  void moveTo(plugin_api.UiPluginParameter spec, double value) {
    final stepped = spec.step > 0
        ? (value / spec.step).round() * spec.step
        : value;
    final next = stepped.clamp(spec.min, spec.max);
    if (next != valueOf(spec)) setParameter(spec.id, next);
  }

  /// Sets [spec] as one complete edit.
  void setOnce(plugin_api.UiPluginParameter spec, double value) {
    beginParameterEdit(spec.id);
    moveTo(spec, value);
    endParameterEdit(spec.id);
  }

  // ==========================================================================
  // CONTROLS
  // ==========================================================================

  /// Knob for [spec]. [label] replaces its name where the name says less.
  Widget knob(
    plugin_api.UiPluginParameter spec, {
    required String Function(double value) format,
    KnobTaper taper = KnobTaper.linear,
    KnobRange? range,
    String? label,
    double diameter = 52,
  }) {
    return SizedBox(
      width: diameter + 44,
      child: _floatControl(
        spec,
        DawControlStyle.knob,
        DawParamStyle(
          label: label ?? spec.name,
          format: format,
          taper: taper,
          range: range,
        ),
        diameter: diameter,
      ),
    );
  }

  /// Knob for the frequency above which a reverb fades faster. The engine
  /// switches the damping off at the highest one.
  Widget dampingKnob(
    plugin_api.UiPluginParameter spec, {
    double diameter = 52,
  }) {
    return knob(
      spec,
      format: (hz) => hz >= spec.max ? tr('common-off') : formatHz(hz),
      taper: KnobTaper.logarithmic,
      diameter: diameter,
    );
  }

  Widget fader(
    plugin_api.UiPluginParameter spec, {
    required String Function(double value) format,
  }) {
    return _floatControl(
      spec,
      DawControlStyle.slider,
      DawParamStyle(label: spec.name, format: format),
    );
  }

  Widget _floatControl(
    plugin_api.UiPluginParameter spec,
    DawControlStyle control,
    DawParamStyle style, {
    double diameter = 52,
  }) {
    final parameter = live(spec);
    return DawFloatParam(
      paramId: parameter.id,
      name: style.label,
      value: parameter.value,
      min: parameter.min,
      max: parameter.max,
      defaultValue: parameter.defaultValue,
      step: parameter.step,
      controlStyle: control,
      knobDiameter: diameter,
      style: style,
      onChanged: (value) => setParameter(parameter.id, value),
      onChangeStart: (_) => beginParameterEdit(parameter.id),
      onChangeEnd: (_) => endParameterEdit(parameter.id),
      target: resolveAutomationTarget(parameter.id),
    );
  }

  /// Buttons for a choice parameter, with its right-click menu.
  Widget choice(
    plugin_api.UiPluginParameter spec, {
    Widget Function(int index, Color color)? glyph,
    double? radius,
  }) {
    final parameter = live(spec);
    return ParameterInteractionWrapper<double>(
      parameterName: parameter.name,
      value: parameter.value,
      defaultValue: parameter.defaultValue,
      min: parameter.min,
      max: parameter.max,
      step: 1,
      onChanged: (value) => setOnce(spec, value),
      child: Semantics(
        container: true,
        label: parameter.name,
        child: PluginSegments(
          labels: parameter.choices,
          selected: choiceOf(spec),
          onSelected: (index) => setOnce(spec, index.toDouble()),
          glyph: glyph,
          radius: radius ?? 4,
        ),
      ),
    );
  }

  /// Button that opens the options of a choice parameter, for lists too long
  /// for buttons.
  Widget choiceMenu(
    plugin_api.UiPluginParameter spec, {
    double width = 148,
    String? label,
  }) {
    final parameter = live(spec);
    return ParameterInteractionWrapper<double>(
      parameterName: parameter.name,
      value: parameter.value,
      defaultValue: parameter.defaultValue,
      min: parameter.min,
      max: parameter.max,
      step: 1,
      onChanged: (value) => setOnce(spec, value),
      child: PluginMenu(
        label: label ?? parameter.name,
        options: parameter.choices,
        selected: choiceOf(spec),
        width: width,
        onSelected: (index) => setOnce(spec, index.toDouble()),
      ),
    );
  }

  Widget waveformChoice(plugin_api.UiPluginParameter spec, {double? radius}) {
    return choice(
      spec,
      radius: radius,
      glyph: (index, color) => WaveformGlyph(waveform: index, color: color),
    );
  }

  /// Labelled switch for a bool parameter.
  Widget toggle(plugin_api.UiPluginParameter spec) =>
      buildDynamicParameterWidget(live(spec));

  /// Switch without a label for a section's title row.
  Widget headerSwitch(plugin_api.UiPluginParameter spec) {
    return Semantics(
      label: spec.name,
      child: Switch(
        value: flagOf(spec),
        materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
        onChanged: (on) => setOnce(spec, on ? 1 : 0),
      ),
    );
  }

  /// Envelope graph with draggable points, above a knob for each stage.
  Widget envelopeEditor(
    BuildContext context,
    EnvelopeSpecs specs, {
    required String semanticLabel,
    double? pixelSize,
    double radius = 8,
    double height = 170,
  }) {
    final values = (
      attack: valueOf(specs.attack),
      decay: valueOf(specs.decay),
      sustain: valueOf(specs.sustain),
      release: valueOf(specs.release),
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        PluginGraph(
          height: height,
          radius: radius,
          semanticLabel: semanticLabel,
          painter: EnvelopePainter(
            values: values,
            ink: graphInkOf(context),
            pixelSize: pixelSize,
          ),
          drag: _envelopeDrag(specs, values),
        ),
        const SizedBox(height: 16),
        Wrap(
          alignment: WrapAlignment.spaceAround,
          runSpacing: 16,
          children: [
            for (final time in [specs.attack, specs.decay])
              knob(time, format: formatMs, taper: KnobTaper.logarithmic),
            knob(specs.sustain, format: formatPercent),
            knob(specs.release, format: formatMs, taper: KnobTaper.logarithmic),
          ],
        ),
      ],
    );
  }

  GraphDrag _envelopeDrag(EnvelopeSpecs specs, EnvelopeValues values) {
    List<plugin_api.UiPluginParameter> moving() => switch (_envelopeHandle) {
      EnvelopeHandle.attack => [specs.attack],
      EnvelopeHandle.decaySustain => [specs.decay, specs.sustain],
      EnvelopeHandle.release => [specs.release],
      null => const [],
    };

    return GraphDrag(
      onStart: (position) {
        _envelopeHandle = EnvelopeLayout(values).nearest(position.dx);
        for (final spec in moving()) {
          beginParameterEdit(spec.id);
        }
      },
      onMove: (position, _) {
        final handle = _envelopeHandle;
        if (handle == null) return;
        final next = EnvelopeLayout(values).moved(handle, position);
        switch (handle) {
          case EnvelopeHandle.attack:
            moveTo(specs.attack, next.attack);
          case EnvelopeHandle.decaySustain:
            moveTo(specs.decay, next.decay);
            moveTo(specs.sustain, next.sustain);
          case EnvelopeHandle.release:
            moveTo(specs.release, next.release);
        }
      },
      onEnd: () {
        for (final spec in moving()) {
          endParameterEdit(spec.id);
        }
        _envelopeHandle = null;
      },
    );
  }

  // ==========================================================================
  // LAYOUT
  // ==========================================================================

  /// Scrolling page of [children], with a keyboard below for instruments
  /// unless [hasKeyboard] is off.
  Widget pluginPage(
    List<Widget> children, {
    double maxWidth = 1120,
    bool hasKeyboard = true,
  }) {
    final generatorId = switch (widget.target) {
      plugin_api.UiPluginTarget_Generator(:final field0) when hasKeyboard =>
        field0,
      _ => null,
    };

    return Column(
      children: [
        Expanded(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(20),
            child: Center(
              child: ConstrainedBox(
                constraints: BoxConstraints(maxWidth: maxWidth),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  spacing: 28,
                  children: children,
                ),
              ),
            ),
          ),
        ),
        if (generatorId != null)
          GeneratorPreviewKeyboard(ctx: ctx, generatorId: generatorId),
      ],
    );
  }
}
