import 'package:flutter/gestures.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:karbeat/core/input/cursor/cursor_gesture_controller.dart';

/// Mouse wheel input: Ctrl+wheel zooms, Alt+wheel zooms the cross axis and
/// the plain wheel scrolls, sideways with Shift. Also takes the scale
/// signals some platforms send for Ctrl+wheel and pinches.
class WheelGestureController implements CursorGestureController {
  const WheelGestureController({this.zoomInStep = 1.1, this.zoomOutStep = 0.9});

  /// Zoom of one wheel step away from the user.
  final double zoomInStep;

  /// Zoom of one wheel step towards the user.
  final double zoomOutStep;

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
    return Listener(
      // Also over the surface's empty parts, without hiding what is
      // behind it.
      behavior: HitTestBehavior.translucent,
      onPointerSignal: (event) => _signal(event, handlers),
      child: child,
    );
  }

  void _signal(PointerSignalEvent event, CursorGestureHandlers handlers) {
    switch (event) {
      case PointerScaleEvent(:final scale, :final localPosition):
        handlers.onZoom?.call((scale: scale, focalPoint: localPosition));
      case PointerScrollEvent():
        _scroll(event, handlers);
      default:
        break;
    }
  }

  void _scroll(PointerScrollEvent event, CursorGestureHandlers handlers) {
    final keyboard = HardwareKeyboard.instance;
    final onZoom = handlers.onZoom;
    if (keyboard.isControlPressed && onZoom != null) {
      _zoom(event, onZoom);
      return;
    }
    final onSecondaryZoom = handlers.onSecondaryZoom;
    if (keyboard.isAltPressed && onSecondaryZoom != null) {
      _zoom(event, onSecondaryZoom);
      return;
    }
    // A held modifier asks for a zoom this surface does not take; the wheel
    // does not scroll it either.
    if (keyboard.isControlPressed || keyboard.isAltPressed) return;
    final onScroll = handlers.onScroll;
    if (onScroll == null) return;
    // Only the innermost surface that wants the wheel scrolls.
    GestureBinding.instance.pointerSignalResolver.register(event, (resolved) {
      if (resolved is! PointerScrollEvent) return;
      final delta = resolved.scrollDelta;
      // Mouse wheels only turn vertically; Shift sends the turn sideways.
      onScroll(
        keyboard.isShiftPressed
            ? Offset(delta.dx == 0 ? delta.dy : delta.dx, 0)
            : delta,
      );
    });
  }

  void _zoom(PointerScrollEvent event, ValueChanged<CursorZoom> onZoom) {
    final turn = event.scrollDelta.dy;
    if (turn == 0) return;
    onZoom((
      scale: turn > 0 ? zoomOutStep : zoomInStep,
      focalPoint: event.localPosition,
    ));
  }
}
