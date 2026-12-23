import 'dart:ui' as ui;

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/setting/models/appearance_settings_state.dart';
import 'package:karbeat/features/setting/services/appearance_settings_provider.dart';
import 'package:karbeat/features/setting/services/background_crop.dart';
import 'package:karbeat/features/setting/view/cropped_background_image.dart';

/// Chooses which part of the background image is shown, beside a preview of
/// the workspace background.
class BackgroundCropEditor extends ConsumerStatefulWidget {
  const BackgroundCropEditor({
    required this.crop,
    required this.fit,
    required this.overlayOpacity,
    required this.onChanged,
    super.key,
  });

  /// The crop in use, in fractions of the image's size.
  final Rect crop;
  final AppBackgroundFit fit;
  final double overlayOpacity;

  /// Called with the new crop when a drag ends.
  final ValueChanged<Rect> onChanged;

  @override
  ConsumerState<BackgroundCropEditor> createState() =>
      _BackgroundCropEditorState();
}

class _BackgroundCropEditorState extends ConsumerState<BackgroundCropEditor> {
  static const double _maxHeight = 240;
  static const double _gap = 16;

  /// Width from which the preview sits beside the image instead of below it.
  static const double _sideBySideWidth = 520;

  /// The crop while it is dragged. It is only saved when the drag ends.
  Rect? _draft;

  @override
  Widget build(BuildContext context) {
    final image = ref.watch(backgroundCropImageProvider);
    return image.when(
      loading: () => const LinearProgressIndicator(),
      error: (_, _) => Text(tr('common-file-preview-failed')),
      data: (image) =>
          image == null ? const SizedBox.shrink() : _buildEditor(image),
    );
  }

  Widget _buildEditor(ui.Image image) {
    final crop = _draft ?? widget.crop;
    final textTheme = Theme.of(context).textTheme;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        LayoutBuilder(
          builder: (context, constraints) {
            final width = constraints.maxWidth;
            final sideBySide = width >= _sideBySideWidth;
            final paneWidth = sideBySide ? (width - _gap) / 2 : width;
            return Wrap(
              spacing: _gap,
              runSpacing: _gap,
              children: [
                _pane(
                  title: tr('settings-appearance-background-crop'),
                  width: paneWidth,
                  contentSize: Size(
                    image.width.toDouble(),
                    image.height.toDouble(),
                  ),
                  builder: (size) => _CropFrame(
                    image: image,
                    crop: crop,
                    size: size,
                    onDrag: (crop) => setState(() => _draft = crop),
                    onDragEnd: () {
                      final draft = _draft;
                      if (draft == null) return;
                      widget.onChanged(draft);
                      setState(() => _draft = null);
                    },
                  ),
                ),
                _pane(
                  title: tr('settings-appearance-background-crop-preview'),
                  width: paneWidth,
                  // The background fills the window.
                  contentSize: MediaQuery.sizeOf(context),
                  builder: (size) => _Preview(
                    image: image,
                    crop: crop,
                    fit: widget.fit,
                    overlayOpacity: widget.overlayOpacity,
                  ),
                ),
              ],
            );
          },
        ),
        const SizedBox(height: 8),
        Text(
          tr('settings-appearance-background-crop-help'),
          style: textTheme.bodySmall,
        ),
        const SizedBox(height: 8),
        OutlinedButton.icon(
          key: const ValueKey('reset-background-crop'),
          onPressed: crop == fullBackgroundCrop
              ? null
              : () => widget.onChanged(fullBackgroundCrop),
          icon: const Icon(Icons.crop_free),
          label: Text(tr('settings-appearance-background-crop-reset')),
        ),
      ],
    );
  }

  /// A titled box of [width] around content with the shape of [contentSize].
  Widget _pane({
    required String title,
    required double width,
    required Size contentSize,
    required Widget Function(Size size) builder,
  }) {
    final size = applyBoxFit(
      BoxFit.contain,
      contentSize,
      Size(width, _maxHeight),
    ).destination;
    return SizedBox(
      width: width,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(title, style: Theme.of(context).textTheme.labelLarge),
          const SizedBox(height: 8),
          SizedBox.fromSize(size: size, child: builder(size)),
        ],
      ),
    );
  }
}

/// The whole image with a frame around the crop. Dragging a corner resizes
/// the frame, dragging elsewhere moves it.
class _CropFrame extends StatefulWidget {
  const _CropFrame({
    required this.image,
    required this.crop,
    required this.size,
    required this.onDrag,
    required this.onDragEnd,
  });

  final ui.Image image;
  final Rect crop;
  final Size size;
  final ValueChanged<Rect> onDrag;
  final VoidCallback onDragEnd;

  @override
  State<_CropFrame> createState() => _CropFrameState();
}

class _CropFrameState extends State<_CropFrame> {
  static const double _cornerReach = 20;

  ({CropHandle handle, Offset position, Rect crop})? _drag;
  CropHandle _hovered = CropHandle.body;

  CropHandle _handleAt(Offset position) =>
      cropHandleAt(position, _frameOf(widget.crop, widget.size), _cornerReach);

  void _update(DragUpdateDetails details) {
    final drag = _drag;
    if (drag == null) return;
    // Measured from the start, so a drag past the edge does not shift the
    // frame under the pointer.
    final moved = details.localPosition - drag.position;
    widget.onDrag(
      dragCrop(
        drag.crop,
        drag.handle,
        Offset(moved.dx / widget.size.width, moved.dy / widget.size.height),
      ),
    );
  }

  void _end() {
    _drag = null;
    widget.onDragEnd();
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return MouseRegion(
      cursor: switch (_drag?.handle ?? _hovered) {
        CropHandle.body => SystemMouseCursors.move,
        CropHandle.topLeft ||
        CropHandle.bottomRight => SystemMouseCursors.resizeUpLeftDownRight,
        CropHandle.topRight ||
        CropHandle.bottomLeft => SystemMouseCursors.resizeUpRightDownLeft,
      },
      onHover: (event) {
        final handle = _handleAt(event.localPosition);
        if (handle != _hovered) setState(() => _hovered = handle);
      },
      child: RawGestureDetector(
        key: const ValueKey('background-crop-frame'),
        behavior: HitTestBehavior.opaque,
        gestures: {
          _ImmediatePanRecognizer:
              GestureRecognizerFactoryWithHandlers<_ImmediatePanRecognizer>(
                _ImmediatePanRecognizer.new,
                (recognizer) => recognizer
                  ..onStart = (details) {
                    _drag = (
                      handle: _handleAt(details.localPosition),
                      position: details.localPosition,
                      crop: widget.crop,
                    );
                  }
                  ..onUpdate = _update
                  ..onEnd = ((_) => _end())
                  ..onCancel = _end,
              ),
        },
        child: Stack(
          fit: StackFit.expand,
          children: [
            RawImage(
              image: widget.image,
              fit: BoxFit.fill,
              filterQuality: FilterQuality.medium,
            ),
            CustomPaint(
              painter: _CropFramePainter(
                crop: widget.crop,
                color: colors.primary,
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// Takes the drag as soon as the pointer is down, so the settings page does
/// not scroll instead on a touchscreen.
class _ImmediatePanRecognizer extends PanGestureRecognizer {
  @override
  void addAllowedPointer(PointerDownEvent event) {
    super.addAllowedPointer(event);
    resolve(GestureDisposition.accepted);
  }
}

Rect _frameOf(Rect crop, Size size) => Rect.fromLTRB(
  crop.left * size.width,
  crop.top * size.height,
  crop.right * size.width,
  crop.bottom * size.height,
);

class _CropFramePainter extends CustomPainter {
  const _CropFramePainter({required this.crop, required this.color});

  final Rect crop;
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final frame = _frameOf(crop, size);
    canvas.drawPath(
      Path()
        ..fillType = PathFillType.evenOdd
        ..addRect(Offset.zero & size)
        ..addRect(frame),
      Paint()..color = Colors.black.withValues(alpha: 0.6),
    );
    canvas.drawRect(
      frame.deflate(1),
      Paint()
        ..color = color
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2,
    );
    final corner = Paint()..color = color;
    for (final handle in CropHandle.values) {
      if (handle == CropHandle.body) continue;
      // Kept inside the frame so corners at the image's edge stay whole.
      canvas.drawRect(
        Rect.fromCenter(
          center: handle.positionOn(frame.deflate(5)),
          width: 10,
          height: 10,
        ),
        corner,
      );
    }
  }

  @override
  bool shouldRepaint(_CropFramePainter oldDelegate) =>
      oldDelegate.crop != crop || oldDelegate.color != color;
}

/// The workspace background in the shape of the window.
class _Preview extends StatelessWidget {
  const _Preview({
    required this.image,
    required this.crop,
    required this.fit,
    required this.overlayOpacity,
  });

  final ui.Image image;
  final Rect crop;
  final AppBackgroundFit fit;
  final double overlayOpacity;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return DecoratedBox(
      key: const ValueKey('background-crop-preview'),
      position: DecorationPosition.foreground,
      decoration: BoxDecoration(border: Border.all(color: colors.border)),
      child: ColoredBox(
        color: colors.surface,
        child: Stack(
          fit: StackFit.expand,
          children: [
            CroppedBackgroundImage(image: image, crop: crop, fit: fit),
            ColoredBox(color: Colors.black.withValues(alpha: overlayOpacity)),
          ],
        ),
      ),
    );
  }
}
