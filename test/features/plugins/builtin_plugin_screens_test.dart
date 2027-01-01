import 'dart:math' as math;

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/app_theme.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/effects/delay_echo_graph.dart';
import 'package:karbeat/features/plugins/effects/gain_meters.dart';
import 'package:karbeat/features/plugins/effects/limiter_graph.dart';
import 'package:karbeat/features/plugins/effects/multiband_graph.dart';
import 'package:karbeat/features/plugins/effects/noise_gate_graph.dart';
import 'package:karbeat/features/plugins/effects/pitch_ruler.dart';
import 'package:karbeat/features/plugins/effects/reverb_decay_graph.dart';
import 'package:karbeat/features/plugins/effects/reverb_decay_spectrum.dart';
import 'package:karbeat/features/plugins/effects/sidechain_curves.dart';
import 'package:karbeat/features/plugins/effects/stereo_field.dart';
import 'package:karbeat/features/plugins/effects/sweep_graphs.dart';
import 'package:karbeat/features/plugins/effects/transfer_curve.dart';
import 'package:karbeat/features/plugins/generators/filter_response.dart';
import 'package:karbeat/features/plugins/plugin_registry.dart';
import 'package:karbeat/features/plugins/widgets/builtin/envelope_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_section.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_segments.dart';
import 'package:karbeat/features/setting/models/appearance_settings_state.dart';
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

/// A font of the app. The one that tests use by default is about twice as wide.
const _font = 'IBM Plex Sans';

const _generator = UiPluginTarget.generator(3);
const _effect = UiPluginTarget.trackEffect(trackId: 1, effectId: 2);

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

/// Built-in plugins whose screen shows [specs], apart from the parameters
/// [without] an effect on the sound or a place on the first page.
typedef _Plugin = ({
  String name,
  int id,
  UiPluginTarget target,
  List<UiPluginParameter> specs,
  List<UiPluginParameter> without,
});

final List<_Plugin> _plugins = [
  (
    name: 'delay',
    id: DigidawDelaySpecs.id,
    target: _effect,
    specs: DigidawDelaySpecs.allParameters,
    without: const [],
  ),
  (
    name: 'pitch shifter',
    id: PitchShifterSpecs.id,
    target: _effect,
    specs: PitchShifterSpecs.allParameters,
    without: const [],
  ),
  (
    name: 'sidechain compressor',
    id: DigidawSidechainCompressorSpecs.id,
    target: _effect,
    specs: DigidawSidechainCompressorSpecs.allParameters,
    without: const [],
  ),
  (
    name: 'stereo shaper',
    id: DigidawStereoShaperSpecs.id,
    target: _effect,
    specs: DigidawStereoShaperSpecs.allParameters,
    without: const [],
  ),
  (
    name: 'karbeatzer',
    id: KarbeatzerV2Specs.id,
    target: _generator,
    specs: KarbeatzerV2Specs.allParameters,
    without: const [
      KarbeatzerV2Specs.osc0PhaseOffset,
      KarbeatzerV2Specs.osc1PhaseOffset,
      KarbeatzerV2Specs.osc2PhaseOffset,
      KarbeatzerV2Specs.filterGain,
    ],
  ),
  (
    name: 'my retro',
    id: MyRetroSpecs.id,
    target: _generator,
    specs: MyRetroSpecs.allParameters,
    without: const [],
  ),
  (
    name: 'sampler',
    id: SamplerSpecs.id,
    target: _generator,
    specs: SamplerSpecs.allParameters,
    without: const [],
  ),
  (
    name: 'room reverb',
    id: DigidawRoomReverbSpecs.id,
    target: _effect,
    specs: DigidawRoomReverbSpecs.allParameters,
    without: const [],
  ),
  (
    name: 'hall reverb',
    id: DigidawHallReverbSpecs.id,
    target: _effect,
    specs: DigidawHallReverbSpecs.allParameters,
    without: const [],
  ),
  (
    name: 'compressor',
    id: DigidawCompressorSpecs.id,
    target: _effect,
    specs: DigidawCompressorSpecs.allParameters,
    without: const [],
  ),
  (
    name: 'multiband compressor',
    id: DigidawMultibandCompressorSpecs.id,
    target: _effect,
    specs: DigidawMultibandCompressorSpecs.allParameters,
    // Only the first of the four bands is selected.
    without: [
      for (final spec in DigidawMultibandCompressorSpecs.allParameters)
        if (RegExp('^(band[1-5]|crossover[34])/').hasMatch(spec.path)) spec,
    ],
  ),
  (
    name: 'OTT compressor',
    id: DigidawOttCompressorSpecs.id,
    target: _effect,
    specs: DigidawOttCompressorSpecs.allParameters,
    // Only the first of the three bands is selected.
    without: [
      for (final spec in DigidawOttCompressorSpecs.allParameters)
        if (RegExp('^(band[1-5]|crossover[234])/').hasMatch(spec.path)) spec,
    ],
  ),
  (
    name: 'limiter',
    id: DigidawLimiterSpecs.id,
    target: _effect,
    specs: DigidawLimiterSpecs.allParameters,
    without: const [],
  ),
  (
    name: 'noise gate',
    id: DigidawNoiseGateSpecs.id,
    target: _effect,
    specs: DigidawNoiseGateSpecs.allParameters,
    without: const [],
  ),
  (
    name: 'drum pads',
    id: DrumPadsSpecs.id,
    target: _generator,
    specs: DrumPadsSpecs.allParameters,
    // Only the first pad is selected.
    without: [
      for (final spec in DrumPadsSpecs.allParameters)
        if (RegExp('^pad([1-9])').hasMatch(spec.path)) spec,
    ],
  ),
  (
    name: 'parametric EQ',
    id: DigiParametricEQSpecs.id,
    target: _effect,
    specs: DigiParametricEQSpecs.allParameters,
    // The band strips have their own labels.
    without: DigiParametricEQSpecs.allParameters,
  ),
  (
    name: 'mid/side EQ',
    id: DigidawMidSideEQSpecs.id,
    target: _effect,
    specs: DigidawMidSideEQSpecs.allParameters,
    // The band strips have their own labels, and show one signal at a time.
    without: DigidawMidSideEQSpecs.allParameters,
  ),
  (
    name: 'chorus',
    id: DigidawChorusSpecs.id,
    target: _effect,
    specs: DigidawChorusSpecs.allParameters,
    // Takes the place of the rate when the tempo sets the speed.
    without: const [DigidawChorusSpecs.division],
  ),
  (
    name: 'flanger',
    id: DigidawFlangerSpecs.id,
    target: _effect,
    specs: DigidawFlangerSpecs.allParameters,
    // Takes the place of the rate when the tempo sets the speed.
    without: const [DigidawFlangerSpecs.division],
  ),
  (
    name: 'phaser',
    id: DigidawPhaserSpecs.id,
    target: _effect,
    specs: DigidawPhaserSpecs.allParameters,
    // Takes the place of the rate when the tempo sets the speed.
    without: const [DigidawPhaserSpecs.division],
  ),
  (
    name: 'distortion',
    id: DigidawDistortionSpecs.id,
    target: _effect,
    specs: DigidawDistortionSpecs.allParameters,
    without: const [],
  ),
  (
    name: 'wave shaper',
    id: DigidawWaveShaperSpecs.id,
    target: _effect,
    specs: DigidawWaveShaperSpecs.allParameters,
    // Only the first point is selected, and being on shows it.
    without: [
      for (final spec in DigidawWaveShaperSpecs.allParameters)
        if (RegExp('^point([1-9]|.*/on)').hasMatch(spec.path)) spec,
    ],
  ),
  (
    name: 'schroeder reverb',
    id: DigidawSchroederReverbSpecs.id,
    target: _effect,
    specs: DigidawSchroederReverbSpecs.allParameters,
    without: const [],
  ),
];

void main() {
  final api = _MockRustLibApi();

  Future<void> pump(
    WidgetTester tester,
    _Plugin plugin, {
    Size size = const Size(1280, 1500),
    Brightness brightness = Brightness.dark,
  }) async {
    tester.view.physicalSize = size;
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    when(
      () => api.crateApiPluginGetPluginParameterSpecs(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
      ),
    ).thenAnswer((_) async => plugin.specs.toList());

    await tester.pumpWidget(
      ProviderScope(
        overrides: [projectProvider.overrideWith(_ProjectNotifier.new)],
        child: MaterialApp(
          theme: brightness == Brightness.dark
              ? AppTheme.dark(AppColorPalette.teal, fontFamily: _font)
              : AppTheme.light(AppColorPalette.teal, fontFamily: _font),
          home: PluginRegistryFlutter.getScreen(
            registryId: plugin.id,
            instanceId: 3,
            target: plugin.target,
          ),
        ),
      ),
    );
    // The screen polls telemetry every frame, so it never settles.
    for (var frame = 0; frame < 5; frame++) {
      await tester.pump(const Duration(milliseconds: 50));
    }
  }

  List<double> sentTo(UiPluginParameter spec) => verify(
    () => api.crateApiPluginSetPluginParameter(
      ctx: any(named: 'ctx'),
      target: any(named: 'target'),
      paramId: UiParamId.id(spec.id),
      value: captureAny(named: 'value'),
    ),
  ).captured.cast<double>();

  Finder graphOf<P extends CustomPainter>() => find.byWidgetPredicate(
    (widget) => widget is CustomPaint && widget.painter is P,
  );

  /// Drags in steps with a frame between them, as a real pointer does.
  Future<void> dragOn(WidgetTester tester, Finder finder, Offset by) async {
    final gesture = await tester.startGesture(
      tester.getCenter(finder),
      kind: PointerDeviceKind.mouse,
    );
    for (var step = 0; step < 10; step++) {
      await gesture.moveBy(by / 10);
      await tester.pump(const Duration(milliseconds: 16));
    }
    await gesture.up();
    await tester.pump(const Duration(milliseconds: 16));
  }

  setUpAll(() async {
    final font = FontLoader(_font)
      ..addFont(
        rootBundle.load('assets/fonts/ibm_plex_sans/IBMPlexSans-Regular.ttf'),
      );
    await font.load();

    registerFallbackValue(_MockDawContext());
    registerFallbackValue(_effect);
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
      () => api.crateApiPluginGetDrumPadSources(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
      ),
    ).thenAnswer((_) async => List.filled(16, null));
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
      () => api.crateApiPluginExecuteLivePluginCommand(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        command: any(named: 'command'),
        payloadJson: any(named: 'payloadJson'),
      ),
    ).thenAnswer((_) async => 0);
    when(
      () => api.crateApiPluginGetSamplerSource(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
      ),
    ).thenAnswer((_) async => null);
    when(
      () => api.crateApiProjectGetAudioSourceList(ctx: any(named: 'ctx')),
    ).thenAnswer((_) async => {});
    when(
      () => api.crateApiMixerGetSidechainSources(
        ctx: any(named: 'ctx'),
        sidechainPlugin: any(named: 'sidechainPlugin'),
      ),
    ).thenAnswer(
      (_) async => const [
        UiSidechainSource(
          source: UiRoutingNode.track(1),
          name: 'Kick',
          enabled: true,
          sendLevel: 1,
          tap: UiRoutingTap.postFader,
        ),
      ],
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

  group('every built-in plugin', () {
    for (final plugin in _plugins) {
      testWidgets('${plugin.name} shows each of its parameters', (
        tester,
      ) async {
        await pump(tester, plugin);

        final shown = <String, int>{};
        for (final text in tester.widgetList<Text>(find.byType(Text))) {
          final data = text.data;
          if (data != null) shown[data] = (shown[data] ?? 0) + 1;
        }
        final choices = tester
            .widgetList<Semantics>(find.byType(Semantics))
            .map((semantics) => semantics.properties.label)
            .toSet();
        final expected = <String, int>{};
        for (final spec in plugin.specs) {
          if (plugin.without.contains(spec)) continue;
          expected[spec.name] = (expected[spec.name] ?? 0) + 1;
        }

        for (final MapEntry(key: name, value: count) in expected.entries) {
          expect(
            (shown[name] ?? 0) >= count || choices.contains(name),
            isTrue,
            reason: '$name is missing',
          );
        }
      });

      testWidgets('${plugin.name} fits narrow and short windows', (
        tester,
      ) async {
        await pump(tester, plugin, size: const Size(400, 700));
        expect(tester.takeException(), isNull);

        await pump(tester, plugin, size: const Size(844, 390));
        expect(tester.takeException(), isNull);
      });
    }
  });

  testWidgets('a note length sets the delay time from the tempo', (
    tester,
  ) async {
    await pump(tester, _plugins[0]);
    expect(find.text('Note length at 120 BPM'), findsOneWidget);

    await tester.tap(find.text('1/8.'));
    await tester.pump(const Duration(milliseconds: 50));

    expect(sentTo(DigidawDelaySpecs.delayDelayMs), [375]);
  });

  testWidgets('dragging the echo graph sets the delay time once per edit', (
    tester,
  ) async {
    await pump(tester, _plugins[0]);

    await dragOn(tester, graphOf<EchoPainter>(), const Offset(100, 0));

    // The center of a 2 s timeline is 1 s, and the drag goes on from there.
    expect(sentTo(DigidawDelaySpecs.delayDelayMs).last, greaterThan(1000));
    verify(
      () => api.crateApiPluginEndPluginParameterEdit(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        paramId: UiParamId.id(DigidawDelaySpecs.delayDelayMs.id),
      ),
    ).called(1);
  });

  testWidgets('dragging the reverb tail sets the decay once per edit', (
    tester,
  ) async {
    await pump(tester, _plugins.last);

    await dragOn(tester, graphOf<ReverbDecayPainter>(), const Offset(100, 0));

    // The center of a 5 s timeline is 2.5 s, and the drag goes on from there.
    const spec = DigidawSchroederReverbSpecs.reverbDecay;
    expect(sentTo(spec).last, greaterThan(2.5));
    verify(
      () => api.crateApiPluginEndPluginParameterEdit(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        paramId: UiParamId.id(spec.id),
      ),
    ).called(1);
  });

  testWidgets('dragging the decay spectrum moves the closest handle', (
    tester,
  ) async {
    final hall = _plugins.firstWhere((plugin) => plugin.name == 'hall reverb');
    await pump(tester, hall);

    // The middle of the scale, 632 Hz, is closest to the bass at 250 Hz.
    await dragOn(
      tester,
      graphOf<DecaySpectrumPainter>(),
      const Offset(-20, -40),
    );

    expect(
      sentTo(DigidawHallReverbSpecs.reverbDecayBass).last,
      greaterThan(1.25),
    );
    expect(
      sentTo(DigidawHallReverbSpecs.reverbDecayCrossover).last,
      inInclusiveRange(250, 632),
    );
    verifyNever(
      () => api.crateApiPluginSetPluginParameter(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        paramId: UiParamId.id(DigidawHallReverbSpecs.reverbDecayDamping.id),
        value: any(named: 'value'),
      ),
    );
  });

  group('multiband compressor', () {
    final plugin = _plugins.firstWhere(
      (plugin) => plugin.name == 'multiband compressor',
    );
    final graph = graphOf<MultibandPainter>();

    testWidgets('a drag in a band selects it and moves its threshold', (
      tester,
    ) async {
      await pump(tester, plugin);

      // The middle, 632 Hz, is close to the split at 600 Hz. A bit further
      // right is the third band.
      final gesture = await tester.startGesture(
        tester.getCenter(graph) + const Offset(60, 0),
        kind: PointerDeviceKind.mouse,
      );
      for (var step = 0; step < 8; step++) {
        await gesture.moveBy(const Offset(0, 10));
        await tester.pump(const Duration(milliseconds: 16));
      }
      await gesture.up();
      await tester.pump(const Duration(milliseconds: 16));

      expect(
        sentTo(DigidawMultibandCompressorSpecs.band2Threshold).last,
        lessThan(-30),
      );
      final segments = tester.widgetList<PluginSegments>(
        find.byType(PluginSegments),
      );
      expect(segments.last.selected, 2);
    });

    testWidgets('a split stops at its neighbour', (tester) async {
      await pump(tester, plugin);

      await dragOn(tester, graph, const Offset(500, 0));

      // The next split is at 2500 Hz.
      expect(sentTo(DigidawMultibandCompressorSpecs.crossover1Freq).last, 2500);
    });

    testWidgets('the band count decides how many bands are shown', (
      tester,
    ) async {
      await pump(tester, plugin);
      expect(find.text('Band 4'), findsOneWidget);
      expect(find.text('Band 5'), findsNothing);

      await tester.tap(find.text('6'));
      await tester.pump(const Duration(milliseconds: 50));

      expect(sentTo(DigidawMultibandCompressorSpecs.bands), [6]);
      expect(find.text('Band 6'), findsOneWidget);
      expect(find.text('Crossover 5'), findsOneWidget);
    });

    test('splits in the wrong order are pushed up, as in the engine', () {
      expect(orderedSplits([200, 100, 3000]), [200, 200, 3000]);
    });

    test('the header always moves a split, a band only near one', () {
      const splits = [200.0, 2000.0];
      expect(MultibandPainter.handleAt(splits, const Offset(0.9, 0.05)), (
        isSplit: true,
        index: 1,
      ));
      expect(MultibandPainter.handleAt(splits, const Offset(0.9, 0.5)), (
        isSplit: false,
        index: 2,
      ));
    });
  });

  testWidgets('a drag on the OTT graph moves the closest threshold', (
    tester,
  ) async {
    await pump(
      tester,
      _plugins.firstWhere((plugin) => plugin.name == 'OTT compressor'),
    );
    final graph = tester.getRect(graphOf<MultibandPainter>());

    // Just below the lower threshold of the middle band, and just above the
    // upper one.
    for (final (y, spec) in [
      (0.76, DigidawOttCompressorSpecs.band1Below),
      (0.48, DigidawOttCompressorSpecs.band1Above),
    ]) {
      final gesture = await tester.startGesture(
        graph.topLeft + Offset(graph.width / 2, graph.height * y),
        kind: PointerDeviceKind.mouse,
      );
      await gesture.moveBy(const Offset(0, 20));
      await tester.pump(const Duration(milliseconds: 16));
      await gesture.moveBy(const Offset(0, 1));
      await gesture.up();
      await tester.pump(const Duration(milliseconds: 16));
      expect(sentTo(spec), isNotEmpty);
    }
  });

  testWidgets('a drag on the limiter graph moves the ceiling', (tester) async {
    await pump(
      tester,
      _plugins.firstWhere((plugin) => plugin.name == 'limiter'),
    );
    await dragOn(tester, graphOf<LimiterPainter>(), const Offset(0, -26));
    // From -12 dB in the middle, a tenth of 48 dB up.
    expect(sentTo(DigidawLimiterSpecs.ceiling).last, closeTo(-7.2, 0.3));
  });

  testWidgets('a drag on the gate graph moves the threshold', (tester) async {
    await pump(
      tester,
      _plugins.firstWhere((plugin) => plugin.name == 'noise gate'),
    );
    await dragOn(tester, graphOf<NoiseGateCurvePainter>(), const Offset(50, 0));
    expect(sentTo(DigidawNoiseGateSpecs.threshold).last, greaterThan(-40));
  });

  test('a gate opens, holds, and closes', () {
    const settings = (
      thresholdDb: -40.0,
      hysteresisDb: 4.0,
      rangeDb: 80.0,
      attackMs: 10.0,
      holdMs: 50.0,
      releaseMs: 100.0,
      lookaheadMs: 0.0,
    );
    double gainAt(double ms) => NoiseGateTimePainter.gainAt(settings, 100, ms);

    expect(gainAt(-1), closeTo(0.0001, 1e-9));
    expect(gainAt(10), closeTo(0.95, 0.001));
    expect(gainAt(149), closeTo(1, 0.001));
    expect(gainAt(250), closeTo(0.05, 0.001));
  });

  test('the limiter graph stands still once all of it is silent', () {
    final history = LimiterHistory();
    var repaints = 0;
    history.addListener(() => repaints++);
    const silence = (levelDb: GainMeters.floorDb, reductionDb: 0.0);

    history.add(silence);
    expect(repaints, 0);
    history.add((levelDb: -6, reductionDb: 3));
    for (var moment = 0; moment < LimiterHistory.length + 50; moment++) {
      history.add(silence);
    }
    expect(repaints, LimiterHistory.length + 1);
    expect(history[0], silence);
  });

  testWidgets('the mid/side EQ edits the signal that is chosen', (
    tester,
  ) async {
    final plugin = _plugins.firstWhere(
      (plugin) => plugin.name == 'mid/side EQ',
    );
    await pump(tester, plugin);
    final graph = find.byWidgetPredicate(
      (widget) =>
          widget is CustomPaint &&
          widget.painter.runtimeType.toString() == '_EqResponsePainter',
    );

    // The fifth band is at 1 kHz and 0 dB.
    Future<void> dragBand() async {
      final box = tester.getRect(graph);
      final x = box.left + box.width * math.log(1000 / 20) / math.log(1000);
      final gesture = await tester.startGesture(
        Offset(x, box.center.dy),
        kind: PointerDeviceKind.mouse,
      );
      for (var step = 0; step < 8; step++) {
        await gesture.moveBy(const Offset(0, -10));
        await tester.pump(const Duration(milliseconds: 16));
      }
      await gesture.up();
      await tester.pump(const Duration(milliseconds: 16));
    }

    await dragBand();
    expect(sentTo(DigidawMidSideEQSpecs.midBand4Gain).last, greaterThan(0));

    await tester.tap(find.text('Side'));
    await tester.pump(const Duration(milliseconds: 50));
    await dragBand();
    expect(sentTo(DigidawMidSideEQSpecs.sideBand4Gain).last, greaterThan(0));
  });

  group('parametric EQ graph', () {
    Rect graphRect(WidgetTester tester) => tester.getRect(
      find.byWidgetPredicate(
        (widget) =>
            widget is CustomPaint &&
            widget.painter.runtimeType.toString() == '_EqResponsePainter',
      ),
    );

    /// Where a band of a new equalizer is.
    Offset placeOf(WidgetTester tester, double hz) {
      final graph = graphRect(tester);
      return Offset(
        graph.left + graph.width * math.log(hz / 20) / math.log(1000),
        graph.center.dy,
      );
    }

    Future<void> pumpEq(
      WidgetTester tester, {
      Size size = const Size(1280, 720),
    }) => pump(
      tester,
      _plugins.firstWhere((plugin) => plugin.name == 'parametric EQ'),
      size: size,
    );

    Future<void> settle(WidgetTester tester) async {
      for (var frame = 0; frame < 5; frame++) {
        await tester.pump(const Duration(milliseconds: 50));
      }
    }

    testWidgets('a click on a band edits all of it', (tester) async {
      await pumpEq(tester);
      expect(find.text('Band 5'), findsNothing);

      await tester.tapAt(placeOf(tester, 1000));
      await settle(tester);
      expect(find.text('Band 5'), findsOneWidget);

      await tester.tap(find.widgetWithText(OutlinedButton, 'Peaking'));
      await settle(tester);
      await tester.tap(find.widgetWithText(MenuItemButton, 'Notch'));
      await settle(tester);
      expect(sentTo(DigiParametricEQSpecs.band4Type), [6]);
      expect(find.text('Band 5'), findsOneWidget);

      await tester.tap(find.widgetWithText(OutlinedButton, 'Db12'));
      await settle(tester);
      await tester.tap(find.widgetWithText(MenuItemButton, 'Db48'));
      await settle(tester);
      expect(sentTo(DigiParametricEQSpecs.band4Slope), [3]);

      await tester.tap(find.byTooltip('Reset to default'));
      await settle(tester);
      expect(sentTo(DigiParametricEQSpecs.band4Freq), [1000]);
      expect(sentTo(DigiParametricEQSpecs.band4Type), [0]);
      expect(sentTo(DigiParametricEQSpecs.band4Slope), [0]);
    });

    testWidgets('a band that is switched off can be switched on again', (
      tester,
    ) async {
      await pumpEq(tester);
      final toggle = find.bySemanticsLabel('Active');

      await tester.tapAt(placeOf(tester, 1000));
      await settle(tester);
      await tester.tap(toggle);
      await settle(tester);
      await tester.tap(find.byTooltip('Close'));
      await settle(tester);
      expect(find.text('Band 5'), findsNothing);

      await tester.tapAt(placeOf(tester, 1000));
      await settle(tester);
      await tester.tap(toggle);
      await settle(tester);
      expect(sentTo(DigiParametricEQSpecs.band4Active), [0, 1]);
    });

    testWidgets('the editor stays put while its knob moves the band', (
      tester,
    ) async {
      await pumpEq(tester);
      await tester.tapAt(placeOf(tester, 1000));
      await settle(tester);

      final title = find.text('Band 5');
      final before = tester.getTopLeft(title);
      final knob = find.byWidgetPredicate(
        (widget) =>
            widget is DigidawParameterKnob && widget.style?.label == 'Freq',
      );
      await dragOn(tester, knob, const Offset(0, -40));
      expect(sentTo(DigiParametricEQSpecs.band4Freq).last, greaterThan(1000));
      expect(tester.getTopLeft(title), before);
    });

    testWidgets('dragging the band moves its open editor', (tester) async {
      await pumpEq(tester);
      final place = placeOf(tester, 1000);
      await tester.tapAt(place);
      await settle(tester);
      final title = find.text('Band 5');
      final before = tester.getTopLeft(title);

      final gesture = await tester.startGesture(
        place,
        kind: PointerDeviceKind.mouse,
      );
      for (var step = 0; step < 10; step++) {
        await gesture.moveBy(const Offset(-20, 0));
        await tester.pump(const Duration(milliseconds: 16));
      }
      expect(title, findsNothing);
      await gesture.up();
      await settle(tester);
      expect(tester.getTopLeft(title).dx, closeTo(before.dx - 200, 1));
    });

    testWidgets('scrolling on a band changes its Q', (tester) async {
      await pumpEq(tester);
      final mouse = TestPointer(1, PointerDeviceKind.mouse);

      // Away from every band, nothing happens.
      mouse.hover(graphRect(tester).topCenter + const Offset(0, 10));
      await tester.sendEventToBinding(mouse.scroll(const Offset(0, -100)));
      mouse.hover(placeOf(tester, 1000));
      await tester.sendEventToBinding(mouse.scroll(const Offset(0, -100)));
      await tester.sendEventToBinding(mouse.scroll(const Offset(0, 200)));

      final sent = sentTo(DigiParametricEQSpecs.band4Q);
      final start = DigiParametricEQSpecs.band4Q.defaultValue;
      expect(sent, hasLength(2));
      expect(sent.first, greaterThan(start));
      expect(sent.last, lessThan(start));
    });

    testWidgets('scrolling on a touchpad is one edit of the Q', (tester) async {
      await pumpEq(tester);
      final gesture = await tester.createGesture(
        kind: PointerDeviceKind.trackpad,
      );
      await gesture.panZoomStart(placeOf(tester, 1000));
      for (final pan in [30.0, 60.0, 90.0]) {
        await gesture.panZoomUpdate(placeOf(tester, 1000), pan: Offset(0, pan));
      }
      await gesture.panZoomEnd();
      await tester.pump();

      expect(sentTo(DigiParametricEQSpecs.band4Q), hasLength(3));
      verify(
        () => api.crateApiPluginEndPluginParameterEdit(
          ctx: any(named: 'ctx'),
          target: any(named: 'target'),
          paramId: UiParamId.id(DigiParametricEQSpecs.band4Q.id),
        ),
      ).called(1);
      verifyNever(
        () => api.crateApiPluginSetPluginParameter(
          ctx: any(named: 'ctx'),
          target: any(named: 'target'),
          paramId: UiParamId.id(DigiParametricEQSpecs.band4Gain.id),
          value: any(named: 'value'),
        ),
      );
    });

    testWidgets('the keyboard chooses a band, opens it and closes it', (
      tester,
    ) async {
      await pumpEq(tester);
      final graph = find.byWidgetPredicate(
        (widget) =>
            widget is Focus &&
            widget.focusNode?.debugLabel == 'Equalizer graph',
      );
      tester.widget<Focus>(graph).focusNode!.requestFocus();
      await tester.pump();

      await tester.sendKeyEvent(LogicalKeyboardKey.arrowRight);
      await tester.sendKeyEvent(LogicalKeyboardKey.arrowRight);
      await tester.sendKeyEvent(LogicalKeyboardKey.enter);
      await settle(tester);
      expect(find.text('Band 2'), findsOneWidget);

      await tester.sendKeyEvent(LogicalKeyboardKey.escape);
      await settle(tester);
      expect(find.text('Band 2'), findsNothing);

      await tester.sendKeyEvent(LogicalKeyboardKey.arrowLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.enter);
      await settle(tester);
      expect(find.text('Band 1'), findsOneWidget);
    });

    testWidgets('the editor fits narrow and short windows', (tester) async {
      for (final size in const [Size(400, 700), Size(844, 390)]) {
        await pumpEq(tester, size: size);
        for (final hz in [60.0, 1000.0, 8000.0]) {
          await tester.tapAt(placeOf(tester, hz));
          await settle(tester);
          final editor = tester.getRect(
            find.ancestor(
              of: find.byTooltip('Close'),
              matching: find.byType(SingleChildScrollView),
            ),
          );
          expect((Offset.zero & size).contains(editor.topLeft), isTrue);
          expect((Offset.zero & size).contains(editor.bottomRight), isTrue);
          expect(editor.contains(placeOf(tester, hz)), isFalse);
          expect(tester.takeException(), isNull);

          await tester.tap(find.byTooltip('Close'));
          await settle(tester);
        }
      }
    });
  });

  test('meters fall slowly and rise at once', () {
    final meters = GainMeters(2)
      ..receive([-6, 3, -100, 0])
      ..receive([-40, 1, -20, 0]);

    expect(meters[0].levelDb, closeTo(-7.2, 1e-9));
    expect(meters[0].reductionDb, 1);
    expect(meters[1].levelDb, -20);
  });

  test('bass and highs fade at their own rate', () {
    const DecaySpectrum spectrum = (
      decaySeconds: 2,
      bass: 1.5,
      crossoverHz: 250,
      dampingHz: 5000,
    );
    expect(decayShareAt(spectrum, 20), closeTo(1.5, 0.01));
    expect(decayShareAt(spectrum, 1000), closeTo(1, 0.05));
    expect(decayShareAt(spectrum, 5000), closeTo(0.5, 0.01));

    const DecaySpectrum undamped = (
      decaySeconds: 2,
      bass: 1,
      crossoverHz: 250,
      dampingHz: null,
    );
    expect(decayShareAt(undamped, 20000), 1);
  });

  test('the reverb timeline shows the whole tail', () {
    for (final decay in [0.2, 1.8, 4.5, 8.0, 20.0]) {
      expect(reverbWindowSeconds(decay), greaterThan(decay));
    }
    expect(reverbLevelDb(1), 0);
    expect(reverbLevelDb(0.5), closeTo(-6.02, 0.01));
    expect(reverbLevelDb(0), -60);
  });

  _Plugin named(String name) =>
      _plugins.firstWhere((plugin) => plugin.name == name);

  void expectOneEditOf(UiPluginParameter spec) => verify(
    () => api.crateApiPluginEndPluginParameterEdit(
      ctx: any(named: 'ctx'),
      target: any(named: 'target'),
      paramId: UiParamId.id(spec.id),
    ),
  ).called(1);

  group('chorus, flanger, and phaser', () {
    testWidgets('the tempo replaces the rate', (tester) async {
      await pump(tester, named('chorus'));
      expect(find.text('Rate'), findsOneWidget);

      await tester.tap(find.byType(Switch));
      await tester.pump(const Duration(milliseconds: 50));

      expect(sentTo(DigidawChorusSpecs.sync), [1]);
      expect(find.text('Rate'), findsNothing);
      expect(find.text('Division'), findsOneWidget);
    });

    testWidgets('dragging the chorus graph up adds delay', (tester) async {
      await pump(tester, named('chorus'));

      await dragOn(tester, graphOf<ChorusPainter>(), const Offset(0, -50));

      // The centre is at 18 ms, and the drag goes on from there.
      expect(sentTo(DigidawChorusSpecs.delay).last, greaterThan(20));
      expectOneEditOf(DigidawChorusSpecs.delay);
    });

    testWidgets('dragging the notches moves them', (tester) async {
      await pump(tester, named('flanger'));
      await dragOn(
        tester,
        graphOf<FlangerResponsePainter>(),
        const Offset(50, 0),
      );
      // The centre, 632 Hz, is the first notch of a delay of 0.79 ms.
      expect(sentTo(DigidawFlangerSpecs.delay).last, lessThan(0.79));

      await pump(tester, named('phaser'));
      await dragOn(
        tester,
        graphOf<PhaserResponsePainter>(),
        const Offset(50, 0),
      );
      expect(sentTo(DigidawPhaserSpecs.centre).last, greaterThan(632));
    });
  });

  group('distortions', () {
    testWidgets('the curve drags by less than a step at a time', (
      tester,
    ) async {
      await pump(tester, named('distortion'));
      final graph = graphOf<TransferCurvePainter>();
      final gesture = await tester.startGesture(
        tester.getCenter(graph),
        kind: PointerDeviceKind.mouse,
      );
      for (var step = 0; step < 60; step++) {
        await gesture.moveBy(const Offset(1, -1));
        await tester.pump(const Duration(milliseconds: 16));
      }
      await gesture.up();

      final size = tester.getSize(graph);
      expect(
        sentTo(DigidawDistortionSpecs.bias).last,
        closeTo(-120 / size.width, 0.02),
      );
      expect(
        sentTo(DigidawDistortionSpecs.drive).last,
        closeTo(12 + 60 / size.height * 48, 1),
      );
      expectOneEditOf(DigidawDistortionSpecs.bias);
      expectOneEditOf(DigidawDistortionSpecs.drive);
    });

    testWidgets('the filter only works when it has a position', (tester) async {
      await pump(tester, named('distortion'));
      expect(
        tester.widget<PluginInactive>(find.byType(PluginInactive)).inactive,
        isTrue,
      );

      await tester.tap(find.text('Before'));
      await tester.pump(const Duration(milliseconds: 50));

      expect(
        tester.widget<PluginInactive>(find.byType(PluginInactive)).inactive,
        isFalse,
      );
    });

    testWidgets('a point of the curve stops at its neighbour', (tester) async {
      await pump(tester, named('wave shaper'));
      await tester.tap(find.text('Add point'));
      await tester.pump(const Duration(milliseconds: 50));
      expect(find.text('Point 2 of 3'), findsOneWidget);
      expect(sentTo(DigidawWaveShaperSpecs.point2On), [1]);

      await dragOn(
        tester,
        graphOf<TransferCurvePainter>(),
        const Offset(2000, -95),
      );

      // Its place is after that of the last point, so it stays a step away.
      expect(sentTo(DigidawWaveShaperSpecs.point2X).last, 0.999);
      expect(
        sentTo(DigidawWaveShaperSpecs.point2Y).last,
        closeTo(95 / 178, 0.02),
      );
      expectOneEditOf(DigidawWaveShaperSpecs.point2X);
    });

    testWidgets('a double click adds and removes points', (tester) async {
      await pump(tester, named('wave shaper'));
      final graph = graphOf<TransferCurvePainter>();

      Future<void> doubleClick(Offset at) async {
        await tester.tapAt(at);
        await tester.pump(const Duration(milliseconds: 60));
        await tester.tapAt(at);
        await tester.pump(const Duration(milliseconds: 400));
      }

      final at = tester.getCenter(graph) + const Offset(60, -80);
      await doubleClick(at);
      expect(find.text('Point 2 of 3'), findsOneWidget);

      await doubleClick(at);
      expect(find.text('Point 1 of 2'), findsOneWidget);

      // Two points have to stay.
      await doubleClick(tester.getBottomLeft(graph) + const Offset(2, -2));
      expect(find.text('Point 1 of 2'), findsOneWidget);
    });

    testWidgets('a starting curve replaces the points', (tester) async {
      await pump(tester, named('wave shaper'));
      await tester.tap(find.text('Line'));
      await tester.pump(const Duration(milliseconds: 400));
      await tester.tap(find.text('Sine').hitTestable());
      // The menu closes in one frame and acts after it.
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pump(const Duration(milliseconds: 400));

      expect(find.text('Point 1 of 7'), findsOneWidget);
      expect(find.text('Sine'), findsOneWidget);

      await tester.tap(find.text('Remove point'));
      await tester.pump(const Duration(milliseconds: 50));
      expect(find.text('Custom'), findsOneWidget);
    });
  });

  testWidgets('the tap controls only work in the MultiTap type', (
    tester,
  ) async {
    await pump(tester, _plugins[0]);
    PluginInactive taps() => tester.widget(find.byType(PluginInactive));
    expect(taps().inactive, isTrue);

    await tester.tap(find.text('MultiTap'));
    await tester.pump(const Duration(milliseconds: 50));

    expect(taps().inactive, isFalse);
  });

  testWidgets('the pitch ruler snaps to semitones unless Shift is held', (
    tester,
  ) async {
    await pump(tester, _plugins[1]);

    await dragOn(tester, graphOf<PitchRulerPainter>(), const Offset(57, 0));
    final snapped = sentTo(PitchShifterSpecs.enginePitchCents);
    expect(snapped.every((cents) => cents % 100 == 0), isTrue);

    await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
    await dragOn(tester, graphOf<PitchRulerPainter>(), const Offset(57, 0));
    await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
    final fine = sentTo(PitchShifterSpecs.enginePitchCents);
    expect(fine.any((cents) => cents % 100 != 0), isTrue);
  });

  testWidgets('dragging the stereo field turns and widens the image', (
    tester,
  ) async {
    await pump(tester, _plugins[3]);

    await dragOn(tester, graphOf<StereoFieldPainter>(), const Offset(60, -60));

    expect(sentTo(DigidawStereoShaperSpecs.rotation).last, greaterThan(0));
    expect(sentTo(DigidawStereoShaperSpecs.width).last, greaterThan(1));
  });

  testWidgets('dragging the filter curve sets its frequency', (tester) async {
    await pump(tester, _plugins[4]);

    await dragOn(
      tester,
      graphOf<FilterResponsePainter>(),
      const Offset(120, 0),
    );

    // The middle of the scale from 20 Hz to 20 kHz is about 632 Hz.
    expect(sentTo(KarbeatzerV2Specs.filterFreq).last, greaterThan(632));
  });

  testWidgets('a knob turns with the arrow keys', (tester) async {
    await pump(tester, _plugins[1]);
    final knob = find.descendant(
      of: find.byType(DigidawParameterKnob),
      matching: find.byType(GestureDetector),
    );
    Focus.of(tester.element(knob)).requestFocus();
    await tester.pump();

    await tester.sendKeyEvent(LogicalKeyboardKey.arrowUp);
    await tester.pump();

    expect(sentTo(PitchShifterSpecs.enginePitchCents), [1]);
  });

  group('knob taper', () {
    test('a logarithmic knob gives each octave the same turn', () {
      const taper = KnobTaper.logarithmic;
      final low =
          taper.toPosition(200, 20, 20000) - taper.toPosition(100, 20, 20000);
      final high =
          taper.toPosition(8000, 20, 20000) - taper.toPosition(4000, 20, 20000);
      expect(low, closeTo(high, 1e-9));
    });

    test('positions convert back to their value', () {
      for (final taper in KnobTaper.values) {
        final position = taper.toPosition(440, 20, 20000);
        expect(taper.toValue(position, 20, 20000), closeTo(440, 1e-6));
      }
    });
  });

  group('delay echoes', () {
    const base = (
      type: DelayType.feedback,
      delayMs: 100.0,
      feedback: 0.5,
      dry: 1.0,
      wet: 1.0,
      gain: 1.0,
      tapCount: 2,
      tapDecay: 0.5,
    );
    EchoSettings of(DelayType type) => (
      type: type,
      delayMs: base.delayMs,
      feedback: base.feedback,
      dry: base.dry,
      wet: base.wet,
      gain: base.gain,
      tapCount: base.tapCount,
      tapDecay: base.tapDecay,
    );

    test('get quieter by the feedback', () {
      final echoes = echoesOf(base, 300);
      expect(echoes.map((echo) => echo.ms), [100, 200, 300]);
      expect(echoes.map((echo) => echo.level), [1, 0.5, 0.25]);
    });

    test('change sides in ping-pong', () {
      final echoes = echoesOf(of(DelayType.pingPong), 300);
      expect(echoes.map((echo) => echo.isRight), [false, true, false]);
    });

    test('split the delay time between the taps', () {
      final echoes = echoesOf(of(DelayType.multiTap), 200);
      expect(echoes.map((echo) => echo.ms), [50, 100, 150, 200]);
      expect(echoes[0].level, closeTo(2 / 3, 1e-9));
      expect(echoes[1].level, closeTo(1 / 3, 1e-9));
      expect(echoes[2].level, closeTo(1 / 3, 1e-9));
    });

    test('are gone when the delay is off', () {
      expect(echoesOf(of(DelayType.off), 300), isEmpty);
    });
  });

  test('ducking follows the ratio above the knee and the mix levels', () {
    const settings = (
      threshold: -20.0,
      ratio: 4.0,
      knee: 6.0,
      attackMs: 5.0,
      releaseMs: 50.0,
      lookaheadMs: 0.0,
      makeupDb: 0.0,
      wet: 1.0,
      dry: 0.0,
    );
    expect(reductionFor(settings, -40), 0);
    expect(reductionFor(settings, 0), closeTo(15, 1e-9));
    // At the threshold the soft knee is at an eighth of its width.
    expect(reductionFor(settings, -20), closeTo(6 / 8 * 0.75, 1e-9));
    expect(outputGainDb(settings, 15), closeTo(-15, 1e-9));
  });

  test('the stereo image matches the plugin at its limits', () {
    const neutral = (
      source: StereoSource.stereo,
      invertLeft: false,
      invertRight: false,
      width: 1.0,
      midDb: 0.0,
      sideDb: 0.0,
      rotation: 0.0,
      balance: 0.0,
      outputDb: 0.0,
    );
    final same = stereoImageOf(neutral, 1, 0);
    expect(same.left, closeTo(1, 1e-9));
    expect(same.right, closeTo(0, 1e-9));

    const turned = (
      source: StereoSource.stereo,
      invertLeft: false,
      invertRight: false,
      width: 0.0,
      midDb: 0.0,
      sideDb: 0.0,
      rotation: 45.0,
      balance: 0.0,
      outputDb: 0.0,
    );
    final right = stereoImageOf(turned, 0.5, 0.5);
    expect(right.left, closeTo(0, 1e-9));
    expect(right.right, greaterThan(0.5));
  });

  test('the filter curve is 3 dB down at the cutoff for each stage', () {
    SynthFilterSettings lowPass(int order) => (
      type: SynthFilterType.lowPass,
      freq: 1000,
      q: 0.70710678,
      order: order,
      sampleRate: 48000,
    );
    expect(filterGainDb(lowPass(1), 1000), closeTo(-3.01, 0.01));
    expect(filterGainDb(lowPass(2), 1000), closeTo(-6.02, 0.01));
    expect(filterGainDb(lowPass(1), 20), closeTo(0, 0.01));
  });

  test('envelope points read back the time they were drawn at', () {
    const values = (attack: 10.0, decay: 200.0, sustain: 0.7, release: 500.0);
    const layout = EnvelopeLayout(values);
    final moved = layout.moved(
      EnvelopeHandle.release,
      Offset(layout.releaseEnd, 0.5),
    );
    expect(moved.release, closeTo(500, 1e-6));
    expect(layout.nearest(0), EnvelopeHandle.attack);
    expect(layout.nearest(1), EnvelopeHandle.release);
  });
}
