import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';

/// Slider that sets the height of every track at once, for pointers without a
/// scroll wheel. Its icon restores the default height.
class TrackHeightControl extends ConsumerWidget {
  const TrackHeightControl({
    super.key,
    required this.defaultHeight,
    required this.onScaleChanged,
  });

  /// Height of a track that was not resized, before scaling.
  final double defaultHeight;

  /// Called with the new [TrackListState.trackHeightScale].
  final ValueChanged<double> onScaleChanged;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final colors = Theme.of(context).colorScheme;
    final scale = ref.watch(
      trackListStateProvider.select((state) => state.trackHeightScale),
    );
    final compact = MediaQuery.sizeOf(context).width < 700;

    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        IconButton(
          tooltip: tr('track-height-reset'),
          onPressed: scale == 1 ? null : () => onScaleChanged(1),
          icon: const Icon(Icons.height),
          iconSize: 16,
          color: colors.primary,
          disabledColor: colors.onSurfaceVariant,
          padding: EdgeInsets.zero,
          constraints: const BoxConstraints.tightFor(width: 32, height: 32),
        ),
        Tooltip(
          message: tr('track-height-all'),
          child: SizedBox(
            width: compact ? 88 : 128,
            child: SliderTheme(
              data: SliderTheme.of(context).copyWith(
                trackHeight: 2,
                thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
                overlayShape: const RoundSliderOverlayShape(overlayRadius: 12),
              ),
              child: Slider(
                min: TrackListNotifier.minTrackHeight,
                max: TrackListNotifier.maxTrackHeight,
                value: (defaultHeight * scale).clamp(
                  TrackListNotifier.minTrackHeight,
                  TrackListNotifier.maxTrackHeight,
                ),
                semanticFormatterCallback: (height) =>
                    '${(height / defaultHeight * 100).round()}%',
                onChanged: (height) => onScaleChanged(height / defaultHeight),
              ),
            ),
          ),
        ),
      ],
    );
  }
}
