import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/input/cursor/touchpad_gesture_controller.dart';
import 'package:karbeat/core/input/cursor/touchscreen_gesture_controller.dart';
import 'package:karbeat/core/input/cursor/wheel_gesture_controller.dart';

/// A zoom request: [scale] above 1 zooms in, below 1 zooms out, around
/// [focalPoint] in the local coordinates of the gesture region.
typedef CursorZoom = ({double scale, Offset focalPoint});

/// What a surface does for each movement contract. A contract means the
/// same thing whatever device produced it, so a surface never knows whether
/// a zoom came from Ctrl+wheel, a touchpad pinch or a touchscreen pinch.
///
/// A contract left null is not handled by the surface; input that would
/// produce it passes on untouched.
@immutable
class CursorGestureHandlers {
  const CursorGestureHandlers({
    this.onZoom,
    this.onSecondaryZoom,
    this.onScroll,
    this.onPan,
  });

  /// Zoom along the surface's main axis, such as time.
  final ValueChanged<CursorZoom>? onZoom;

  /// Zoom along the cross axis, such as the piano roll's row height.
  final ValueChanged<CursorZoom>? onSecondaryZoom;

  /// Move the view by a scroll delta: positive moves the view right and
  /// down, as a wheel turned towards the user does.
  final ValueChanged<Offset>? onScroll;

  /// Drag the content with a pointer held down: the content follows the
  /// pointer, by this delta.
  final ValueChanged<Offset>? onPan;

  bool get isEmpty =>
      onZoom == null &&
      onSecondaryZoom == null &&
      onScroll == null &&
      onPan == null;
}

/// Recognises cursor gestures from raw input and reports them to a
/// surface's [CursorGestureHandlers].
///
/// This is the adapter contract: each implementation reads one kind of
/// input, keeps how it does so to itself, and reports movement contracts
/// only. Implementations are combined with [CompositeCursorGestureController]
/// and installed for the whole app through [cursorGestureControllerProvider];
/// a custom controller is added by overriding that provider.
///
/// One controller serves every surface at once, so it must not keep gesture
/// state itself: state that lasts for a gesture belongs in the widget that
/// [attach] returns.
abstract interface class CursorGestureController {
  /// Wraps [child] so the input over it reaches [handlers].
  Widget attach({
    required CursorGestureHandlers handlers,
    required Widget child,
  });
}

/// Several controllers over the same region; the first wraps the others, so
/// it sees each event first.
class CompositeCursorGestureController implements CursorGestureController {
  const CompositeCursorGestureController(this.controllers);

  final List<CursorGestureController> controllers;

  @override
  Widget attach({
    required CursorGestureHandlers handlers,
    required Widget child,
  }) {
    var wrapped = child;
    for (final controller in controllers.reversed) {
      wrapped = controller.attach(handlers: handlers, child: wrapped);
    }
    return wrapped;
  }
}

/// The controller the app uses unless the provider is overridden: mouse
/// wheels, touchpads and touchscreens.
const standardCursorGestureController = CompositeCursorGestureController([
  WheelGestureController(),
  TouchpadGestureController(),
  TouchscreenGestureController(),
]);

/// The cursor gesture controller of the whole app.
final cursorGestureControllerProvider = Provider<CursorGestureController>(
  (ref) => standardCursorGestureController,
);
