import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/piano_roll_state.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/features/piano_roll/view/controller_lane_editor.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/frb_generated.dart';
import 'package:mocktail/mocktail.dart';

class _MockDawContext extends Mock implements DawContext {}

class _MockRustLibApi extends Mock implements RustLibApi {}

const _patternId = 3;

UiNote _note(int id, int start, int key) => UiNote(
  id: id,
  startTick: start,
  duration: 240,
  key: key,
  velocity: 100,
  probability: 1,
  microOffset: 0,
  mute: false,
  pan: 0,
  pitch: 0,
);

final _pattern = UiPattern(
  id: _patternId,
  name: 'Lead',
  lengthTicks: 3840,
  notes: [_note(1, 0, 60), _note(2, 480, 64)],
  controllerLanes: const [
    UiControllerLane(
      target: UiControllerTarget.control(number: 21),
      points: [UiControllerPoint(tick: 0, value: 0.5, ramp: false)],
    ),
  ],
);

const _channel = UiMixerChannel(
  volume: 0,
  pan: 0,
  mute: false,
  solo: false,
  invertedPhase: false,
  effects: [],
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
    tracks: const IMapConst({}),
    generators: const IMapConst({}),
    patterns: IMap({_patternId: _pattern}),
    mixer: UiMixerState.raw(
      channels: {},
      masterBus: _channel,
      buses: {},
      routing: [],
    ),
    modulationLinks: const IMapConst<int, ModulationLinkDto>({}),
    automationPool: const IMapConst<int, AutomationLaneDto>({}),
    modulationSources: const IMapConst<int, ModulationSourceDto>({}),
  );
}

void main() {
  final api = _MockRustLibApi();

  setUpAll(() {
    registerFallbackValue(_MockDawContext());
    registerFallbackValue(sustainPedal);
    RustLib.initMock(api: api);
  });

  final commits = <(UiControllerTarget, List<UiControllerPoint>)>[];

  setUp(() {
    reset(api);
    commits.clear();
    when(
      () => api.crateApiPatternDescribeController(target: any(named: 'target')),
    ).thenAnswer(
      (invocation) => UiControllerInfo(
        neutral: invocation.namedArguments[#target] == sustainPedal ? 0 : 0.5,
        isSwitch: invocation.namedArguments[#target] == sustainPedal,
      ),
    );
    when(
      () => api.crateApiPatternSetControllerLane(
        ctx: any(named: 'ctx'),
        patternId: _patternId,
        target: any(named: 'target'),
        points: any(named: 'points'),
      ),
    ).thenAnswer((invocation) async {
      final target = invocation.namedArguments[#target] as UiControllerTarget;
      final points =
          invocation.namedArguments[#points] as List<UiControllerPoint>;
      commits.add((target, points));
      return _pattern.copyWith(
        controllerLanes: [
          if (points.isNotEmpty)
            UiControllerLane(target: target, points: points),
        ],
      );
    });
  });

  /// Shows [target] at 0.1 pixels per tick, so the default quarter-note snap
  /// step is 96 pixels, and returns the top left corner of the lane, which is
  /// 200 pixels tall.
  Future<Offset> pumpLane(
    WidgetTester tester,
    UiControllerTarget target,
  ) async {
    final container = ProviderContainer.test(
      overrides: [projectProvider.overrideWith(_ProjectNotifier.new)],
    );
    await container.read(projectProvider.future);
    container.read(pianoRollProvider.notifier).openPattern(_patternId);
    final scroll = ScrollController();
    addTearDown(scroll.dispose);
    var shown = target;
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: MaterialApp(
          theme: ThemeData.dark(),
          home: Scaffold(
            body: SizedBox(
              width: 600,
              height: 235,
              child: StatefulBuilder(
                builder: (context, setState) => ControllerLanePanel(
                  target: shown,
                  onTargetChanged: (target) => setState(() => shown = target),
                  scrollController: scroll,
                  zoomX: 0.1,
                  gutterWidth: 0,
                ),
              ),
            ),
          ),
        ),
      ),
    );
    return tester.getTopLeft(find.byType(ControllerLanePanel)) +
        const Offset(0, 35);
  }

  testWidgets('dragging presses the pedal over whole steps as one edit', (
    tester,
  ) async {
    final lane = await pumpLane(tester, sustainPedal);
    final gesture = await tester.startGesture(lane + const Offset(110, 50));
    await tester.pump();
    await gesture.moveTo(lane + const Offset(250, 50));
    await tester.pump();
    await gesture.up();
    await tester.pumpAndSettle();

    expect(commits.single.$1, sustainPedal);
    expect(commits.single.$2, const [
      UiControllerPoint(tick: 960, value: 1, ramp: false),
      UiControllerPoint(tick: 2880, value: 0, ramp: false),
    ]);
  });

  testWidgets('dragging with the right button lifts the pedal', (tester) async {
    final lane = await pumpLane(tester, sustainPedal);
    await tester.dragFrom(lane + const Offset(10, 50), const Offset(260, 0));
    await tester.pumpAndSettle();
    final gesture = await tester.startGesture(
      lane + const Offset(110, 50),
      kind: PointerDeviceKind.mouse,
      buttons: kSecondaryButton,
    );
    await gesture.up();
    await tester.pumpAndSettle();

    expect(commits, hasLength(2));
    expect(commits.last.$2, const [
      UiControllerPoint(tick: 0, value: 1, ramp: false),
      UiControllerPoint(tick: 960, value: 0, ramp: false),
      UiControllerPoint(tick: 1920, value: 1, ramp: false),
      UiControllerPoint(tick: 2880, value: 0, ramp: false),
    ]);
  });

  testWidgets('a fast freehand drag leaves no gaps', (tester) async {
    const bend = UiControllerTarget.pitchBend();
    final lane = await pumpLane(tester, bend);
    final gesture = await tester.startGesture(lane + const Offset(0, 100));
    await tester.pump();
    await gesture.moveTo(lane + const Offset(96, 0));
    await tester.pump();
    await gesture.up();
    await tester.pumpAndSettle();

    final (target, points) = commits.single;
    expect(target, bend);
    expect(points.map((point) => point.tick), [
      for (var tick = 0; tick <= 960; tick += 60) tick,
    ]);
    expect(points.first.value, closeTo(0.5, 0.01));
    expect(points.last.value, 1);
    expect(points[8].value, closeTo(0.75, 0.01));
    expect(points.take(16).every((point) => point.ramp), isTrue);
    expect(points.last.ramp, isFalse);
  });

  testWidgets('holding Shift draws a straight line on the snap step', (
    tester,
  ) async {
    final lane = await pumpLane(tester, const UiControllerTarget.pitchBend());
    await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
    final gesture = await tester.startGesture(lane + const Offset(5, 100));
    await tester.pump();
    await gesture.moveTo(lane + const Offset(190, 0));
    await tester.pump();
    await gesture.up();
    await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
    await tester.pumpAndSettle();

    final points = commits.single.$2;
    expect(points.map((point) => (point.tick, point.ramp)), [
      (0, true),
      (1920, false),
    ]);
  });

  testWidgets('any controller can be opened by number, and cleared', (
    tester,
  ) async {
    await pumpLane(tester, sustainPedal);
    await tester.tap(find.text('Sustain pedal · CC 64'));
    await tester.pumpAndSettle();
    // The pattern's own lane is listed and marked.
    expect(find.text('CC 21 •'), findsOneWidget);
    await tester.scrollUntilVisible(
      find.text('Other controller…'),
      80,
      scrollable: find.byType(Scrollable).last,
    );
    await tester.tap(find.text('Other controller…'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), '120');
    await tester.pump();
    expect(
      tester.widget<FilledButton>(find.byType(FilledButton)).onPressed,
      isNull,
    );
    await tester.enterText(find.byType(TextField), '21');
    await tester.pump();
    await tester.tap(find.text('OK'));
    await tester.pumpAndSettle();
    expect(find.text('CC 21 •'), findsOneWidget);

    await tester.tap(find.byIcon(Icons.delete_outline));
    await tester.pumpAndSettle();
    expect(commits.single.$1, const UiControllerTarget.control(number: 21));
    expect(commits.single.$2, isEmpty);
    expect(find.text('CC 21'), findsOneWidget);
  });
}
