import 'dart:ui' as ui;

import 'package:flutter/widgets.dart';
import 'package:karbeat/features/setting/models/appearance_settings_state.dart';

/// Draws the [crop] of a background [image] the way the workspace does.
class CroppedBackgroundImage extends StatelessWidget {
  const CroppedBackgroundImage({
    required this.image,
    required this.crop,
    required this.fit,
    super.key,
  });

  final ui.Image image;

  /// The part shown, in fractions of the image's size.
  final Rect crop;
  final AppBackgroundFit fit;

  @override
  Widget build(BuildContext context) {
    final width = image.width.toDouble();
    final height = image.height.toDouble();
    return FittedBox(
      fit: _boxFit(fit),
      clipBehavior: Clip.hardEdge,
      child: SizedBox(
        width: width * crop.width,
        height: height * crop.height,
        // The stack clips the image to the crop.
        child: Stack(
          children: [
            Positioned(
              left: -width * crop.left,
              top: -height * crop.top,
              width: width,
              height: height,
              child: RawImage(
                image: image,
                fit: BoxFit.fill,
                filterQuality: FilterQuality.medium,
              ),
            ),
          ],
        ),
      ),
    );
  }
}

BoxFit _boxFit(AppBackgroundFit fit) => switch (fit) {
  AppBackgroundFit.cover => BoxFit.cover,
  AppBackgroundFit.contain => BoxFit.contain,
  AppBackgroundFit.fill => BoxFit.fill,
};
