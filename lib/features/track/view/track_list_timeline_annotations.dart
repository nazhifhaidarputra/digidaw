part of 'track_list_screen.dart';

const double _rulerHeight = 30;
const double _markerFlagHeight = 14;
const double _regionEdgeHitWidth = 8;

/// Where the punch region starts on the ruler, below the bar of the loop region.
const double _punchBandTop = 6;

/// Four beats, the length a loop gets when only one of its ends is picked.
const int _defaultLoopTicks = 960 * 4;

/// The loop region, moved by the time rift being dragged open.
final _shownLoopRegionProvider = Provider.autoDispose<UiLoopRegion?>((ref) {
  final region = ref.watch(loopRegionProvider);
  final rift = ref.watch(timeRiftProvider);
  if (region == null || rift == null) return region;
  return UiLoopRegion(
    startTick: rift.shift(region.startTick),
    endTick: rift.shiftEnd(region.endTick),
  );
});

/// The punch region, moved by the time rift being dragged open.
final _shownPunchRegionProvider = Provider.autoDispose<UiPunchRegion?>((ref) {
  final region = ref.watch(punchRegionProvider);
  final rift = ref.watch(timeRiftProvider);
  if (region == null || rift == null) return region;
  return UiPunchRegion(
    inTick: rift.shift(region.inTick),
    outTick: rift.shiftEnd(region.outTick),
  );
});

/// The cue markers, moved by the time rift being dragged open.
final _shownCueMarkersProvider = Provider.autoDispose<List<UiCueMarker>>((ref) {
  final markers = ref.watch(cueMarkersProvider);
  final rift = ref.watch(timeRiftProvider);
  if (rift == null) return markers;
  return [
    for (final marker in markers)
      marker.copyWith(tick: rift.shift(marker.tick)),
  ];
});

/// The timeline ruler with the song loop region, the punch region, and cue
/// markers on it.
///
/// Tapping or dragging seeks. Shift-dragging draws a loop region, and the edges
/// of both regions drag to resize them. Markers seek when tapped, move when dragged, and have a
/// menu on right click. Right clicking anywhere else opens the ruler menu.
class _TimelineRulerBar extends ConsumerStatefulWidget {
  final ScrollController scrollController;
  final double timelineWidth;
  final ScrollPhysics physics;
  final void Function(int ticks) onSeekTicks;

  const _TimelineRulerBar({
    required this.scrollController,
    required this.timelineWidth,
    required this.physics,
    required this.onSeekTicks,
  });

  @override
  ConsumerState<_TimelineRulerBar> createState() => _TimelineRulerBarState();
}

enum _RegionEdge { start, end }

/// The regions of the ruler with edges to drag.
enum _RulerRegion { loop, punch }

class _TimelineRulerBarState extends ConsumerState<_TimelineRulerBar> {
  /// Loop region shown while drawing or resizing it, before it is committed.
  (int, int)? _draftRegion;

  /// Punch region shown while resizing it, before it is committed.
  (int, int)? _draftPunch;
  int? _drawAnchorTick;
  double _edgeDragTicks = 0;

  /// Marker being dragged and where it is shown meanwhile.
  int? _draggedMarkerId;
  int _draftMarkerTick = 0;
  double _markerDragTicks = 0;

  double get _zoom => ref.read(workspaceStateProvider).horizontalZoomLevel;

  int _tickAt(double x) {
    final ticks = (x * _zoom).round();
    return _snap(ticks < 0 ? 0 : ticks);
  }

  int _snap(int ticks) => _snapTick(ticks, ref.read(workspaceStateProvider));

  TimelineNotifier get _timeline => ref.read(timelineProvider.notifier);

  // --------------------------------------------------------------------------
  // Ruler gestures: seek, or draw a loop region with shift held
  // --------------------------------------------------------------------------

  /// Whether the Select tool is drawing a range on the ruler.
  bool _isDrawingRange = false;

  /// Moves the end of a range drawn on the ruler to the pointer's absolute
  /// timeline position, and scrolls the timeline while it nears an edge.
  late final TimelineDragTracker _rangeTracker = TimelineDragTracker(
    onMoved: (x, _) {
      if (!_isDrawingRange) return;
      ref.read(rangeSelectProvider.notifier).update(math.max(0.0, x) * _zoom);
    },
  );

  @override
  void dispose() {
    _rangeTracker.stop();
    super.dispose();
  }

  void _endRulerRange() {
    _isDrawingRange = false;
    _rangeTracker.stop();
  }

  void _onPanStart(DragStartDetails details) {
    // With the Select tool the ruler selects a time range on every row.
    if (ref.read(workspaceStateProvider).selectedTool == ToolSelection.select &&
        !HardwareKeyboard.instance.isShiftPressed) {
      _isDrawingRange = true;
      ref
          .read(rangeSelectProvider.notifier)
          .startAllRows(math.max(0.0, details.localPosition.dx) * _zoom);
      return;
    }
    if (HardwareKeyboard.instance.isShiftPressed) {
      final tick = _tickAt(details.localPosition.dx);
      setState(() {
        _drawAnchorTick = tick;
        _draftRegion = (tick, tick);
      });
      return;
    }
    if (_isRangeSelectTool) return;
    widget.onSeekTicks(_tickAt(details.localPosition.dx));
  }

  bool get _isRangeSelectTool =>
      ref.read(workspaceStateProvider).selectedTool == ToolSelection.select;

  void _onPanUpdate(DragUpdateDetails details) {
    if (_isDrawingRange) {
      _rangeTracker.update(context, details.globalPosition);
      return;
    }
    final anchor = _drawAnchorTick;
    final tick = _tickAt(details.localPosition.dx);
    if (anchor == null) {
      if (!_isRangeSelectTool) widget.onSeekTicks(tick);
      return;
    }
    setState(
      () => _draftRegion = (math.min(anchor, tick), math.max(anchor, tick)),
    );
  }

  void _onPanEnd(DragEndDetails _) {
    if (_isDrawingRange) {
      _endRulerRange();
      ref.read(rangeSelectProvider.notifier).finish();
      return;
    }
    final draft = _draftRegion;
    final drawing = _drawAnchorTick != null;
    setState(() {
      _drawAnchorTick = null;
      _draftRegion = null;
    });
    if (drawing && draft != null && draft.$2 > draft.$1) {
      _timeline.setLoopRegion(draft.$1, draft.$2);
    }
  }

  // --------------------------------------------------------------------------
  // Region edges
  // --------------------------------------------------------------------------

  (int, int)? _draftOf(_RulerRegion kind) => switch (kind) {
    _RulerRegion.loop => _draftRegion,
    _RulerRegion.punch => _draftPunch,
  };

  void _setDraft(_RulerRegion kind, (int, int)? draft) {
    setState(() {
      switch (kind) {
        case _RulerRegion.loop:
          _draftRegion = draft;
        case _RulerRegion.punch:
          _draftPunch = draft;
      }
    });
  }

  void _onEdgeDragStart(
    _RulerRegion kind,
    (int, int) region,
    _RegionEdge edge,
  ) {
    _edgeDragTicks = switch (edge) {
      _RegionEdge.start => region.$1.toDouble(),
      _RegionEdge.end => region.$2.toDouble(),
    };
    _setDraft(kind, region);
  }

  void _onEdgeDragUpdate(
    _RulerRegion kind,
    _RegionEdge edge,
    DragUpdateDetails details,
  ) {
    final draft = _draftOf(kind);
    if (draft == null) return;
    _edgeDragTicks = math.max(0, _edgeDragTicks + details.delta.dx * _zoom);
    final tick = _snap(_edgeDragTicks.round());
    _setDraft(kind, switch (edge) {
      _RegionEdge.start => (math.min(tick, draft.$2 - 1), draft.$2),
      _RegionEdge.end => (draft.$1, math.max(tick, draft.$1 + 1)),
    });
  }

  void _onEdgeDragEnd(_RulerRegion kind) {
    final draft = _draftOf(kind);
    _setDraft(kind, null);
    if (draft == null) return;
    switch (kind) {
      case _RulerRegion.loop:
        _timeline.setLoopRegion(draft.$1, draft.$2);
      case _RulerRegion.punch:
        _timeline.setPunchRegion(draft.$1, draft.$2);
    }
  }

  /// Drag handles on both edges of [region], from [top] down.
  List<Widget> _edgeHandles(
    _RulerRegion kind,
    (int, int) region,
    double Function(int tick) xOf, {
    double top = 0,
  }) => [
    for (final edge in _RegionEdge.values)
      Positioned(
        key: ValueKey((kind, edge)),
        left:
            xOf(switch (edge) {
              _RegionEdge.start => region.$1,
              _RegionEdge.end => region.$2,
            }) -
            _regionEdgeHitWidth / 2,
        width: _regionEdgeHitWidth,
        top: top,
        bottom: 0,
        child: MouseRegion(
          cursor: SystemMouseCursors.resizeLeftRight,
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onHorizontalDragStart: (_) => _onEdgeDragStart(kind, region, edge),
            onHorizontalDragUpdate: (details) =>
                _onEdgeDragUpdate(kind, edge, details),
            onHorizontalDragEnd: (_) => _onEdgeDragEnd(kind),
            onHorizontalDragCancel: () => _setDraft(kind, null),
          ),
        ),
      ),
  ];

  // --------------------------------------------------------------------------
  // Markers
  // --------------------------------------------------------------------------

  void _onMarkerDragStart(UiCueMarker marker) {
    setState(() {
      _draggedMarkerId = marker.id;
      _draftMarkerTick = marker.tick;
      _markerDragTicks = marker.tick.toDouble();
    });
  }

  void _onMarkerDragUpdate(DragUpdateDetails details) {
    _markerDragTicks = math.max(0, _markerDragTicks + details.delta.dx * _zoom);
    setState(() => _draftMarkerTick = _snap(_markerDragTicks.round()));
  }

  void _onMarkerDragEnd(UiCueMarker marker) {
    final tick = _draftMarkerTick;
    setState(() => _draggedMarkerId = null);
    if (tick != marker.tick) _timeline.moveCueMarker(marker, tick);
  }

  Future<void> _showMarkerMenu(UiCueMarker marker) {
    return showDawContextMenu(
      context: context,
      title: marker.name,
      actions: [
        DawContextAction(
          title: tr('common-rename'),
          icon: Icons.edit,
          onTap: () async {
            final name = await showRenameDialog(
              context,
              title: tr('track-rename-cue-marker'),
              label: tr('track-marker-name'),
              currentName: marker.name,
            );
            if (name != null) await _timeline.renameCueMarker(marker, name);
          },
        ),
        DawContextAction(
          title: tr('track-change-color'),
          icon: Icons.color_lens,
          onTap: () async {
            final color = await showColorPickerDialog(
              context,
              marker.color.fromRGBorRGBAtoColor(),
              title: tr('track-cue-marker-color'),
            );
            if (color != null) await _timeline.recolorCueMarker(marker, color);
          },
        ),
        DawContextAction(
          title: tr('common-delete'),
          icon: Icons.delete,
          isDestructive: true,
          onTap: () => _timeline.removeCueMarker(marker),
        ),
      ],
    );
  }

  // --------------------------------------------------------------------------
  // Ruler menu
  // --------------------------------------------------------------------------

  Future<void> _showRulerMenu(double x) {
    final tick = _tickAt(x);
    final region = ref.read(loopRegionProvider);
    final punch = ref.read(punchRegionProvider);
    // The kept time range, when the menu opens on it.
    final timeRange = ref.read(rangeSelectProvider).timeRange;
    final clickedRange = timeRange != null && timeRange.contains(x * _zoom)
        ? timeRange
        : null;
    final spans = ref.read(trackListStateProvider.notifier).selectionSpans();
    final selectionSpan = spans.isEmpty
        ? null
        : _ClipTickRange(
            spans.map((span) => span.$1).reduce(math.min),
            spans.map((span) => span.$2).reduce(math.max),
          );

    return showDawContextMenu(
      context: context,
      title: tr('track-timeline'),
      actions: [
        if (clickedRange != null)
          DawContextAction(
            title: tr('track-make-range-loop-region'),
            icon: Icons.loop,
            onTap: () =>
                _timeline.setLoopRegion(clickedRange.start, clickedRange.end),
          ),
        DawContextAction(
          title: tr('track-add-cue-marker-here'),
          icon: Icons.bookmark_add,
          onTap: () => _timeline.addCueMarker(tick),
        ),
        DawContextAction(
          title: tr('track-set-loop-start-here'),
          icon: Icons.first_page,
          onTap: () => _timeline.setLoopRegion(
            tick,
            region != null && region.endTick > tick
                ? region.endTick
                : tick + _defaultLoopTicks,
          ),
        ),
        DawContextAction(
          title: tr('track-set-loop-end-here'),
          icon: Icons.last_page,
          onTap: () => _timeline.setLoopRegion(
            region != null && region.startTick < tick
                ? region.startTick
                : math.max(0, tick - _defaultLoopTicks),
            math.max(tick, 1),
          ),
        ),
        if (selectionSpan != null)
          DawContextAction(
            title: tr('track-loop-selected-clips'),
            icon: Icons.select_all,
            onTap: () =>
                _timeline.setLoopRegion(selectionSpan.start, selectionSpan.end),
          ),
        DawContextAction(
          title: tr('track-punch-in-here'),
          icon: MdiIcons.recordRec,
          onTap: () => _timeline.setPunchRegion(
            tick,
            punch != null && punch.outTick > tick
                ? punch.outTick
                : tick + _defaultLoopTicks,
          ),
        ),
        DawContextAction(
          title: tr('track-punch-out-here'),
          icon: Icons.stop_circle_outlined,
          onTap: () => _timeline.setPunchRegion(
            punch != null && punch.inTick < tick
                ? punch.inTick
                : math.max(0, tick - _defaultLoopTicks),
            math.max(tick, 1),
          ),
        ),
        if (clickedRange != null)
          DawContextAction(
            title: tr('track-punch-range'),
            icon: MdiIcons.recordRec,
            onTap: () =>
                _timeline.setPunchRegion(clickedRange.start, clickedRange.end),
          ),
        if (region != null)
          DawContextAction(
            title: tr('track-punch-loop-region'),
            icon: MdiIcons.recordRec,
            onTap: () =>
                _timeline.setPunchRegion(region.startTick, region.endTick),
          ),
        if (punch != null)
          DawContextAction(
            title: tr('track-clear-punch-region'),
            icon: Icons.clear,
            onTap: _timeline.clearPunchRegion,
          ),
        if (region != null) ...[
          DawContextAction(
            title: tr('track-clear-loop-region'),
            icon: Icons.clear,
            onTap: _timeline.clearLoopRegion,
          ),
          DawContextAction(
            title: tr('track-export-loop-region'),
            icon: Icons.ios_share,
            onTap: () {
              ref
                  .read(exportProjectProvider.notifier)
                  .updateRangeMode(ExportRangeMode.loopRegion);
              ref.read(workspaceStateProvider.notifier).openExportPanel();
            },
          ),
          DawContextAction(
            title: tr('track-bounce-loop-region-to-new'),
            icon: Icons.graphic_eq,
            onTap: _timeline.bounceLoopRegion,
          ),
        ],
      ],
    );
  }

  // --------------------------------------------------------------------------
  // Build
  // --------------------------------------------------------------------------

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final zoom = ref.watch(
      workspaceStateProvider.select((s) => s.horizontalZoomLevel),
    );
    final isLooping = ref.watch(
      transportProvider.select((s) => s.value?.isLooping ?? false),
    );
    final isPunching = ref.watch(
      transportProvider.select((s) => s.value?.isPunching ?? false),
    );
    // Shown where an open time rift moves them.
    final savedRegion = ref.watch(_shownLoopRegionProvider);
    final savedPunch = ref.watch(_shownPunchRegionProvider);
    final punch =
        _draftPunch ??
        (savedPunch == null ? null : (savedPunch.inTick, savedPunch.outTick));
    final markers = ref.watch(_shownCueMarkersProvider);
    final timeRange = ref.watch(rangeSelectProvider.select((s) => s.timeRange));
    final region =
        _draftRegion ??
        (savedRegion == null
            ? null
            : (savedRegion.startTick, savedRegion.endTick));
    double xOf(int tick) => zoom <= 0 ? 0 : tick / zoom;

    return Container(
      height: _rulerHeight,
      color: colors.surfaceContainer,
      width: double.infinity,
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        controller: widget.scrollController,
        physics: widget.physics,
        child: SizedBox(
          width: widget.timelineWidth,
          height: _rulerHeight,
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTapDown: (details) {
              if (HardwareKeyboard.instance.isShiftPressed) return;
              // The Range Select tool uses the ruler to pick time, not to seek.
              if (_isRangeSelectTool) return;
              widget.onSeekTicks(_tickAt(details.localPosition.dx));
            },
            // A double click on the kept time range clears it.
            onDoubleTapDown: (details) {
              final timeRange = ref.read(rangeSelectProvider).timeRange;
              if (timeRange == null ||
                  !timeRange.contains(details.localPosition.dx * _zoom)) {
                return;
              }
              ref.read(rangeSelectProvider.notifier).clearTimeRange();
            },
            // Touch screens open the ruler menu with a long press.
            onLongPressStart: (details) =>
                _showRulerMenu(details.localPosition.dx),
            onPanStart: _onPanStart,
            onPanCancel: () {
              if (!_isDrawingRange) return;
              _endRulerRange();
              ref.read(rangeSelectProvider.notifier).cancel();
            },
            // Throttled by the TransportNotifier's seekTo queue implementation
            onPanUpdate: _onPanUpdate,
            onPanEnd: _onPanEnd,
            onSecondaryTapUp: (details) =>
                _showRulerMenu(details.localPosition.dx),
            child: Stack(
              clipBehavior: Clip.hardEdge,
              children: [
                Positioned.fill(
                  child: _TimelineRuler(
                    scrollController: widget.scrollController,
                    sampleRate:
                        ref.read(transportProvider).value?.sampleRate ?? 48000,
                  ),
                ),
                if (timeRange != null)
                  Positioned(
                    left: xOf(timeRange.start),
                    width: xOf(timeRange.end) - xOf(timeRange.start),
                    top: 0,
                    bottom: 0,
                    child: IgnorePointer(
                      child: _TimeRangeBand(color: colors.secondary),
                    ),
                  ),
                if (region != null && region.$2 > region.$1) ...[
                  Positioned(
                    left: xOf(region.$1),
                    width: xOf(region.$2) - xOf(region.$1),
                    top: 0,
                    bottom: 0,
                    child: IgnorePointer(
                      child: _RegionBand(
                        color: colors.primary,
                        isActive: isLooping,
                      ),
                    ),
                  ),
                  if (_drawAnchorTick == null && savedRegion != null)
                    ..._edgeHandles(_RulerRegion.loop, region, xOf),
                ],
                if (punch != null) ...[
                  Positioned(
                    left: xOf(punch.$1),
                    width: xOf(punch.$2) - xOf(punch.$1),
                    top: _punchBandTop,
                    bottom: 0,
                    child: IgnorePointer(
                      child: _RegionBand(
                        color: colors.error,
                        isActive: isPunching,
                      ),
                    ),
                  ),
                  // Below the loop bar, so equal regions keep their own edges.
                  ..._edgeHandles(
                    _RulerRegion.punch,
                    punch,
                    xOf,
                    top: _punchBandTop + 4,
                  ),
                ],
                for (final marker in markers)
                  Positioned(
                    left: xOf(
                      marker.id == _draggedMarkerId
                          ? _draftMarkerTick
                          : marker.tick,
                    ),
                    top: _rulerHeight - _markerFlagHeight,
                    height: _markerFlagHeight,
                    child: _CueMarkerFlag(
                      marker: marker,
                      onTap: () => widget.onSeekTicks(marker.tick),
                      onDragStart: () => _onMarkerDragStart(marker),
                      onDragUpdate: _onMarkerDragUpdate,
                      onDragEnd: () => _onMarkerDragEnd(marker),
                      onMenu: () => _showMarkerMenu(marker),
                    ),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// The time range kept by the Range Select tool: a tinted band with a bar
/// along its bottom, so it reads apart from the loop region above it.
class _TimeRangeBand extends StatelessWidget {
  final Color color;

  const _TimeRangeBand({required this.color});

  @override
  Widget build(BuildContext context) {
    return DecoratedBox(
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.22),
        border: Border(
          bottom: BorderSide(color: color, width: 3),
          left: BorderSide(color: color.withValues(alpha: 0.8)),
          right: BorderSide(color: color.withValues(alpha: 0.8)),
        ),
      ),
    );
  }
}

/// Loop or punch region on the ruler: a tinted band with a bar along its top,
/// dimmed while looping or punching is off.
class _RegionBand extends StatelessWidget {
  final Color color;
  final bool isActive;

  const _RegionBand({required this.color, required this.isActive});

  @override
  Widget build(BuildContext context) {
    final strength = isActive ? 1.0 : 0.4;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.18 * strength),
        border: Border(
          top: BorderSide(color: color.withValues(alpha: strength), width: 4),
          left: BorderSide(color: color.withValues(alpha: 0.8 * strength)),
          right: BorderSide(color: color.withValues(alpha: 0.8 * strength)),
        ),
      ),
    );
  }
}

/// A cue marker's flag: its name on its color, left edge on its position.
class _CueMarkerFlag extends StatelessWidget {
  final UiCueMarker marker;
  final VoidCallback onTap;
  final VoidCallback onDragStart;
  final GestureDragUpdateCallback onDragUpdate;
  final VoidCallback onDragEnd;
  final VoidCallback onMenu;

  const _CueMarkerFlag({
    required this.marker,
    required this.onTap,
    required this.onDragStart,
    required this.onDragUpdate,
    required this.onDragEnd,
    required this.onMenu,
  });

  @override
  Widget build(BuildContext context) {
    final color = marker.color.fromRGBorRGBAtoColor();
    final textColor =
        ThemeData.estimateBrightnessForColor(color) == Brightness.dark
        ? Colors.white
        : Colors.black;
    return Tooltip(
      message: '${marker.name}\n${tr('track-marker-tooltip')}',
      waitDuration: const Duration(milliseconds: 600),
      child: MouseRegion(
        cursor: SystemMouseCursors.click,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: onTap,
          onHorizontalDragStart: (_) => onDragStart(),
          onHorizontalDragUpdate: onDragUpdate,
          onHorizontalDragEnd: (_) => onDragEnd(),
          onSecondaryTap: onMenu,
          onLongPress: onMenu,
          child: Container(
            constraints: const BoxConstraints(maxWidth: 120),
            padding: const EdgeInsets.symmetric(horizontal: 4),
            decoration: BoxDecoration(
              color: color,
              borderRadius: const BorderRadius.only(
                topRight: Radius.circular(3),
                bottomRight: Radius.circular(3),
              ),
            ),
            child: Text(
              marker.name,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(color: textColor, fontSize: 9, height: 1.4),
            ),
          ),
        ),
      ),
    );
  }
}

/// Loop edges, punch edges, and cue marker lines drawn through the track area.
class _TimelineAnnotationLines extends ConsumerWidget {
  final ScrollController scrollController;

  const _TimelineAnnotationLines({required this.scrollController});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final colors = Theme.of(context).colorScheme;
    final zoom = ref.watch(
      workspaceStateProvider.select((s) => s.horizontalZoomLevel),
    );
    final isLooping = ref.watch(
      transportProvider.select((s) => s.value?.isLooping ?? false),
    );
    final isPunching = ref.watch(
      transportProvider.select((s) => s.value?.isPunching ?? false),
    );
    final region = ref.watch(_shownLoopRegionProvider);
    final punch = ref.watch(_shownPunchRegionProvider);
    final markers = ref.watch(_shownCueMarkersProvider);
    final timeRange = ref.watch(rangeSelectProvider.select((s) => s.timeRange));
    if (region == null &&
        punch == null &&
        markers.isEmpty &&
        timeRange == null) {
      return const SizedBox.shrink();
    }

    return IgnorePointer(
      child: RepaintBoundary(
        child: CustomPaint(
          size: Size.infinite,
          painter: _TimelineAnnotationPainter(
            scrollController: scrollController,
            zoom: zoom,
            region: region,
            timeRange: timeRange,
            timeRangeColor: colors.secondary,
            loopColor: colors.primary.withValues(alpha: isLooping ? 1 : 0.4),
            punch: punch,
            punchColor: colors.error.withValues(alpha: isPunching ? 1 : 0.4),
            markers: [
              for (final marker in markers)
                (marker.tick, marker.color.fromRGBorRGBAtoColor()),
            ],
          ),
        ),
      ),
    );
  }
}

class _TimelineAnnotationPainter extends CustomPainter {
  final ScrollController scrollController;
  final double zoom;
  final UiLoopRegion? region;
  final TickSpan? timeRange;
  final Color timeRangeColor;
  final Color loopColor;
  final UiPunchRegion? punch;
  final Color punchColor;
  final List<(int, Color)> markers;

  _TimelineAnnotationPainter({
    required this.scrollController,
    required this.zoom,
    required this.region,
    required this.timeRange,
    required this.timeRangeColor,
    required this.loopColor,
    required this.punch,
    required this.punchColor,
    required this.markers,
  }) : super(repaint: scrollController);

  @override
  void paint(Canvas canvas, Size size) {
    if (zoom <= 0) return;
    final scroll = scrollController.hasClients ? scrollController.offset : 0.0;
    double xOf(int tick) => tick / zoom - scroll;

    final timeRange = this.timeRange;
    if (timeRange != null) {
      canvas.drawRect(
        Rect.fromLTRB(xOf(timeRange.start), 0, xOf(timeRange.end), size.height),
        Paint()..color = timeRangeColor.withValues(alpha: 0.08),
      );
    }

    void drawRegion(double start, double end, Color color) {
      canvas.drawRect(
        Rect.fromLTRB(start, 0, end, size.height),
        Paint()..color = color.withValues(alpha: color.a * 0.06),
      );
      final edge = Paint()
        ..color = color.withValues(alpha: color.a * 0.7)
        ..strokeWidth = 1;
      canvas.drawLine(Offset(start, 0), Offset(start, size.height), edge);
      canvas.drawLine(Offset(end, 0), Offset(end, size.height), edge);
    }

    final region = this.region;
    if (region != null) {
      drawRegion(xOf(region.startTick), xOf(region.endTick), loopColor);
    }
    final punch = this.punch;
    if (punch != null) {
      drawRegion(xOf(punch.inTick), xOf(punch.outTick), punchColor);
    }

    for (final (tick, color) in markers) {
      final x = xOf(tick);
      if (x < -1 || x > size.width + 1) continue;
      canvas.drawLine(
        Offset(x, 0),
        Offset(x, size.height),
        Paint()
          ..color = color.withValues(alpha: 0.55)
          ..strokeWidth = 1,
      );
    }
  }

  @override
  bool shouldRepaint(covariant _TimelineAnnotationPainter oldDelegate) {
    return oldDelegate.zoom != zoom ||
        oldDelegate.region != region ||
        oldDelegate.timeRange != timeRange ||
        oldDelegate.timeRangeColor != timeRangeColor ||
        oldDelegate.loopColor != loopColor ||
        oldDelegate.punch != punch ||
        oldDelegate.punchColor != punchColor ||
        !listEquals(oldDelegate.markers, markers) ||
        oldDelegate.scrollController != scrollController;
  }
}
