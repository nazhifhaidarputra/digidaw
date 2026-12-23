import 'dart:math' show pow;

import 'package:flutter/gestures.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:karbeat/core/input/cursor/cursor_gesture_controller.dart';

/// Laptop touchpad input, which arrives as pan and zoom gestures rather than
/// wheel events: a pinch zooms (the cross axis with Alt), a two-finger
/// scroll scrolls, and a two-finger scroll with Ctrl or Alt zooms like the
/// wheel does.
class TouchpadGestureController implements CursorGestureController {
  const TouchpadGestureController({
    this.zoomStep = 1.1,
    this.scrollPerZoomStep = 40,
  });

  /// Zoom of [scrollPerZoomStep] logical pixels of two-finger scrolling
  /// with Ctrl or Alt held.
  final double zoomStep;
  final double scrollPerZoomStep;

  @override
  Widget attach({
    required CursorGestureHandlers handlers,
    required Widget child,
  }) {
    if (handlers.onZoom == null &&
        handlers.onSecondaryZoom == null &&
        handlers.onScroll == null) {
      return child;
    }
    return _TouchpadListener(
      controller: this,
      handlers: handlers,
      child: child,
    );
  }
}

class _TouchpadListener extends StatefulWidget {
  const _TouchpadListener({
    required this.controller,
    required this.handlers,
    required this.child,
  });

  final TouchpadGestureController controller;
  final CursorGestureHandlers handlers;
  final Widget child;

  @override
  State<_TouchpadListener> createState() => _TouchpadListenerState();
}

class _TouchpadListenerState extends State<_TouchpadListener> {
  /// Scale of the running gesture at its last update; the platform reports
  /// the scale since the gesture began.
  double _scale = 1;

  @override
  Widget build(BuildContext context) {
    return Listener(
      // Also over the surface's empty parts, without hiding what is
      // behind it.
      behavior: HitTestBehavior.translucent,
      onPointerPanZoomStart: (_) => _scale = 1,
      onPointerPanZoomUpdate: _update,
      child: widget.child,
    );
  }

  void _update(PointerPanZoomUpdateEvent event) {
    final handlers = widget.handlers;
    final keyboard = HardwareKeyboard.instance;
    final step = event.scale / _scale;
    _scale = event.scale;
    if (step != 1 && step.isFinite && step > 0) {
      final onSecondaryZoom = handlers.onSecondaryZoom;
      final zoom = keyboard.isAltPressed && onSecondaryZoom != null
          ? onSecondaryZoom
          : handlers.onZoom;
      zoom?.call((scale: step, focalPoint: event.localPosition));
      // The fingers drift while pinching; that is not a scroll.
      return;
    }

    // Fingers moving up scroll the view down, as on a wheel.
    final delta = -event.localPanDelta;
    if (delta == Offset.zero) return;
    final onZoom = handlers.onZoom;
    if (keyboard.isControlPressed && onZoom != null) {
      _zoom(delta, event.localPosition, onZoom);
      return;
    }
    final onSecondaryZoom = handlers.onSecondaryZoom;
    if (keyboard.isAltPressed && onSecondaryZoom != null) {
      _zoom(delta, event.localPosition, onSecondaryZoom);
      return;
    }
    if (keyboard.isControlPressed || keyboard.isAltPressed) return;
    handlers.onScroll?.call(delta);
  }

  /// Zooms in for scrolling up, like the wheel.
  void _zoom(Offset delta, Offset focalPoint, ValueChanged<CursorZoom> zoom) {
    if (delta.dy == 0) return;
    final controller = widget.controller;
    final scale = pow(
      controller.zoomStep,
      -delta.dy / controller.scrollPerZoomStep,
    ).toDouble();
    zoom((scale: scale, focalPoint: focalPoint));
  }
}
