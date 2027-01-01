import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/effects/transfer_curve.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/telemetry_numbers.dart';
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;
import 'package:karbeat/src/rust/api/plugins/opaque.dart';

/// Parameters around the curve, which both distortion plugins have.
typedef ShaperSpecs = ({
  plugin_api.UiPluginParameter drive,
  plugin_api.UiPluginParameter bias,
  plugin_api.UiPluginParameter filterPosition,
  plugin_api.UiPluginParameter filterType,
  plugin_api.UiPluginParameter cutoff,
  plugin_api.UiPluginParameter resonance,
  plugin_api.UiPluginParameter output,
  plugin_api.UiPluginParameter mix,
  plugin_api.UiPluginParameter oversampling,
});

/// The parts that the distortion and wave shaper screens share.
mixin ShaperControls<T extends AbstractPluginScreen> on PluginControls<T> {
  final InputRange inputRange = InputRange();

  ShaperSpecs get shaper;

  double get driveFactor => math.pow(10, valueOf(shaper.drive) / 20).toDouble();

  @override
  List<String> getRequestedZeroCopyBuffers() => ['input'];

  @override
  void onZeroCopyBuffersReceived(Map<String, ZeroCopyHandle> buffers) {
    final numbers = switch (buffers['input']) {
      final handle? => takeNumbers(handle),
      null => null,
    };
    if (numbers != null) inputRange.receive(numbers);
  }

  @override
  void dispose() {
    super.dispose();
    inputRange.dispose();
  }

  Widget driveSection() {
    return PluginSection(
      title: shaper.drive.group,
      child: Wrap(
        runSpacing: 16,
        children: [
          knob(shaper.drive, format: formatDb, diameter: 76),
          knob(shaper.bias, format: formatPercent, diameter: 76),
        ],
      ),
    );
  }

  Widget filterSection() {
    return PluginSection(
      title: shaper.filterPosition.group,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 16,
        children: [
          choice(shaper.filterPosition),
          PluginInactive(
            inactive: choiceOf(shaper.filterPosition) == 0,
            reason: tr('plugins-filter-inactive'),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              spacing: 16,
              children: [
                choice(shaper.filterType),
                Wrap(
                  runSpacing: 16,
                  children: [
                    knob(
                      shaper.cutoff,
                      format: formatHz,
                      taper: KnobTaper.logarithmic,
                    ),
                    knob(shaper.resonance, format: formatPercent),
                  ],
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget outputSection() {
    return PluginSection(
      title: tr('plugins-section-output'),
      child: Wrap(
        spacing: 8,
        runSpacing: 16,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          choiceMenu(shaper.oversampling, width: 112),
          knob(shaper.output, format: formatDb),
          knob(shaper.mix, format: formatPercent),
        ],
      ),
    );
  }
}
