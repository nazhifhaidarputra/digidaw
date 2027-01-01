import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/features/plugins/generators/drum_pads_screen.dart';
import 'package:karbeat/generated/plugins/plugins.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/plugin.dart';
import 'package:karbeat/src/rust/api/presets.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/frb_generated.dart';
import 'package:mocktail/mocktail.dart';

class _MockDawContext extends Mock implements DawContext {}

class _MockRustLibApi extends Mock implements RustLibApi {}

const _generatorId = 3;
const _target = UiPluginTarget.generator(_generatorId);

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
    patterns: const IMapConst<int, UiPattern>({}),
    mixer: const UiMixerState.raw(
      channels: {},
      masterBus: UiMixerChannel(
        volume: 0,
        pan: 0,
        mute: false,
        solo: false,
        invertedPhase: false,
        effects: [],
      ),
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
  late List<int?> sources;

  Future<void> settle(WidgetTester tester) async {
    // The screen polls telemetry every frame, so it never settles.
    for (var frame = 0; frame < 5; frame++) {
      await tester.pump(const Duration(milliseconds: 60));
    }
  }

  Future<void> pump(WidgetTester tester) async {
    tester.view.physicalSize = const Size(1400, 1000);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [projectProvider.overrideWith(_ProjectNotifier.new)],
        child: const MaterialApp(home: DrumPadsScreen(target: _target)),
      ),
    );
    await settle(tester);
  }

  Finder pad(int index) => find.byKey(ValueKey('drum-pad-$index'));

  /// Keys that were played or released.
  List<Object?> notes({required bool isOn}) => verify(
    () => api.crateApiAudioPlayPreviewNoteGenerator(
      ctx: any(named: 'ctx'),
      generatorId: _generatorId,
      noteKey: captureAny(named: 'noteKey'),
      velocity: any(named: 'velocity'),
      isOn: isOn,
    ),
  ).captured;

  setUpAll(() {
    registerFallbackValue(_MockDawContext());
    registerFallbackValue(_target);
    registerFallbackValue(const UiParamId.id(0));
    RustLib.initMock(api: api);
  });

  setUp(() {
    reset(api);
    sources = List.filled(16, null);
    when(
      () => api.crateApiPresetsGetPluginPresets(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
      ),
    ).thenAnswer((_) async => const UiPluginPresets(factory_: [], saved: []));
    when(
      () => api.crateApiPluginGetPluginParameterSpecs(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
      ),
    ).thenAnswer((_) async => DrumPadsSpecs.allParameters.toList());
    when(
      () => api.crateApiPluginSetPluginTelemetrySubs(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        buffers: any(named: 'buffers'),
        active: any(named: 'active'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiPluginGetPluginSnapshotTelemetrySync(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
      ),
    ).thenReturn(null);
    when(
      () => api.crateApiPluginGetDrumPadSources(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
      ),
    ).thenAnswer((_) async => sources);
    when(
      () => api.crateApiPluginSetDrumPadSources(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        changes: any(named: 'changes'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiAudioPlayPreviewNoteGenerator(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        noteKey: any(named: 'noteKey'),
        velocity: any(named: 'velocity'),
        isOn: any(named: 'isOn'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiProjectGetAudioSourceList(ctx: any(named: 'ctx')),
    ).thenAnswer(
      (_) async => {
        5: const AudioWaveformUiForSourceList(
          name: 'Kick.wav',
          muted: false,
          sampleRate: 48000,
        ),
      },
    );
    when(
      () => api.crateApiPluginSetPluginParameter(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        paramId: any(named: 'paramId'),
        value: any(named: 'value'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiPluginBeginPluginParameterEdit(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        paramId: any(named: 'paramId'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiPluginEndPluginParameterEdit(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        paramId: any(named: 'paramId'),
      ),
    ).thenAnswer((_) async {});
  });

  testWidgets('pressing a pad plays its key and shows its settings', (
    tester,
  ) async {
    await pump(tester);
    expect(find.text('Pad 1'), findsOneWidget);

    final gesture = await tester.startGesture(tester.getCenter(pad(5)));
    await settle(tester);
    expect(notes(isOn: true), [41]);
    expect(find.text('Pad 6'), findsOneWidget);

    await gesture.up();
    await settle(tester);
    expect(notes(isOn: false), [41]);
  });

  testWidgets('a pad plays from the keyboard', (tester) async {
    await pump(tester);
    await tester.tap(pad(2));
    await settle(tester);
    clearInteractions(api);

    await tester.sendKeyDownEvent(LogicalKeyboardKey.space);
    await settle(tester);
    expect(notes(isOn: true), [38]);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.space);
    await settle(tester);
    expect(notes(isOn: false), [38]);
  });

  testWidgets('a pad that is held when the screen closes is released', (
    tester,
  ) async {
    await pump(tester);
    final gesture = await tester.startGesture(tester.getCenter(pad(0)));
    await settle(tester);
    await tester.pumpWidget(const SizedBox());
    expect(notes(isOn: false), [36]);
    await gesture.up();
    expect(tester.takeException(), isNull);
  });

  testWidgets('project audio goes on the chosen pad', (tester) async {
    await pump(tester);
    await tester.tap(pad(3));
    await settle(tester);
    await tester.tap(find.text('Project audio'));
    await settle(tester);
    sources = [...sources]..[3] = 5;
    await tester.tap(find.text('Kick.wav').hitTestable());
    await settle(tester);

    final changes = verify(
      () => api.crateApiPluginSetDrumPadSources(
        ctx: any(named: 'ctx'),
        generatorId: _generatorId,
        changes: captureAny(named: 'changes'),
      ),
    ).captured.single;
    expect(changes, [const UiPadSource(pad: 3, sourceId: 5)]);
    expect(
      find.descendant(of: pad(3), matching: find.text('Kick.wav')),
      findsOneWidget,
    );
    expect(find.text('Pad 4: Kick.wav'), findsOneWidget);

    await tester.tap(find.text('Clear pad'));
    await settle(tester);
    verify(
      () => api.crateApiPluginSetDrumPadSources(
        ctx: any(named: 'ctx'),
        generatorId: _generatorId,
        changes: [const UiPadSource(pad: 3)],
      ),
    ).called(1);
  });
}
