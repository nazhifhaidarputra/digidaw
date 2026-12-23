import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/background_jobs_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/transport_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/track/view/track_header.dart';
import 'package:karbeat/features/track/view/track_height_control.dart';
import 'package:karbeat/features/track/view/track_list_screen.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/project.dart';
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
  setUpAll(() {
    registerFallbackValue(_MockDawContext());
    final api = _MockRustLibApi();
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
}
