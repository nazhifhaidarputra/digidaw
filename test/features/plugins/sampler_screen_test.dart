import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/features/plugins/generators/sampler_screen.dart';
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

Future<void> _pump(WidgetTester tester) async {
  tester.view.physicalSize = const Size(1400, 1000);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [projectProvider.overrideWith(_ProjectNotifier.new)],
      child: const MaterialApp(home: SamplerScreen(target: _target)),
    ),
  );
  // The screen polls telemetry every frame, so it never settles.
  for (var frame = 0; frame < 5; frame++) {
    await tester.pump(const Duration(milliseconds: 50));
  }
}

void main() {
  final api = _MockRustLibApi();

  setUpAll(() {
    registerFallbackValue(_MockDawContext());
    registerFallbackValue(_target);
    registerFallbackValue(const UiParamId.id(0));
    RustLib.initMock(api: api);
  });

  setUp(() {
    reset(api);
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
    ).thenAnswer((_) async => SamplerSpecs.allParameters.toList());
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
      () => api.crateApiPluginGetSamplerSource(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
      ),
    ).thenAnswer((_) async => null);
    when(
      () => api.crateApiPluginSetSamplerSource(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        sourceId: any(named: 'sourceId'),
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

  testWidgets('a new sampler shows its built-in tone and its parameters', (
    tester,
  ) async {
    await _pump(tester);

    expect(find.text('Built-in tone'), findsOneWidget);
    expect(find.text('Load sample'), findsOneWidget);
    expect(find.text('Plays 0.000 s to 2.000 s (2.000 s)'), findsOneWidget);
    expect(find.text('Root note C4'), findsOneWidget);
    for (final group in ['Pitch', 'Sample', 'Envelope', 'Master']) {
      expect(find.text(group), findsOneWidget);
    }
  });

  testWidgets('dragging the end grip moves the end point', (tester) async {
    await _pump(tester);

    await tester.drag(
      find.byKey(const ValueKey('sample-end-grip')),
      const Offset(-300, 0),
    );
    await tester.pump(const Duration(milliseconds: 50));

    final sent = verify(
      () => api.crateApiPluginSetPluginParameter(
        ctx: any(named: 'ctx'),
        target: _target,
        paramId: UiParamId.id(SamplerSpecs.end.id),
        value: captureAny(named: 'value'),
      ),
    ).captured.cast<double>();
    expect(sent, isNotEmpty);
    expect(sent.last, lessThan(1));
    verify(
      () => api.crateApiPluginBeginPluginParameterEdit(
        ctx: any(named: 'ctx'),
        target: _target,
        paramId: UiParamId.id(SamplerSpecs.end.id),
      ),
    ).called(1);
    expect(find.textContaining('Plays 0.000 s to 2.000 s'), findsNothing);
  });

  testWidgets('choosing project audio makes the sampler play it', (
    tester,
  ) async {
    await _pump(tester);

    await tester.tap(find.text('Project audio'));
    await tester.pump(const Duration(milliseconds: 50));
    await tester.tap(find.text('Kick.wav'));
    await tester.pump(const Duration(milliseconds: 50));

    verify(
      () => api.crateApiPluginSetSamplerSource(
        ctx: any(named: 'ctx'),
        generatorId: _generatorId,
        sourceId: 5,
      ),
    ).called(1);
  });
}
