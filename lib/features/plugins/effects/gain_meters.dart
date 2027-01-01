import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';

/// Input level and gain reduction of one band, in dB.
typedef GainMeter = ({double levelDb, double reductionDb});

/// The meters of a compressor, one per band. Listeners draw them without
/// rebuilding the rest of the screen.
class GainMeters extends ChangeNotifier {
  GainMeters(int bands)
    : _bands = List.filled(bands, (levelDb: floorDb, reductionDb: 0));

  /// Level the engine reports for silence.
  static const double floorDb = -100;

  /// How far a level may fall from one frame to the next, so that short peaks
  /// stay readable.
  static const double _fallDb = 1.2;

  final List<GainMeter> _bands;

  GainMeter operator [](int band) => _bands[band];

  /// Takes over a level and a reduction for each band.
  void receive(List<double> numbers) {
    var changed = false;

    for (var band = 0; band < _bands.length; band++) {
      if (numbers.length < band * 2 + 2) break;
      final next = (
        levelDb: math.max(numbers[band * 2], _bands[band].levelDb - _fallDb),
        reductionDb: numbers[band * 2 + 1],
      );
      changed |= next != _bands[band];
      _bands[band] = next;
    }
    if (changed) notifyListeners();
  }
}

/// Bars for the input level and the gain reduction of [band].
class GainMeterBars extends StatelessWidget {
  const GainMeterBars({
    super.key,
    required this.meters,
    this.band = 0,
    this.showsGain = false,
    this.levelRange = 60,
    this.reductionRange = 24,
  });

  static const double _gainRange = 36;

  final GainMeters meters;
  final int band;

  /// Whether the second bar shows gain in both directions from its middle, for
  /// a compressor that also turns up.
  final bool showsGain;

  /// Spans of the two bars, in dB.
  final double levelRange;
  final double reductionRange;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;

    return RepaintBoundary(
      child: ListenableBuilder(
        listenable: meters,
        builder: (context, _) {
          final (:levelDb, :reductionDb) = meters[band];

          return Column(
            spacing: 10,
            children: [
              _MeterBar(
                label: tr('plugins-compressor-input'),
                value: levelDb <= -levelRange ? '−∞ dB' : formatDb(levelDb),
                share: 1 + levelDb / levelRange,
                color: colors.primary,
              ),
              if (showsGain)
                _MeterBar(
                  label: tr('plugins-compressor-gain-change'),
                  value: formatDb(-reductionDb),
                  share: -reductionDb / _gainRange,
                  color: colors.secondary,
                  origin: _BarOrigin.middle,
                )
              else
                // A reduction grows from the right, the way the gain falls.
                _MeterBar(
                  label: tr('plugins-compressor-reduction'),
                  value: formatDb(-reductionDb),
                  share: reductionDb / reductionRange,
                  color: colors.secondary,
                  origin: _BarOrigin.end,
                ),
            ],
          );
        },
      ),
    );
  }
}

/// Where a bar starts.
enum _BarOrigin { start, middle, end }

class _MeterBar extends StatelessWidget {
  const _MeterBar({
    required this.label,
    required this.value,
    required this.share,
    required this.color,
    this.origin = _BarOrigin.start,
  });

  final String label;
  final String value;

  /// Share of the width. From the middle it can be negative.
  final double share;
  final Color color;
  final _BarOrigin origin;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final style = TextStyle(color: colors.onSurfaceVariant, fontSize: 12);
    final width = origin == _BarOrigin.middle
        ? share.abs().clamp(0.0, 1.0) / 2
        : share.clamp(0.0, 1.0);

    return Semantics(
      label: label,
      value: value,
      excludeSemantics: true,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 4,
        children: [
          Row(
            children: [
              Expanded(child: Text(label, style: style)),
              Text(
                value,
                style: style.copyWith(
                  color: colors.onSurface,
                  fontFeatures: const [FontFeature.tabularFigures()],
                ),
              ),
            ],
          ),
          Container(
            height: 10,
            decoration: BoxDecoration(
              color: colors.surfaceContainerLowest,
              border: Border.all(color: colors.border),
              borderRadius: AppRadius.circular(2),
            ),
            child: FractionallySizedBox(
              widthFactor: width,
              alignment: Alignment(switch (origin) {
                _BarOrigin.start => -1,
                _BarOrigin.end => 1,
                // Places the left edge, which is a share of the free width.
                _BarOrigin.middle =>
                  (share < 0 ? 1 - 2 * width : 1) / (1 - width) - 1,
              }, 0),
              child: ColoredBox(color: color),
            ),
          ),
        ],
      ),
    );
  }
}
