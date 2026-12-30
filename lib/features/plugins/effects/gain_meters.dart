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
  const GainMeterBars({super.key, required this.meters, this.band = 0});

  static const double _levelRange = 60;
  static const double _reductionRange = 24;

  final GainMeters meters;
  final int band;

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
                value: levelDb <= -_levelRange ? '−∞ dB' : formatDb(levelDb),
                share: 1 + levelDb / _levelRange,
                color: colors.primary,
              ),
              // A reduction grows from the right, the way the gain falls.
              _MeterBar(
                label: tr('plugins-compressor-reduction'),
                value: formatDb(-reductionDb),
                share: reductionDb / _reductionRange,
                color: colors.secondary,
                fromEnd: true,
              ),
            ],
          );
        },
      ),
    );
  }
}

class _MeterBar extends StatelessWidget {
  const _MeterBar({
    required this.label,
    required this.value,
    required this.share,
    required this.color,
    this.fromEnd = false,
  });

  final String label;
  final String value;
  final double share;
  final Color color;
  final bool fromEnd;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final style = TextStyle(color: colors.onSurfaceVariant, fontSize: 12);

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
              widthFactor: share.clamp(0.0, 1.0),
              alignment: fromEnd ? Alignment.centerRight : Alignment.centerLeft,
              child: ColoredBox(color: color),
            ),
          ),
        ],
      ),
    );
  }
}
