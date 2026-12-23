import 'dart:ui';

/// Smallest width and height of a background crop, in fractions of the image.
/// Rust drops smaller crops when saving.
const double minBackgroundCropExtent = 0.05;

/// The part of the crop frame a drag moves.
enum CropHandle {
  topLeft(left: true, top: true),
  topRight(left: false, top: true),
  bottomLeft(left: true, top: false),
  bottomRight(left: false, top: false),

  /// The whole frame.
  body(left: false, top: false);

  const CropHandle({required this.left, required this.top});

  /// Whether a corner lies on the left and top edge.
  final bool left;
  final bool top;

  Offset positionOn(Rect rect) => this == body
      ? rect.center
      : Offset(left ? rect.left : rect.right, top ? rect.top : rect.bottom);
}

/// The handle of [frame] at [position]: the nearest corner within
/// [cornerReach], else the frame itself.
CropHandle cropHandleAt(Offset position, Rect frame, double cornerReach) {
  var nearest = CropHandle.body;
  var nearestDistance = cornerReach;
  for (final handle in CropHandle.values) {
    if (handle == CropHandle.body) continue;
    final distance = (handle.positionOn(frame) - position).distance;
    if (distance <= nearestDistance) {
      nearest = handle;
      nearestDistance = distance;
    }
  }
  return nearest;
}

/// [crop] after dragging [handle] by [delta], both in fractions of the image.
/// The result stays inside the image and above the smallest extent.
Rect dragCrop(Rect crop, CropHandle handle, Offset delta) {
  if (handle == CropHandle.body) {
    return Rect.fromLTWH(
      (crop.left + delta.dx).clamp(0.0, 1.0 - crop.width),
      (crop.top + delta.dy).clamp(0.0, 1.0 - crop.height),
      crop.width,
      crop.height,
    );
  }
  const min = minBackgroundCropExtent;
  return Rect.fromLTRB(
    handle.left
        ? (crop.left + delta.dx).clamp(0.0, crop.right - min)
        : crop.left,
    handle.top ? (crop.top + delta.dy).clamp(0.0, crop.bottom - min) : crop.top,
    handle.left
        ? crop.right
        : (crop.right + delta.dx).clamp(crop.left + min, 1.0),
    handle.top
        ? crop.bottom
        : (crop.bottom + delta.dy).clamp(crop.top + min, 1.0),
  );
}
