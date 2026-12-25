import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/background_jobs_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/time_rift_state.dart';
import 'package:karbeat/app/providers/transport_state.dart';
import 'package:karbeat/app/providers/workspace_state.dart';
import 'package:karbeat/features/track/services/automation_region_edit.dart';
import 'package:karbeat/features/track/services/curve_sampler.dart';
import 'package:karbeat/features/track/view/time_rift_area.dart';
import 'package:karbeat/features/track/view/track_list_screen.dart';
import 'package:karbeat/shared/enums/global.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/timeline.dart';
import 'package:karbeat/src/rust/frb_generated.dart';
import 'package:mocktail/mocktail.dart';

import 'fake_curve_sampler.dart';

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

const _trackCount = 2;

UiClip _clip(int id, int start, int length) => UiClip(
  name: 'Clip $id',
  id: id,
  startTime: start,
  source: const UiClipSource.none(),
  offsetStart: 0,
  loopLength: length,
  isSampleBased: false,
);

/// One clip before the rift the tests open at 6000, one across it, and one
/// after it.
final _clips = [_clip(1, 0, 3840), _clip(2, 3840, 5760), _clip(3, 11520, 3840)];

AutomationPointDto _point(int id, int tick, double value) => AutomationPointDto(
  id: id,
  timeTicks: tick,
  value: value,
  curveType: AutomationCurveTypeDto.linear,
  tension: 0,
);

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
          clips: _clips,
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
    RustLib.initMock(api: api);
  });

  setUp(() {
    reset(api);
    when(
      () => api.crateApiWaveformGetWaveformHandlesForTrack(
        ctx: any(named: 'ctx'),
        trackId: any(named: 'trackId'),
      ),
    ).thenReturn(const {});
    when(
      () => api.crateApiAudioStopAllPreviews(ctx: any(named: 'ctx')),
    ).thenAnswer((_) async {});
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
        curveSamplerProvider.overrideWithValue(FakeCurveSampler()),
        transportPositionStreamProvider.overrideWith(
          (ref) => const Stream.empty(),
        ),
      ],
    );
    addTearDown(container.dispose);
    await container.read(projectProvider.future);
    await container.read(transportProvider.future);
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const MaterialApp(home: Scaffold(body: TrackListScreen())),
      ),
    );
    await tester.pump();
  }

  /// Where [tick] of the timeline is on the screen, on the first track.
  Offset at(WidgetTester tester, int tick) {
    final area = tester.getTopLeft(find.byType(TimeRiftArea));
    final zoom = container.read(workspaceStateProvider).horizontalZoomLevel;
    return area + Offset(tick / zoom, 60);
  }

  /// Left edges and widths of the pieces drawn for each clip, in ticks.
  List<(int, int)> shownClips(WidgetTester tester) {
    final zoom = container.read(workspaceStateProvider).horizontalZoomLevel;
    return [
      for (final element
          in find
              .byWidgetPredicate(
                (w) =>
                    w is Positioned &&
                    w.top == 2 &&
                    w.width != null &&
                    w.left != null,
              )
              .evaluate())
        (
          ((element.widget as Positioned).left! * zoom).round(),
          ((element.widget as Positioned).width! * zoom).round(),
        ),
    ];
  }

  void selectTool(ToolSelection tool) =>
      container.read(workspaceStateProvider.notifier).selectTool(tool);

  /// Every rift asked of the backend.
  List<(int, int)> stubRifts() {
    final rifts = <(int, int)>[];
    when(
      () => api.crateApiTimelineOpenTimeRift(
        ctx: any(named: 'ctx'),
        atTick: any(named: 'atTick'),
        lengthTicks: any(named: 'lengthTicks'),
      ),
    ).thenAnswer((call) async {
      final length = call.namedArguments[#lengthTicks] as int;
      rifts.add((call.namedArguments[#atTick] as int, length));
      final tracks = container.read(projectProvider).value!.tracks;
      return UiArrangement(
        tracks: {
          for (final MapEntry(:key, :value) in tracks.entries)
            key: value.copyWith(
              clips: [_clip(1, 0, 3840), _clip(9, 40000, 960)],
            ),
        },
        automationLanes: const {},
        timeline: UiTimelineState(
          markers: [
            UiCueMarker(id: 1, name: 'A', tick: length, color: '#FF0000FF'),
          ],
        ),
      );
    });
    return rifts;
  }

  testWidgets('dragging right opens a rift on every track in one edit', (
    tester,
  ) async {
    final rifts = stubRifts();
    await pumpScreen(tester);
    selectTool(ToolSelection.timeRift);
    await tester.pump();

    final gesture = await tester.startGesture(
      at(tester, 6000),
      kind: PointerDeviceKind.mouse,
    );
    for (var step = 1; step <= 4; step++) {
      await gesture.moveTo(at(tester, 6000 + 960 * step));
      await tester.pump();
    }

    // Both tracks show the clip before the rift in place, the one across it
    // torn, and the one after it moved.
    final onOneTrack = [(0, 3840), (3840, 5760 + 3840), (11520 + 3840, 3840)];
    expect(shownClips(tester), [...onOneTrack, ...onOneTrack]);
    expect(rifts, isEmpty);

    await gesture.up();
    await tester.pump();
    expect(rifts, [(6000, 3840)]);
    expect(container.read(timeRiftProvider), isNull);
    // What the backend answered is shown, without the preview on top.
    expect(shownClips(tester).take(2), [(0, 3840), (40000, 960)]);
    final project = container.read(projectProvider).value!;
    expect(project.timeline.markers.single.tick, 3840);
  });

  testWidgets('a rift snaps to the grid, and dragged back shut does nothing', (
    tester,
  ) async {
    final rifts = stubRifts();
    await pumpScreen(tester);
    selectTool(ToolSelection.timeRift);
    container.read(workspaceStateProvider.notifier).toggleSnapToGrid();
    await tester.pump();

    var gesture = await tester.startGesture(
      at(tester, 6000),
      kind: PointerDeviceKind.mouse,
    );
    await gesture.moveTo(at(tester, 9000));
    await tester.pump();
    expect(container.read(timeRiftProvider)!.length, greaterThan(0));
    await gesture.moveTo(at(tester, 2000));
    await tester.pump();
    expect(container.read(timeRiftProvider)!.length, 0);
    await gesture.up();
    await tester.pump();
    expect(rifts, isEmpty);
    expect(container.read(timeRiftProvider), isNull);

    gesture = await tester.startGesture(
      at(tester, 5700),
      kind: PointerDeviceKind.mouse,
    );
    await gesture.moveTo(at(tester, 7800));
    await gesture.up();
    await tester.pump();
    expect(rifts, [(5760, 1920)]);
  });

  testWidgets('a finger opens a rift instead of scrolling', (tester) async {
    final rifts = stubRifts();
    await pumpScreen(tester);
    selectTool(ToolSelection.timeRift);
    await tester.pump();
    final gesture = await tester.startGesture(at(tester, 6000));
    for (final tick in [7000, 8000, 9000]) {
      await gesture.moveTo(at(tester, tick));
      await tester.pump();
    }
    await gesture.up();
    await tester.pump();
    expect(rifts, [(6000, 3000)]);
  });

  testWidgets('other tools open no rift', (tester) async {
    final rifts = stubRifts();
    await pumpScreen(tester);
    selectTool(ToolSelection.select);
    await tester.pump();
    await tester.dragFrom(
      at(tester, 6000),
      const Offset(60, 0),
      kind: PointerDeviceKind.mouse,
    );
    await tester.pump();
    expect(rifts, isEmpty);
  });

  test('a lane is shown torn with the value held in the opened room', () {
    final lane = AutomationLaneDto(
      id: 1,
      label: 'Volume',
      points: [_point(1, 0, 0), _point(2, 1920, 1)],
      enabled: true,
      defaultValue: 0.5,
      regions: const [
        AutomationRegionDto(
          id: 1,
          name: 'A',
          startTicks: 480,
          lengthTicks: 960,
          contentId: 0,
          contentOffset: 0,
        ),
      ],
    );
    final torn = previewTimeRift(
      lane,
      const TimeRift(at: 960, length: 480),
      FakeCurveSampler(),
    );
    expect(torn.points.map((point) => (point.timeTicks, point.value)), [
      (0, 0.0),
      (960, 0.5),
      (1440, 0.5),
      (2400, 1.0),
    ]);
    expect(
      torn.regions.map((r) => (r.startTicks, r.endTicks, r.contentOffset)),
      [(480, 960, 0), (1440, 1920, 480)],
    );
  });
}
