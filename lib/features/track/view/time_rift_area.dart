import 'dart:math' as math;

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/clip_placement_state.dart';
import 'package:karbeat/app/providers/time_rift_state.dart';
import 'package:karbeat/app/providers/workspace_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/track/services/timeline_pointer.dart';
import 'package:karbeat/shared/enums/global.dart';

/// Ticks of one 4/4 bar.
const int _barTicks = 960 * 4;

/// Opens a time rift with the Time Rift tool: the press picks where the
/// timeline tears, and dragging right pulls everything after it away.
///
/// It sits above the timeline rows, so a drag works from any clip, lane, or
/// empty space, and goes on when the row it started on scrolls out of view.
class TimeRiftArea extends ConsumerStatefulWidget {
  const TimeRiftArea({super.key, required this.child});

  final Widget child;

  @override
  ConsumerState<TimeRiftArea> createState() => _TimeRiftAreaState();
}

class _TimeRiftAreaState extends ConsumerState<TimeRiftArea> {
  int? _pointer;

  late final TimelineDragTracker _tracker = TimelineDragTracker(
    onMoved: (x, _) =>
        ref.read(timeRiftProvider.notifier).openTo(_snappedTickAt(x)),
  );

  /// The tick at the absolute timeline pixel [x], on the grid when snapping.
  int _snappedTickAt(double x) {
    final workspace = ref.read(workspaceStateProvider);
    final tick = math.max(0, (x * workspace.horizontalZoomLevel).round());
    return workspace.snapToGrid ? workspace.gridSize.snap(tick) : tick;
  }

  @override
  void dispose() {
    _tracker.stop();
    super.dispose();
  }

  void _onPointerDown(PointerDownEvent event) {
    if (_pointer != null || event.buttons != kPrimaryButton) return;
    if (ref.read(workspaceStateProvider).selectedTool !=
            ToolSelection.timeRift ||
        ref.read(clipPlacementProvider).isPlacing) {
      return;
    }
    final x = timelineXOf(context, event.position);
    if (x == null) return;
    if (ref.read(timeRiftProvider.notifier).start(_snappedTickAt(x))) {
      _pointer = event.pointer;
    }
  }

  void _onPointerMove(PointerMoveEvent event) {
    if (_pointer == event.pointer) _tracker.update(context, event.position);
  }

  void _onPointerUp(PointerUpEvent event) {
    if (_pointer != event.pointer) return;
    _pointer = null;
    _tracker.stop();
    ref.read(timeRiftProvider.notifier).finish();
  }

  void _onPointerCancel(PointerCancelEvent event) {
    if (_pointer != event.pointer) return;
    _pointer = null;
    _tracker.stop();
    ref.read(timeRiftProvider.notifier).cancel();
  }

  @override
  Widget build(BuildContext context) {
    return Listener(
      behavior: HitTestBehavior.translucent,
      onPointerDown: _onPointerDown,
      onPointerMove: _onPointerMove,
      onPointerUp: _onPointerUp,
      onPointerCancel: _onPointerCancel,
      child: widget.child,
    );
  }
}

/// The room being torn open, drawn over every row: a dark gap between two
/// edges, with its length in bars.
class TimeRiftOverlay extends ConsumerWidget {
  const TimeRiftOverlay({super.key, required this.scrollController});

  final ScrollController scrollController;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final rift = ref.watch(timeRiftProvider);
    if (rift == null) return const SizedBox.shrink();
    final zoom = ref.watch(
      workspaceStateProvider.select((s) => s.horizontalZoomLevel),
    );
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    // Two decimals at most: a sixteenth is 0.06 bars.
    final bars = (rift.length / _barTicks * 100).round() / 100;
    return IgnorePointer(
      child: CustomPaint(
        size: Size.infinite,
        painter: _TimeRiftPainter(
          scrollController: scrollController,
          zoom: zoom,
          rift: rift,
          fill: colors.surfaceContainerLowest.withValues(alpha: 0.7),
          edge: colors.primary,
          label: rift.length == 0
              ? null
              : tr('track-time-rift-length', {
                  'bars': bars == bars.roundToDouble() ? bars.round() : bars,
                }),
          labelStyle: (theme.textTheme.labelSmall ?? const TextStyle())
              .copyWith(color: colors.onPrimary),
          textDirection: Directionality.of(context),
        ),
      ),
    );
  }
}

class _TimeRiftPainter extends CustomPainter {
  _TimeRiftPainter({
    required this.scrollController,
    required this.zoom,
    required this.rift,
    required this.fill,
    required this.edge,
    required this.label,
    required this.labelStyle,
    required this.textDirection,
  }) : super(repaint: scrollController);

  final ScrollController scrollController;
  final double zoom;
  final TimeRift rift;
  final Color fill;
  final Color edge;
  final String? label;
  final TextStyle labelStyle;
  final TextDirection textDirection;

  @override
  void paint(Canvas canvas, Size size) {
    if (zoom <= 0) return;
    canvas.clipRect(Offset.zero & size);
    final scroll = scrollController.hasClients ? scrollController.offset : 0.0;
    final left = rift.at / zoom - scroll;
    final right = rift.end / zoom - scroll;

    canvas.drawRect(
      Rect.fromLTRB(left, 0, right, size.height),
      Paint()..color = fill,
    );
    final line = Paint()
      ..color = edge
      ..strokeWidth = 2;
    for (final x in {left, right}) {
      canvas.drawLine(Offset(x, 0), Offset(x, size.height), line);
    }

    final label = this.label;
    if (label == null) return;
    final text = TextPainter(
      text: TextSpan(text: label, style: labelStyle),
      textDirection: textDirection,
    )..layout();
    // Centred in the visible part of the gap, and beside it when too narrow.
    final visibleLeft = math.max(left, 0.0);
    final visibleRight = math.min(right, size.width);
    final width = text.width + 12;
    final x = visibleRight - visibleLeft >= width + 8
        ? (visibleLeft + visibleRight - width) / 2
        : math.min(right + 6, size.width - width);
    canvas.drawRRect(
      RRect.fromRectAndRadius(
        Rect.fromLTWH(x, 8, width, text.height + 6),
        const Radius.circular(4),
      ),
      Paint()..color = edge,
    );
    text.paint(canvas, Offset(x + 6, 11));
    text.dispose();
  }

  @override
  bool shouldRepaint(_TimeRiftPainter old) =>
      old.zoom != zoom ||
      old.rift != rift ||
      old.fill != fill ||
      old.edge != edge ||
      old.label != label ||
      old.labelStyle != labelStyle ||
      old.scrollController != scrollController;
}
