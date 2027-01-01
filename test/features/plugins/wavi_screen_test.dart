import 'dart:typed_data';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/core/widgets/shortcut_focus_anchor.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_clip_editor.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_curve_editor.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_modulation.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_screen.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_table_editor.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/generated/plugins/plugins.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/plugin.dart';
import 'package:karbeat/src/rust/api/presets.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/wavi.dart';
import 'package:karbeat/src/rust/frb_generated.dart';
import 'package:mocktail/mocktail.dart';

class _MockDawContext extends Mock implements DawContext {}

class _MockRustLibApi extends Mock implements RustLibApi {}

const _generatorId = 3;
const _target = UiPluginTarget.generator(_generatorId);

int _undone = 0;

class _ProjectNotifier extends ProjectNotifier {
  final DawContext context = _MockDawContext();

  @override
  DawContext get dawContext => context;

  @override
  Future<Result<void>> undoLastAction() async {
    _undone++;
    return Result.ok(null);
  }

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

// =====================================
// What the engine answers
// =====================================

final _catalog = UiWaviCatalog(
  effects: const [
    UiWaviEffectKind(name: 'Empty', knobs: [], parts: []),
    UiWaviEffectKind(
      name: 'Distortion',
      knobs: [
        UiWaviKnob(
          name: 'Drive',
          unit: 'dB',
          scale: UiWaviScale.linear(from: 0, to: 48),
        ),
        UiWaviKnob(
          name: 'Shape',
          unit: '',
          scale: UiWaviScale.choice(names: ['Soft', 'Hard', 'Fold']),
        ),
      ],
      parts: [],
    ),
    UiWaviEffectKind(name: 'Split Bands', knobs: [], parts: ['Lows', 'Highs']),
    UiWaviEffectKind(name: 'Convolution', knobs: [], parts: []),
  ],
  impulses: const ['Room', 'Hall'],
  sources: WaviSpecs.mod0Source.choices,
  destinations: [
    UiWaviDestination(
      index: 53,
      name: 'Filter 1 Cutoff',
      paramId: WaviSpecs.filter0Cutoff.id,
    ),
    UiWaviDestination(
      index: 1,
      name: 'Osc A Position',
      paramId: WaviSpecs.osc0WtPos.id,
    ),
  ],
);

const _empty = UiWaviEffect(kind: 0, splitPart: 0, impulse: 0);

UiWaviChain _chain(List<int> kinds) => UiWaviChain(
  effects: [
    for (var slot = 0; slot < 8; slot++)
      slot < kinds.length ? _empty.copyWith(kind: kinds[slot]) : _empty,
  ],
  order: Uint32List.fromList([0, 1, 2, 3, 4, 5, 6, 7]),
);

final _patch = UiWaviPatch(
  tables: const [null, null, null],
  sources: const [null, null, null],
  lfos: [
    for (var lfo = 0; lfo < 4; lfo++)
      const UiWaviLfo(
        shape: [
          UiWaviPoint(x: 0, y: -1, tension: 0),
          UiWaviPoint(x: 0.5, y: 1, tension: 0),
          UiWaviPoint(x: 1, y: -1, tension: 0),
        ],
        path: [
          UiWaviPoint(x: 0.5, y: 0, tension: 0),
          UiWaviPoint(x: 1, y: 1, tension: 0),
        ],
      ),
  ],
  steps: [
    for (var step = 0; step < 16; step++)
      const UiWaviStep(enabled: true, level: 1, transpose: 0),
  ],
  clips: [
    for (var clip = 0; clip < 12; clip++)
      const UiWaviClip(
        beats: 4,
        notes: [UiWaviNote(beat: 1, beats: 1, key: 64, velocity: 100)],
      ),
  ],
  rack: [
    _chain([2, 1, 3]),
    _chain([]),
    _chain([]),
  ],
);

void main() {
  final api = _MockRustLibApi();

  /// Parameters the test starts with instead of their usual values.
  final changed = <int, double>{};

  Future<void> settle(WidgetTester tester) async {
    // The screen polls telemetry every frame, so it never settles.
    for (var frame = 0; frame < 5; frame++) {
      await tester.pump(const Duration(milliseconds: 60));
    }
  }

  Future<void> pump(
    WidgetTester tester, {
    Size size = const Size(1400, 1800),
    Widget screen = const WaviScreen(target: _target),
  }) async {
    tester.view.physicalSize = size;
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [projectProvider.overrideWith(_ProjectNotifier.new)],
        child: MaterialApp(home: screen),
      ),
    );
    await settle(tester);
  }

  Future<void> tap(WidgetTester tester, Finder finder) async {
    await tester.tap(finder);
    await settle(tester);
  }

  /// Taps twice at [at], quickly enough for a double click.
  Future<void> doubleTap(WidgetTester tester, Offset at) async {
    await tester.tapAt(at);
    await tester.pump(const Duration(milliseconds: 60));
    await tester.tapAt(at);
    await settle(tester);
  }

  /// Drags in steps with a frame between them, as a real pointer does.
  Future<void> drag(WidgetTester tester, Offset from, Offset to) async {
    final gesture = await tester.startGesture(
      from,
      kind: PointerDeviceKind.mouse,
    );
    for (var step = 0; step < 10; step++) {
      await gesture.moveBy((to - from) / 10);
      await tester.pump(const Duration(milliseconds: 16));
    }
    await gesture.up();
    await settle(tester);
  }

  List<double> sentTo(UiPluginParameter spec) => verify(
    () => api.crateApiPluginSetPluginParameter(
      ctx: any(named: 'ctx'),
      target: any(named: 'target'),
      paramId: UiParamId.id(spec.id),
      value: captureAny(named: 'value'),
    ),
  ).captured.cast<double>();

  setUpAll(() {
    registerFallbackValue(_MockDawContext());
    registerFallbackValue(_target);
    registerFallbackValue(const UiParamId.id(0));
    registerFallbackValue(const UiWaviLfo(shape: [], path: []));
    registerFallbackValue(const UiWaviClip(beats: 4, notes: []));
    registerFallbackValue(_empty);
    registerFallbackValue(const UiWaviTableEdit.duplicate(frame: 0));
    RustLib.initMock(api: api);
  });

  setUp(() {
    reset(api);
    when(
      () => api.crateApiPresetsGetPluginPresets(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
      ),
    ).thenAnswer(
      (_) async => const UiPluginPresets(
        factory_: [
          UiPresetInfo(name: 'Init', category: 'Basic'),
          UiPresetInfo(name: 'Growl Bass', category: 'Bass'),
        ],
        saved: [],
      ),
    );
    changed.clear();
    _undone = 0;
    when(
      () => api.crateApiPluginGetPluginParameterSpecs(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
      ),
    ).thenAnswer(
      (_) async => [
        for (final spec in WaviSpecs.allParameters)
          spec.copyWith(value: changed[spec.id] ?? spec.value),
      ],
    );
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
    when(
      () => api.crateApiProjectGetAudioSourceList(ctx: any(named: 'ctx')),
    ).thenAnswer((_) async => {});
    when(() => api.crateApiWaviWaviCatalog()).thenReturn(_catalog);
    when(
      () => api.crateApiWaviGetWaviPatch(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
      ),
    ).thenAnswer((_) async => _patch);
    when(
      () => api.crateApiWaviGetWaviTable(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        oscillator: any(named: 'oscillator'),
        builtin: any(named: 'builtin'),
      ),
    ).thenAnswer(
      (_) async => UiWaviTable(
        name: 'Basic Shapes',
        frames: 3,
        overview: Float32List(3 * 128),
        points: 128,
      ),
    );
    when(
      () => api.crateApiWaviGetWaviFrame(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        oscillator: any(named: 'oscillator'),
        builtin: any(named: 'builtin'),
        frame: any(named: 'frame'),
      ),
    ).thenAnswer(
      (_) async =>
          UiWaviFrame(samples: Float32List(2048), harmonics: Float32List(128)),
    );
    when(
      () => api.crateApiWaviAssignWaviModulation(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        source: any(named: 'source'),
        destination: any(named: 'destination'),
        amount: any(named: 'amount'),
      ),
    ).thenAnswer((_) async => 0);
    when(
      () => api.crateApiWaviSetWaviLfo(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        lfo: any(named: 'lfo'),
        drawing: any(named: 'drawing'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiWaviSetWaviClip(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        index: any(named: 'index'),
        clip: any(named: 'clip'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiWaviSetWaviSteps(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        steps: any(named: 'steps'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiWaviAddWaviEffect(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        chain: any(named: 'chain'),
        kind: any(named: 'kind'),
      ),
    ).thenAnswer((_) async => 3);
    when(
      () => api.crateApiWaviMoveWaviEffect(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        chain: any(named: 'chain'),
        from: any(named: 'from'),
        to: any(named: 'to'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiWaviSetWaviEffectOptions(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        chain: any(named: 'chain'),
        slot: any(named: 'slot'),
        options: any(named: 'options'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiWaviEditWaviTable(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        oscillator: any(named: 'oscillator'),
        edit: any(named: 'edit'),
      ),
    ).thenAnswer((_) async {});
  });

  // =====================================
  // Layout
  // =====================================

  const pages = ['Sound', 'Modulation', 'Matrix', 'Effects', 'Arp & Clips'];

  for (final size in const [Size(400, 700), Size(844, 390), Size(1400, 900)]) {
    testWidgets('every page fits ${size.width} by ${size.height}', (
      tester,
    ) async {
      changed[WaviSpecs.osc1Mode.id] = 1;
      changed[WaviSpecs.osc2Mode.id] = 2;
      changed[WaviSpecs.lfo0Mode.id] = 4;
      changed[WaviSpecs.mod0Source.id] = 1;
      changed[WaviSpecs.mod0Destination.id] = 53;
      await pump(tester, size: size);
      expect(tester.takeException(), isNull);
      for (final source in ['Osc B', 'Osc C', 'Sub', 'Noise']) {
        await tester.ensureVisible(find.text(source).first);
        await tap(tester, find.text(source).first);
        expect(tester.takeException(), isNull, reason: source);
      }
      for (final page in pages) {
        await tester.ensureVisible(find.text(page).first);
        await tap(tester, find.text(page).first);
        expect(tester.takeException(), isNull, reason: page);
      }
    });
  }

  // =====================================
  // Presets and modulation
  // =====================================

  testWidgets('the picker loads a preset', (tester) async {
    when(
      () => api.crateApiPresetsLoadFactoryPreset(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        index: any(named: 'index'),
      ),
    ).thenAnswer((_) async {});
    await pump(tester);
    await tap(tester, find.text('No preset'));
    await tap(tester, find.text('Bass').hitTestable());
    await tap(tester, find.text('Growl Bass').hitTestable());

    verify(
      () => api.crateApiPresetsLoadFactoryPreset(
        ctx: any(named: 'ctx'),
        target: _target,
        index: 1,
      ),
    ).called(1);
  });

  testWidgets('the presets of a category stay open in the workspace', (
    tester,
  ) async {
    await pump(
      tester,
      screen: const ShortcutFocusAnchor(child: WaviScreen(target: _target)),
    );
    await tap(tester, find.text('No preset'));
    final mouse = await tester.createGesture(kind: PointerDeviceKind.mouse);
    addTearDown(mouse.removePointer);
    await mouse.addPointer(location: Offset.zero);
    await mouse.moveTo(tester.getCenter(find.text('Bass').hitTestable()));
    await settle(tester);

    expect(find.text('Growl Bass').hitTestable(), findsOneWidget);
  });

  testWidgets('a source dropped on a knob moves it', (tester) async {
    await pump(tester);
    final chip = find.widgetWithText(ModulationSourceChip, 'LFO 2');
    final knob = find.ancestor(
      of: find.text('Cutoff').first,
      matching: find.byType(ModulationTarget),
    );
    await drag(tester, tester.getCenter(chip), tester.getCenter(knob));

    verify(
      () => api.crateApiWaviAssignWaviModulation(
        ctx: any(named: 'ctx'),
        generatorId: _generatorId,
        source: 7,
        destination: 53,
        amount: 0.25,
      ),
    ).called(1);
  });

  testWidgets('a modulated knob shows its range and its sources', (
    tester,
  ) async {
    changed[WaviSpecs.mod4Source.id] = 1;
    changed[WaviSpecs.mod4Destination.id] = 53;
    changed[WaviSpecs.mod4Amount.id] = -0.5;
    changed[WaviSpecs.filter0Cutoff.id] = WaviSpecs.filter0Cutoff.max;
    await pump(tester);

    final target = find.ancestor(
      of: find.text('Cutoff').first,
      matching: find.byType(ModulationTarget),
    );
    final knob = tester.widget<DigidawParameterKnob>(
      find.descendant(of: target, matching: find.byType(DigidawParameterKnob)),
    );
    expect(knob.style?.range, (from: 0.5, to: 1.0));

    await tap(tester, find.descendant(of: target, matching: find.text('1')));
    await tap(tester, find.byTooltip('Remove Envelope 1'));
    expect(sentTo(WaviSpecs.mod4Source), [0]);
  });

  test('sources that go both ways widen the range on both sides', () {
    WaviRow row(int source, double amount, {bool enabled = true}) => (
      index: 0,
      enabled: enabled,
      source: source,
      destination: 1,
      amount: amount,
    );
    expect(modulatedRange(0.5, []), isNull);
    expect(modulatedRange(0.5, [row(1, 0.25, enabled: false)]), isNull);
    expect(modulatedRange(0.5, [row(1, 0.25)]), (from: 0.5, to: 0.75));
    expect(modulatedRange(0.5, [row(5, -0.25)]), (from: 0.25, to: 0.75));
    expect(modulatedRange(0.9, [row(13, 0.5)]), (from: 0.9, to: 1.0));
  });

  testWidgets('the matrix adds a row', (tester) async {
    await pump(tester);
    await tap(tester, find.text('Matrix'));
    expect(find.text('Nothing is modulated yet.'), findsOneWidget);
    await tap(tester, find.text('Add modulation'));
    await tap(tester, find.text('Velocity').hitTestable().last);
    expect(sentTo(WaviSpecs.mod0Source), [21]);
  });

  // =====================================
  // Drawings, steps, and clips
  // =====================================

  List<UiWaviPoint> sentShape() =>
      (verify(
                () => api.crateApiWaviSetWaviLfo(
                  ctx: any(named: 'ctx'),
                  generatorId: _generatorId,
                  lfo: 0,
                  drawing: captureAny(named: 'drawing'),
                ),
              ).captured.single
              as UiWaviLfo)
          .shape;

  testWidgets('a point of an LFO can be dragged but not past its neighbour', (
    tester,
  ) async {
    await pump(tester);
    await tap(tester, find.text('Modulation').first);
    final drawing = tester.getRect(
      find.descendant(
        of: find.byType(WaviCurveEditor),
        matching: find.byWidgetPredicate(
          (widget) =>
              widget is CustomPaint && widget.painter is WaviCurvePainter,
        ),
      ),
    );
    await drag(
      tester,
      drawing.topCenter + const Offset(0, 2),
      drawing.centerRight + const Offset(200, 0),
    );

    final shape = sentShape();
    expect(shape, hasLength(3));
    expect(shape[1].x, 1);
    expect(shape[1].y, closeTo(0, 0.05));
  });

  testWidgets('a double click adds a point and removes it', (tester) async {
    await pump(tester);
    await tap(tester, find.text('Modulation').first);
    final drawing = tester.getRect(
      find.byWidgetPredicate(
        (widget) => widget is CustomPaint && widget.painter is WaviCurvePainter,
      ),
    );
    final place = drawing.topLeft + Offset(drawing.width / 4, 10);
    await doubleTap(tester, place);
    final shape = sentShape();
    expect(shape, hasLength(4));
    expect(shape[1].x, closeTo(0.25, 0.01));
  });

  testWidgets('a note of a clip can be moved and added', (tester) async {
    await pump(tester);
    await tap(tester, find.text('Arp & Clips'));
    UiWaviClip sent() =>
        verify(
              () => api.crateApiWaviSetWaviClip(
                ctx: any(named: 'ctx'),
                generatorId: _generatorId,
                index: 0,
                clip: captureAny(named: 'clip'),
              ),
            ).captured.last
            as UiWaviClip;

    // The roll starts at C5 (72), with 44 pixels of keys and rows of 14.
    final editor = tester.getTopLeft(find.byType(WaviClipEditor));
    final width = tester.getSize(find.byType(WaviClipEditor)).width - 46;
    Offset at(double beat, int key) =>
        editor + Offset(45 + beat / 4 * width, 1 + (72 - key) * 14 + 7);

    await drag(tester, at(1.5, 64), at(2.5, 62));
    final moved = sent().notes.single;
    expect((moved.beat, moved.beats, moved.key), (2, 1, 62));

    await doubleTap(tester, at(0.1, 60));
    final added = sent().notes.last;
    expect((added.beat, added.key), (0, 60));
  });

  testWidgets('a step can be switched off', (tester) async {
    await pump(tester);
    await tap(tester, find.text('Arp & Clips'));
    await tap(
      tester,
      find.descendant(
        of: find.bySemanticsLabel('Step on'),
        matching: find.byType(Switch),
      ),
    );
    final steps =
        verify(
              () => api.crateApiWaviSetWaviSteps(
                ctx: any(named: 'ctx'),
                generatorId: _generatorId,
                steps: captureAny(named: 'steps'),
              ),
            ).captured.single
            as List<UiWaviStep>;
    expect(steps.first.enabled, isFalse);
    expect(steps.skip(1).every((step) => step.enabled), isTrue);
  });

  // =====================================
  // Effects
  // =====================================

  testWidgets('effects can be added, moved, and sent a part of a split', (
    tester,
  ) async {
    await pump(tester);
    await tap(tester, find.text('Effects'));

    // The distortion is in slot 1, so its first knob is that slot's.
    expect(find.text('Drive'), findsOneWidget);
    await tap(tester, find.text('Hard'));
    await tap(tester, find.text('Fold').hitTestable());
    expect(sentTo(WaviSpecs.fx1P2), [1]);

    await tap(tester, find.text('Whole sound').first);
    await tap(tester, find.text('Highs').hitTestable());
    final options =
        verify(
              () => api.crateApiWaviSetWaviEffectOptions(
                ctx: any(named: 'ctx'),
                generatorId: _generatorId,
                chain: 0,
                slot: 1,
                options: captureAny(named: 'options'),
              ),
            ).captured.single
            as UiWaviEffect;
    expect(options.splitPart, 2);

    await tap(tester, find.byTooltip('Move down').first);
    verify(
      () => api.crateApiWaviMoveWaviEffect(
        ctx: any(named: 'ctx'),
        generatorId: _generatorId,
        chain: 0,
        from: 0,
        to: 1,
      ),
    ).called(1);

    await tap(tester, find.text('Add effect'));
    await tap(tester, find.text('Convolution').hitTestable().last);
    verify(
      () => api.crateApiWaviAddWaviEffect(
        ctx: any(named: 'ctx'),
        generatorId: _generatorId,
        chain: 0,
        kind: 3,
      ),
    ).called(1);
  });

  // =====================================
  // Wavetable editor
  // =====================================

  testWidgets('the wavetable editor draws and reports a wrong formula', (
    tester,
  ) async {
    await pump(
      tester,
      screen: WaviTableEditor(
        ctx: _MockDawContext(),
        generatorId: _generatorId,
        oscillator: 1,
        builtin: 0,
      ),
    );
    expect(find.text('Frame 1 of 3'), findsOneWidget);

    List<Object?> sent() => verify(
      () => api.crateApiWaviEditWaviTable(
        ctx: any(named: 'ctx'),
        generatorId: _generatorId,
        oscillator: 1,
        edit: captureAny(named: 'edit'),
      ),
    ).captured;

    final wave = tester.getRect(find.byType(PluginGraph).first);
    await drag(tester, wave.topLeft + const Offset(4, 4), wave.centerRight);
    final drawn = sent().single! as UiWaviTableEdit_Draw;
    expect(drawn.frame, 0);
    expect(drawn.samples.first, closeTo(0, 1));
    expect(drawn.samples[100], greaterThan(0.5));
    expect(drawn.samples.last, closeTo(0, 0.05));

    await tap(tester, find.text('Duplicate'));
    expect(sent().single, const UiWaviTableEdit.duplicate(frame: 0));
    expect(find.text('Frame 2 of 3'), findsOneWidget);

    when(
      () => api.crateApiWaviEditWaviTable(
        ctx: any(named: 'ctx'),
        generatorId: any(named: 'generatorId'),
        oscillator: any(named: 'oscillator'),
        edit: any(named: 'edit'),
      ),
    ).thenThrow(Exception('Unknown name "sni"'));
    await tester.enterText(find.byType(TextField), 'sni(x)');
    await tap(tester, find.text('Apply to this frame'));
    expect(find.textContaining('Unknown name "sni"'), findsOneWidget);
    expect(find.text('sni(x)'), findsOneWidget);
  });

  testWidgets('undo works on the screen and loads the patch again', (
    tester,
  ) async {
    await pump(tester);
    clearInteractions(api);
    await tap(tester, find.byTooltip('Undo'));
    expect(_undone, 1);
    verify(
      () => api.crateApiWaviGetWaviPatch(
        ctx: any(named: 'ctx'),
        generatorId: _generatorId,
      ),
    ).called(1);
  });
}
