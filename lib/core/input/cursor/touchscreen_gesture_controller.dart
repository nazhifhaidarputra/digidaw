import 'package:flutter/gestures.dart';
import 'package:flutter/widgets.dart';
import 'package:karbeat/core/input/cursor/cursor_gesture_controller.dart';

/// Pointers pressed onto the surface: a two-finger pinch zooms, and one
/// finger, a mouse button or a stylus drags the content.
///
/// The pointers compete in the gesture arena, so drags of widgets inside the
/// region keep working. Touchpads are left to [TouchpadGestureController].
class TouchscreenGestureController implements CursorGestureController {
  const TouchscreenGestureController();

  static const devices = {
    PointerDeviceKind.touch,
    PointerDeviceKind.mouse,
    PointerDeviceKind.stylus,
    PointerDeviceKind.invertedStylus,
    PointerDeviceKind.unknown,
  };

  @override
  Widget attach({
    required CursorGestureHandlers handlers,
    required Widget child,
  }) {
    if (handlers.onZoom == null && handlers.onPan == null) return child;
    return _ScaleDetector(handlers: handlers, child: child);
  }
}

class _ScaleDetector extends StatefulWidget {
  const _ScaleDetector({required this.handlers, required this.child});

  final CursorGestureHandlers handlers;
  final Widget child;

  @override
  State<_ScaleDetector> createState() => _ScaleDetectorState();
}

class _ScaleDetectorState extends State<_ScaleDetector> {
  /// Scale at the last update; the recognizer reports the scale since the
  /// gesture, or its latest change of finger count, began.
  double _scale = 1;

  @override
  Widget build(BuildContext context) {
    return RawGestureDetector(
      behavior: HitTestBehavior.translucent,
      gestures: {
        _PressedPointerScaleRecognizer:
            GestureRecognizerFactoryWithHandlers<
              _PressedPointerScaleRecognizer
            >(
              () => _PressedPointerScaleRecognizer(
                debugOwner: this,
                supportedDevices: TouchscreenGestureController.devices,
              ),
              (recognizer) => recognizer
                ..onStart = _start
                ..onUpdate = _update,
            ),
      },
      child: widget.child,
    );
  }

  void _start(ScaleStartDetails details) => _scale = 1;

  void _update(ScaleUpdateDetails details) {
    final step = details.scale / _scale;
    _scale = details.scale;
    if (details.pointerCount > 1) {
      if (step != 1 && step.isFinite && step > 0) {
        widget.handlers.onZoom?.call((
          scale: step,
          focalPoint: details.localFocalPoint,
        ));
      }
      return;
    }
    widget.handlers.onPan?.call(details.focalPointDelta);
  }
}

/// A scale recognizer for pressed pointers only. The plain one also takes
/// touchpad gestures, whatever its supported devices, where a touchpad
/// pinch then competes in the arena with every drag inside the region.
class _PressedPointerScaleRecognizer extends ScaleGestureRecognizer {
  _PressedPointerScaleRecognizer({super.debugOwner, super.supportedDevices});

  @override
  bool isPointerPanZoomAllowed(PointerPanZoomStartEvent event) => false;
}
