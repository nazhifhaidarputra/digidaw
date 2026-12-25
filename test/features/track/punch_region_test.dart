import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/background_jobs_provider.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/timeline_state.dart';
import 'package:karbeat/app/providers/transport_state.dart';
import 'package:karbeat/app/providers/workspace_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/track/view/track_list_screen.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/timeline.dart';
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

const _trackCount = 1;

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
    // The backend answers with the timeline as edited.
    when(
      () => api.crateApiTimelineSetPunchRegion(
        ctx: any(named: 'ctx'),
        region: any(named: 'region'),
      ),
    ).thenAnswer(
      (call) async => UiTimelineState(
        punchRegion: call.namedArguments[#region] as UiPunchRegion?,
        markers: const [],
      ),
    );
  });

  late ProviderContainer container;

  bool isPunching() => container.read(transportProvider).value!.isPunching;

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
    await container.read(transportProvider.future);
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const MaterialApp(home: Scaffold(body: TrackListScreen())),
      ),
    );
    await tester.pump();
  }

  /// Lets menus open and close. The screen animates all the time, so it never
  /// settles by itself.
  Future<void> settle(WidgetTester tester) async {
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 500));
  }

  /// The drag handles of the punch region, its start first.
  Finder punchEdges() => find.byWidgetPredicate(
    (widget) =>
        widget is Positioned &&
        widget.key is ValueKey &&
        widget.key.toString().contains('punch'),
  );

  testWidgets('dragging an edge of the punch region moves it in one edit', (
    tester,
  ) async {
    await pumpScreen(tester);
    final timeline = container.read(timelineProvider.notifier);
    await timeline.setPunchRegion(0, 3840);
    await tester.pump();
    expect(isPunching(), isTrue);
    expect(punchEdges(), findsNWidgets(2));

    final workspace = container.read(workspaceStateProvider);
    final gesture = await tester.startGesture(
      tester.getCenter(punchEdges().last),
      kind: PointerDeviceKind.mouse,
    );
    for (var step = 0; step < 4; step++) {
      await gesture.moveBy(const Offset(20, 0));
      await tester.pump();
    }
    await gesture.up();
    await settle(tester);

    final region = container.read(punchRegionProvider)!;
    expect(region.inTick, 0);
    expect(region.outTick, greaterThan(3840));
    expect(
      region.outTick,
      lessThan(3840 + 100 * workspace.horizontalZoomLevel),
    );
    // The first call set the region, the second is the whole drag.
    verify(
      () => api.crateApiTimelineSetPunchRegion(
        ctx: any(named: 'ctx'),
        region: any(named: 'region'),
      ),
    ).called(2);
  });

  testWidgets('the ruler menu punches in and clears the region', (
    tester,
  ) async {
    await pumpScreen(tester);
    await container.read(timelineProvider.notifier).setPunchRegion(0, 3840);
    await tester.pump();
    final onRuler = tester.getCenter(punchEdges().last) + const Offset(60, 0);

    await tester.tapAt(onRuler, buttons: kSecondaryButton);
    await settle(tester);
    await tester.tap(find.text(tr('track-punch-in-here')));
    await settle(tester);
    // Past the old punch-out, so the region starts there at its default length.
    final region = container.read(punchRegionProvider)!;
    expect(region.inTick, greaterThan(3840));
    expect(region.outTick - region.inTick, 3840);

    await tester.tapAt(onRuler, buttons: kSecondaryButton);
    await settle(tester);
    await tester.tap(find.text(tr('track-clear-punch-region')));
    await settle(tester);
    expect(container.read(punchRegionProvider), isNull);
    expect(isPunching(), isFalse);
    expect(punchEdges(), findsNothing);
  });

  testWidgets('punching needs a region, and the count-in steps through its '
      'lengths', (tester) async {
    await pumpScreen(tester);
    final transport = container.read(transportProvider.notifier);
    transport.togglePunching();
    expect(isPunching(), isFalse);
    expect(container.read(notificationProvider).current, isNotNull);
    container.read(notificationProvider.notifier).clear();

    for (final bars in [1, 2, 4, 0]) {
      transport.cycleCountIn();
      expect(container.read(transportProvider).value!.countInBars, bars);
      verify(
        () => api.crateApiTransportSetCountIn(
          ctx: any(named: 'ctx'),
          bars: bars,
        ),
      ).called(1);
    }
    await settle(tester);
  });
}
