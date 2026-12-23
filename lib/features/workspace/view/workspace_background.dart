import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/features/setting/models/appearance_settings_state.dart';
import 'package:karbeat/features/setting/services/appearance_settings_provider.dart';
import 'package:karbeat/features/setting/view/cropped_background_image.dart';

class WorkspaceBackground extends ConsumerWidget {
  const WorkspaceBackground({
    required this.fit,
    required this.crop,
    required this.overlayOpacity,
    super.key,
  });

  final AppBackgroundFit fit;

  /// The part of the image shown, in fractions of its size.
  final Rect crop;
  final double overlayOpacity;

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
            : Stack(
                fit: StackFit.expand,
                children: [
                  CroppedBackgroundImage(image: image, crop: crop, fit: fit),
                  ColoredBox(
                    color: Colors.black.withValues(alpha: overlayOpacity),
                  ),
                ],
              ),
      ),
    );
  }
}
