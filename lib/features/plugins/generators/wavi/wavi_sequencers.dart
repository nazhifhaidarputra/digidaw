import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_clip_editor.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_curve_editor.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_editing.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_segments.dart';
import 'package:karbeat/src/rust/api/wavi.dart' as wavi_api;

/// The arpeggiator and the clip player.
mixin WaviSequencers<T extends AbstractPluginScreen> on WaviEditing<T> {
  Widget buildArpeggiator() {
    final steps = patch?.steps;
    return PluginSection(
      title: spec('arp/on').group,
      trailing: headerSwitch(spec('arp/on')),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 16,
        children: [
          choice(spec('arp/mode')),
          Wrap(
            spacing: 8,
            runSpacing: 16,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              choiceMenu(spec('arp/division'), width: 124),
              _arpKnob('arp/octaves', formatCount),
              _arpKnob('arp/gate', formatPercent),
              _arpKnob('arp/swing', formatPercent),
            ],
          ),
          if (steps != null)
            WaviStepEditor(
              steps: steps,
              onChanged: (next) => editPatch(
                () => wavi_api.setWaviSteps(
                  ctx: ctx,
                  generatorId: generatorId,
                  steps: next,
                ),
              ),
            ),
        ],
      ),
    );
  }

  /// The long names of the arpeggiator's controls do not fit above a knob.
  Widget _arpKnob(String path, String Function(double value) format) =>
      waviKnob(path, format: format, label: spec(path).name.split(' ').last);

  Widget buildClips() {
    final selected = spec('clip/selected');
    final index = valueOf(selected).round() - 1;
    final clips = patch?.clips;
    return PluginSection(
      title: spec('clip/on').group,
      trailing: headerSwitch(spec('clip/on')),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 16,
        children: [
          Semantics(
            container: true,
            label: selected.name,
            child: PluginSegments(
              labels: [
                for (var number = 1; number <= selected.max.round(); number++)
                  '$number',
              ],
              selected: index,
              onSelected: (clip) => setOnce(selected, clip + 1),
            ),
          ),
          if (clips != null)
            WaviClipEditor(
              key: ValueKey(index),
              clip: clips[index],
              semanticLabel: '${selected.name} ${index + 1}',
              onChanged: (clip) => editPatch(
                () => wavi_api.setWaviClip(
                  ctx: ctx,
                  generatorId: generatorId,
                  index: index,
                  clip: clip,
                ),
              ),
            ),
        ],
      ),
    );
  }
}

/// Editor for the steps of the arpeggiator: a bar per step for its level,
/// and controls for the chosen one.
class WaviStepEditor extends StatefulWidget {
  const WaviStepEditor({
    super.key,
    required this.steps,
    required this.onChanged,
  });

  static const int maxSteps = 32;

  final List<wavi_api.UiWaviStep> steps;

  /// Receives the steps when an edit is complete.
  final ValueChanged<List<wavi_api.UiWaviStep>> onChanged;

  @override
  State<WaviStepEditor> createState() => _WaviStepEditorState();
}

class _WaviStepEditorState extends State<WaviStepEditor> {
  static const double _height = 96;

  late List<wavi_api.UiWaviStep> _steps = widget.steps.toList();
  int _selected = 0;
  bool _dragging = false;

  @override
  void didUpdateWidget(WaviStepEditor old) {
    super.didUpdateWidget(old);
    if (_dragging || old.steps == widget.steps) return;
    _steps = widget.steps.toList();
    _selected = math.min(_selected, _steps.length - 1);
  }

  void _commit() => widget.onChanged(List.unmodifiable(_steps));

  void _set(wavi_api.UiWaviStep step) =>
      setState(() => _steps[_selected] = step);

  void _setCount(int count) => setState(() {
    while (_steps.length < count) {
      _steps.add(
        const wavi_api.UiWaviStep(enabled: true, level: 1, transpose: 0),
      );
    }
    _steps.length = count;
    _selected = math.min(_selected, count - 1);
  });

  @override
  Widget build(BuildContext context) {
    final step = _steps[_selected];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: 12,
      children: [
        Row(
          spacing: 3,
          children: [
            for (final (index, step) in _steps.indexed)
              Expanded(child: _buildStep(context, index, step)),
          ],
        ),
        Wrap(
          spacing: 8,
          runSpacing: 12,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            LabelledKnob(
              label: tr('plugins-wavi-step-count'),
              value: _steps.length.toDouble(),
              min: 1,
              max: WaviStepEditor.maxSteps.toDouble(),
              defaultValue: 16,
              step: 1,
              format: formatCount,
              onChanged: (count) => _setCount(count.round()),
              onEnd: _commit,
            ),
            Text(
              tr('plugins-wavi-step', {'number': _selected + 1}),
              style: const TextStyle(fontSize: 13, fontWeight: FontWeight.w600),
            ),
            Semantics(
              label: tr('plugins-wavi-step-on'),
              child: Switch(
                value: step.enabled,
                onChanged: (on) {
                  _set(step.copyWith(enabled: on));
                  _commit();
                },
              ),
            ),
            LabelledKnob(
              label: tr('plugins-wavi-step-level'),
              value: step.level,
              min: 0,
              max: 1,
              defaultValue: 1,
              step: 0.01,
              format: formatPercent,
              onChanged: (level) => _set(step.copyWith(level: level)),
              onEnd: _commit,
            ),
            LabelledKnob(
              label: tr('plugins-wavi-step-transpose'),
              value: step.transpose.toDouble(),
              min: -24,
              max: 24,
              defaultValue: 0,
              step: 1,
              format: (value) => formatWholeSemitones(value.round()),
              onChanged: (value) =>
                  _set(step.copyWith(transpose: value.round())),
              onEnd: _commit,
            ),
          ],
        ),
      ],
    );
  }

  Widget _buildStep(BuildContext context, int index, wavi_api.UiWaviStep step) {
    final colors = Theme.of(context).colorScheme;
    final isSelected = index == _selected;

    void setLevel(Offset at) {
      final level = (1 - at.dy / _height).clamp(0.0, 1.0);
      _set(_steps[index].copyWith(level: (level * 100).round() / 100));
    }

    return Semantics(
      button: true,
      selected: isSelected,
      label: tr('plugins-wavi-step', {'number': index + 1}),
      value: step.enabled ? formatPercent(step.level) : tr('common-off'),
      child: GestureDetector(
        onVerticalDragStart: (details) {
          _dragging = true;
          _selected = index;
          setLevel(details.localPosition);
        },
        onVerticalDragUpdate: (details) => setLevel(details.localPosition),
        onVerticalDragEnd: (_) {
          _dragging = false;
          _commit();
        },
        child: Material(
          color: colors.surfaceContainerLowest,
          shape: RoundedRectangleBorder(
            borderRadius: AppRadius.circular(AppRadius.xs),
            side: BorderSide(
              color: isSelected ? colors.onSurface : colors.border,
              width: isSelected ? 2 : 1,
            ),
          ),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            onTap: () => setState(() => _selected = index),
            focusColor: colors.onSurface.withValues(alpha: 0.24),
            child: SizedBox(
              height: _height,
              child: Align(
                alignment: Alignment.bottomCenter,
                child: FractionallySizedBox(
                  heightFactor: step.level,
                  widthFactor: 1,
                  child: ColoredBox(
                    color: step.enabled
                        ? colors.primary
                        : colors.surfaceContainerHighest,
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
