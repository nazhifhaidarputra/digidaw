import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/features/setting/models/appearance_settings_state.dart';
import 'package:karbeat/features/setting/services/appearance_settings_provider.dart';
import 'package:karbeat/features/setting/view/cropped_background_image.dart';

/// The background image blended into the theme's surface colour. The piano roll
/// grid and the track lanes paint no background of their own, so [opacity]
/// alone sets how much of the image shows behind them.
class WorkspaceBackground extends ConsumerWidget {
  const WorkspaceBackground({
    required this.fit,
    required this.crop,
    required this.opacity,
    super.key,
  });

  final AppBackgroundFit fit;

  /// The part of the image shown, in fractions of its size.
  final Rect crop;
  final double opacity;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final imageAsync = ref.watch(workspaceBackgroundImageProvider);
    final scheme = Theme.of(context).colorScheme;

    return ColoredBox(
      color: scheme.surface,
      child: imageAsync.when(
        loading: () => const SizedBox.expand(),
        error: (_, _) => const SizedBox.expand(),
        data: (image) => image == null
            ? const SizedBox.expand()
            : SizedBox.expand(
                child: CroppedBackgroundImage(
                  image: image,
                  crop: crop,
                  fit: fit,
                  opacity: opacity,
                ),
              ),
      ),
    );
  }
}
