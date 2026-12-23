import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/input/cursor/cursor_gesture_controller.dart';

/// A surface that responds to cursor gestures through the app's
/// [CursorGestureController]. It only names the movement contracts it
/// handles; which devices produce them is up to the controller.
class CursorGestureRegion extends ConsumerWidget {
  const CursorGestureRegion({
    super.key,
    required this.child,
    this.onZoom,
    this.onSecondaryZoom,
    this.onScroll,
    this.onPan,
  });

  final Widget child;

  /// See [CursorGestureHandlers.onZoom].
  final ValueChanged<CursorZoom>? onZoom;

  /// See [CursorGestureHandlers.onSecondaryZoom].
  final ValueChanged<CursorZoom>? onSecondaryZoom;

  /// See [CursorGestureHandlers.onScroll].
  final ValueChanged<Offset>? onScroll;

  /// See [CursorGestureHandlers.onPan].
  final ValueChanged<Offset>? onPan;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final handlers = CursorGestureHandlers(
      onZoom: onZoom,
      onSecondaryZoom: onSecondaryZoom,
      onScroll: onScroll,
      onPan: onPan,
    );
    if (handlers.isEmpty) return child;
    return ref
        .watch(cursorGestureControllerProvider)
        .attach(handlers: handlers, child: child);
  }
}
