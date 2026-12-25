import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/telemetry_polling_suppression.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/db_level_meter.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/project.dart';

/// What the meter shows before the engine measured anything.
const _silence = MasterLoudnessDto(
  momentary: double.negativeInfinity,
  shortTerm: double.negativeInfinity,
  integrated: double.negativeInfinity,
  peakLeft: 0,
  peakRight: 0,
  maxPeak: 0,
);

/// A level with one decimal, such as "-14.2", or "-∞" for silence.
String formatMeterLevel(double level) =>
    level.isFinite && level > -100 ? level.toStringAsFixed(1) : '-∞';

/// [gain] as decibels relative to full scale, unlike the level meters without
/// a floor.
double gainToDb(double gain) =>
    gain > 0 ? 20 * math.log(gain) / math.ln10 : double.negativeInfinity;

/// Loudness and peak of the final mix: left and right peak bars, loudness in
/// LUFS, and the highest peak in dB. Clicking it starts the integrated
/// loudness and the highest peak over.
///
/// A low panel shows the short-term loudness and the peak; a taller one adds
/// the momentary and the integrated loudness. Subscribes the engine's meter
/// while mounted and polls it at the engine's ~30 Hz telemetry rate.
class MasterLoudnessMeter extends ConsumerStatefulWidget {
  const MasterLoudnessMeter({super.key});

  @override
  ConsumerState<MasterLoudnessMeter> createState() =>
      _MasterLoudnessMeterState();
}

class _MasterLoudnessMeterState extends ConsumerState<MasterLoudnessMeter>
    with SingleTickerProviderStateMixin {
  static const _pollInterval = Duration(microseconds: 33333);

  /// Lowest panel height that fits every loudness value.
  static const double _allValuesMinHeight = 56;

  late final Ticker _ticker;
  late final DawContext _dawContext;
  final _reading = ValueNotifier<MasterLoudnessDto>(_silence);
  Duration _lastPoll = -_pollInterval;

  @override
  void initState() {
    super.initState();
    _dawContext = ref.read(projectProvider.notifier).dawContext;
    _ticker = createTicker(_poll)..start();
    unawaited(_setSubscribed(true));
  }

  void _poll(Duration elapsed) {
    // Polling faster than the engine publishes would re-read one snapshot.
    if (elapsed - _lastPoll < _pollInterval) return;
    _lastPoll = elapsed;
    if (ref.read(telemetryPollingSuppressionProvider) != 0) return;
    final reading = getMasterLoudnessSync(ctx: _dawContext);
    if (reading != null) _reading.value = reading;
  }

  Future<void> _setSubscribed(bool active) async {
    final result = await attemptAsync(
      () => setMasterLoudnessSubs(ctx: _dawContext, active: active),
    );
    if (result case Error<void>(:final error)) {
      AppLogger.error(
        'Could not update master loudness subscription',
        error: error,
      );
      if (active) _reportUnavailable(error);
    }
  }

  Future<void> _reset() async {
    final result = await attemptAsync(
      () => resetMasterLoudness(ctx: _dawContext),
    );
    if (result case Error<void>(:final error)) _reportUnavailable(error);
  }

  void _reportUnavailable(Object error) {
    if (!mounted) return;
    ref
        .read(notificationProvider.notifier)
        .error(error, title: tr('workspace-loudness-unavailable'));
  }

  @override
  void dispose() {
    unawaited(_setSubscribed(false));
    _ticker.dispose();
    _reading.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Tooltip(
      message: tr('workspace-loudness-tooltip'),
      waitDuration: const Duration(milliseconds: 600),
      child: MouseRegion(
        cursor: SystemMouseCursors.click,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: _reset,
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
            decoration: BoxDecoration(
              color: colors.surfaceContainerLowest,
              borderRadius: AppRadius.circular(AppRadius.xs),
              border: Border.all(color: colors.border),
            ),
            child: RepaintBoundary(
              child: LayoutBuilder(
                builder: (context, constraints) => ValueListenableBuilder(
                  valueListenable: _reading,
                  builder: (context, reading, _) => _LoudnessReadout(
                    reading: reading,
                    showAll: constraints.maxHeight >= _allValuesMinHeight,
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

class _LoudnessReadout extends StatelessWidget {
  const _LoudnessReadout({required this.reading, required this.showAll});

  final MasterLoudnessDto reading;

  /// Whether every loudness value fits, one per row.
  final bool showAll;

  static const double _barsWidth = 80;

  /// Widths that hold still while the numbers change. Wide fonts and long
  /// translations take more.
  static const double _loudnessWidth = 72;
  static const double _peakWidth = 76;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final style = TextStyle(
      color: colors.onSurfaceVariant,
      fontSize: 10,
      height: 1.2,
      fontFeatures: const [FontFeature.tabularFigures()],
    );
    Widget value(String text, double minWidth, {Color? color}) =>
        ConstrainedBox(
          constraints: BoxConstraints(minWidth: minWidth),
          child: Text(
            text,
            maxLines: 1,
            softWrap: false,
            style: style.copyWith(color: color),
          ),
        );
    Widget loudness(String name, double lufs, {Color? color}) => value(
      '$name: ${formatMeterLevel(lufs)} LUFS',
      _loudnessWidth,
      color: color,
    );
    final shortTerm = loudness('S', reading.shortTerm, color: colors.primary);
    final peak = value(
      '${tr('workspace-loudness-peak')}: '
      '${formatMeterLevel(gainToDb(reading.maxPeak))} dB',
      _peakWidth,
      // Above full scale the output clips.
      color: reading.maxPeak > 1 ? colors.error : null,
    );

    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        SizedBox(
          width: _barsWidth,
          child: Column(
            children: [
              for (final (index, gain) in [
                reading.peakLeft,
                reading.peakRight,
              ].indexed) ...[
                if (index > 0) const SizedBox(height: 2),
                Expanded(
                  child: DbLevelMeter(magnitude: gain, axis: Axis.horizontal),
                ),
              ],
            ],
          ),
        ),
        const SizedBox(width: 8),
        if (showAll)
          Column(
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              loudness('M', reading.momentary),
              shortTerm,
              loudness('I', reading.integrated),
              peak,
            ],
          )
        else ...[
          shortTerm,
          const SizedBox(width: 8),
          peak,
        ],
      ],
    );
  }
}
