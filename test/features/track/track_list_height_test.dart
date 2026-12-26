import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/background_jobs_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/track_group_state.dart';
import 'package:karbeat/app/providers/transport_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/track/view/track_group_header.dart';
import 'package:karbeat/features/track/view/track_header.dart';
import 'package:karbeat/features/track/view/track_height_control.dart';
import 'package:karbeat/features/track/view/track_list_screen.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/track_group.dart';
import 'package:karbeat/src/rust/frb_generated.dart';
import 'package:mocktail/mocktail.dart';

class _MockDawContext extends Mock implements DawContext {}

class _MockRustLibApi extends Mock implements RustLibApi {}

const _channel = UiMixerChannel(
  volume: 0,
  pan: 0,
  mute: false,
  solo: false,
  invertedPhase: false,
  effects: [],
);

const _trackCount = 30;

class _ProjectNotifier extends ProjectNotifier {
  final DawContext context = _MockDawContext();

  @override
  DawContext get dawContext => context;

  @override
  Future<ApplicationDataStore> build() async => ApplicationDataStore(
    metadata: const UiProjectMetadata(
      name: '',
      author: '',
      description: '',
      genre: '',
      version: '',
      createdAt: '',
    ),
    transport: const UiTransportState(bpm: 120, timeSignature: (4, 4)),
    hardwareConfig: const UiAudioHardwareConfig(
      selectedInputDevice: '',
      selectedOutputDevice: '',
      sampleRate: 48000,
      bufferSize: 1024,
      cpuLoad: 0,
    ),
    tracks: IMap({
      for (var id = 1; id <= _trackCount; id++)
        id: UiTrack(
          id: id,
          name: 'Track $id',
          color: '#345678',
          trackType: UiTrackType.audio,
          clips: const [],
          orderIdx: id - 1,
          input: const UiTrackInput(
            firstChannel: 0,
            channels: 2,
            monitor: false,
          ),
        ),
    }),
    generators: const IMapConst({}),
    patterns: const IMapConst<int, UiPattern>({}),
    mixer: UiMixerState.raw(
      channels: {for (var id = 1; id <= _trackCount; id++) id: _channel},
      masterBus: _channel,
      buses: const {},
      routing: const [],
    ),
    modulationLinks: const IMapConst<int, ModulationLinkDto>({}),
    automationPool: const IMapConst<int, AutomationLaneDto>({}),
    modulationSources: const IMapConst<int, ModulationSourceDto>({}),
  );
}

class _TransportNotifier extends TransportNotifier {
  @override
  Future<TransportStateData> build() async => const TransportStateData(
    state: UiTransportState(bpm: 120, timeSignature: (4, 4)),
    sampleRate: 48000,
  );
}

class _BackgroundJobsNotifier extends BackgroundJobsNotifier {
  @override
  BackgroundJobsState build() => const BackgroundJobsState();
}

void main() {
  final api = _MockRustLibApi();

  setUpAll(() {
    registerFallbackValue(_MockDawContext());
    when(
      () => api.crateApiWaveformGetWaveformHandlesForTrack(
        ctx: any(named: 'ctx'),
        trackId: any(named: 'trackId'),
      ),
    ).thenReturn(const {});
    RustLib.initMock(api: api);
  });

  late ProviderContainer container;

  Future<void> pumpScreen(WidgetTester tester) async {
    tester.view.physicalSize = const Size(1400, 800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    container = ProviderContainer(
      overrides: [
        projectProvider.overrideWith(_ProjectNotifier.new),
        transportProvider.overrideWith(_TransportNotifier.new),
        backgroundJobsProvider.overrideWith(_BackgroundJobsNotifier.new),
        transportPositionStreamProvider.overrideWith(
          (ref) => const Stream.empty(),
        ),
      ],
    );
    addTearDown(container.dispose);
    await container.read(projectProvider.future);
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const MaterialApp(home: Scaffold(body: TrackListScreen())),
      ),
    );
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 100));
  }

  Rect rowOf(WidgetTester tester, int trackId) => tester.getRect(
    find.byWidgetPredicate(
      (widget) => widget is TrackHeader && widget.trackId == trackId,
    ),
  );

  /// The visible row holding [y].
  int trackAt(WidgetTester tester, double y) => tester
      .widgetList<TrackHeader>(find.byType(TrackHeader))
      .firstWhere((header) {
        final rect = rowOf(tester, header.trackId);
        return rect.top <= y && y < rect.bottom;
      })
      .trackId;

  testWidgets('Alt and the wheel scale every track around the pointer', (
    tester,
  ) async {
    await pumpScreen(tester);
    expect(tester.takeException(), isNull);
    final header = tester.getCenter(find.byType(TrackHeader).first);
    final pointer = TestPointer(1, PointerDeviceKind.mouse);

    // Scroll far enough that rows above were laid out and dropped.
    for (final target in [Offset(header.dx, 400), const Offset(900, 400)]) {
      pointer.hover(target);
      await tester.sendEventToBinding(pointer.scroll(const Offset(0, 700)));
      await tester.pump();
      final focused = trackAt(tester, 400);
      final before = rowOf(tester, focused);

      await tester.sendKeyDownEvent(LogicalKeyboardKey.altLeft);
      await tester.pump();
      await tester.sendEventToBinding(pointer.scroll(const Offset(0, -100)));
      await tester.pump();
      await tester.sendKeyUpEvent(LogicalKeyboardKey.altLeft);
      await tester.pump();

      final after = rowOf(tester, focused);
      expect(after.height, greaterThan(before.height));
      expect(
        (400 - after.top) / after.height,
        closeTo((400 - before.top) / before.height, 0.01),
      );
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('the toolbar slider scales every track and resets', (
    tester,
  ) async {
    await pumpScreen(tester);
    final control = tester.getRect(find.byType(TrackHeightControl));
    final original = rowOf(tester, 1).height;

    // Rightmost in the toolbar.
    expect(control.right, greaterThan(1400 - 20));

    await tester.tapAt(
      tester.getRect(find.byType(Slider).last).centerRight -
          const Offset(20, 0),
    );
    await tester.pump();
    expect(rowOf(tester, 1).height, greaterThan(original));

    await tester.tap(find.byTooltip(tr('track-height-reset')));
    await tester.pump();
    expect(rowOf(tester, 1).height, original);
  });

  /// Puts tracks 2 and 3 into a group.
  Future<void> groupTracks(WidgetTester tester) async {
    final tracks = container.read(projectProvider).requireValue.tracks;
    container.read(projectProvider.notifier)
      ..setTrackGroups(const {
        9: UiTrackGroup(
          id: 9,
          name: 'Drums',
          color: '#804020',
          mute: false,
          solo: false,
        ),
      })
      ..upsertTracksBulk({
        for (final id in [2, 3]) id: tracks[id]!.copyWith(groupId: 9),
      });
    await tester.pump();
  }

  Rect laneOf(WidgetTester tester, int trackId) => tester.getRect(
    find.byWidgetPredicate(
      (widget) => widget is AudioTrackSlot && widget.trackId == trackId,
    ),
  );

  testWidgets('headers and lanes stay level around a group', (tester) async {
    await pumpScreen(tester);
    await groupTracks(tester);
    final header = tester.getRect(find.byType(TrackGroupHeader));
    expect(header.top, rowOf(tester, 1).bottom);
    expect(rowOf(tester, 2).top, header.bottom);
    for (final id in [1, 2, 3, 4]) {
      expect(laneOf(tester, id).top, rowOf(tester, id).top);
    }

    // Folded, its tracks leave both sides.
    container.read(trackGroupProvider.notifier).toggleCollapsed(9);
    await tester.pump();
    expect(rowOf(tester, 4).top, header.bottom);
    expect(laneOf(tester, 4).top, header.bottom);
    expect(
      find.byWidgetPredicate((w) => w is TrackHeader && w.trackId == 2),
      findsNothing,
    );
    expect(tester.takeException(), isNull);
  });

  testWidgets('dragging a group moves its tracks with it', (tester) async {
    when(
      () => api.crateApiTrackGroupMoveTrackGroup(
        ctx: any(named: 'ctx'),
        groupId: any(named: 'groupId'),
        newIdx: any(named: 'newIdx'),
      ),
    ).thenAnswer((_) async {});
    when(() => api.crateApiProjectGetTracks(ctx: any(named: 'ctx'))).thenAnswer(
      (_) async => container.read(projectProvider).requireValue.tracks.unlock,
    );
    when(
      () => api.crateApiTrackGroupGetTrackGroups(ctx: any(named: 'ctx')),
    ).thenAnswer(
      (_) async =>
          container.read(projectProvider).requireValue.trackGroups.unlock,
    );
    when(
      () => api.crateApiPatternGetPatterns(ctx: any(named: 'ctx')),
    ).thenAnswer((_) async => {});
    await pumpScreen(tester);
    await groupTracks(tester);

    final handle = find.descendant(
      of: find.byType(TrackGroupHeader),
      matching: find.byType(ArrangerDragHandle),
    );
    final drag = await tester.startGesture(tester.getCenter(handle));
    await drag.moveBy(const Offset(0, 20));
    await tester.pump();
    await drag.moveTo(rowOf(tester, 4).center);
    await tester.pump();
    // The rows already show the new order.
    expect(rowOf(tester, 4).top, lessThan(rowOf(tester, 2).top));
    await drag.up();
    await tester.pump();
    await tester.pump();

    verify(
      () => api.crateApiTrackGroupMoveTrackGroup(
        ctx: any(named: 'ctx'),
        groupId: 9,
        newIdx: 2,
      ),
    ).called(1);
    expect(rowOf(tester, 4).top, rowOf(tester, 1).bottom);
    expect(rowOf(tester, 5).top, rowOf(tester, 3).bottom);
    expect(tester.takeException(), isNull);
  });
}
