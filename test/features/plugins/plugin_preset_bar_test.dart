import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_preset_bar.dart';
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

const _target = UiPluginTarget.generator(3);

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

/// The bar on a screen that refreshes after each change, as plugins do.
class _Screen extends StatefulWidget {
  const _Screen();

  @override
  State<_Screen> createState() => _ScreenState();
}

class _ScreenState extends State<_Screen> {
  int _revision = 0;

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(
      actions: [
        PluginPresetBar(
          target: _target,
          revision: _revision,
          replace: (change) async {
            final result = await attemptAsync(change);
            if (result.isOk()) setState(() => _revision++);
            return result.isOk();
          },
        ),
      ],
    ),
  );
}

void main() {
  final api = _MockRustLibApi();
  late UiPluginPresets presets;

  Future<void> pump(WidgetTester tester) async {
    tester.view.physicalSize = const Size(1000, 800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [projectProvider.overrideWith(_ProjectNotifier.new)],
        child: const MaterialApp(home: _Screen()),
      ),
    );
    await tester.pumpAndSettle();
  }

  Future<void> tap(WidgetTester tester, Finder finder) async {
    await tester.tap(finder.hitTestable());
    await tester.pumpAndSettle();
  }

  Future<void> save(String name, {required bool replace}) =>
      api.crateApiPresetsSavePluginPreset(
        ctx: any(named: 'ctx'),
        target: _target,
        name: name,
        replace: replace,
      );

  setUpAll(() {
    registerFallbackValue(_MockDawContext());
    registerFallbackValue(_target);
    RustLib.initMock(api: api);
  });

  setUp(() {
    reset(api);
    presets = const UiPluginPresets(
      factory_: [UiPresetInfo(name: 'Growl', category: 'Bass')],
      saved: ['Mine', 'Other'],
    );
    when(
      () => api.crateApiPresetsGetPluginPresets(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
      ),
    ).thenAnswer((_) async => presets);
    when(
      () => api.crateApiPresetsLoadFactoryPreset(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        index: any(named: 'index'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiPresetsLoadPluginPreset(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        name: any(named: 'name'),
      ),
    ).thenAnswer((invocation) async {
      presets = UiPluginPresets(
        factory_: presets.factory_,
        saved: presets.saved,
        current: invocation.namedArguments[#name] as String,
      );
    });
    when(
      () => api.crateApiPresetsLoadDefaultPluginSettings(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiPresetsDeletePluginPreset(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        name: any(named: 'name'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiPresetsSavePluginPreset(
        ctx: any(named: 'ctx'),
        target: any(named: 'target'),
        name: any(named: 'name'),
        replace: any(named: 'replace'),
      ),
    ).thenAnswer((_) async {});
  });

  testWidgets('a saved preset is loaded and named', (tester) async {
    await pump(tester);
    await tap(tester, find.text('No preset'));
    await tap(tester, find.text('Saved presets'));
    await tap(tester, find.text('Mine'));

    expect(find.text('Mine').hitTestable(), findsOneWidget);
    expect(find.text('No preset'), findsNothing);
  });

  testWidgets('the arrows go around the list', (tester) async {
    await pump(tester);
    await tap(tester, find.byTooltip('Previous preset'));
    expect(find.text('Other').hitTestable(), findsOneWidget);

    await tap(tester, find.byTooltip('Next preset'));
    verify(
      () => api.crateApiPresetsLoadFactoryPreset(
        ctx: any(named: 'ctx'),
        target: _target,
        index: 0,
      ),
    ).called(1);
  });

  testWidgets('an existing name asks to replace the preset', (tester) async {
    await pump(tester);
    await tap(tester, find.text('No preset'));
    await tap(tester, find.text('Save as preset…'));

    await tester.enterText(find.byType(TextField), 'a/b');
    await tester.pumpAndSettle();
    final button = find.widgetWithText(FilledButton, 'Save preset');
    expect(tester.widget<FilledButton>(button).onPressed, isNull);

    await tester.enterText(find.byType(TextField), ' Mine ');
    await tester.pumpAndSettle();
    expect(find.text('Saving replaces the preset Mine.'), findsOneWidget);
    await tap(tester, find.widgetWithText(FilledButton, 'Replace preset'));

    verify(() => save('Mine', replace: true)).called(1);
    expect(find.byType(AlertDialog), findsNothing);
  });

  testWidgets('a failed save keeps the name and says why', (tester) async {
    when(
      () => save('New', replace: false),
    ).thenThrow(Exception('The disk is full'));
    await pump(tester);
    await tap(tester, find.text('No preset'));
    await tap(tester, find.text('Save as preset…'));
    await tester.enterText(find.byType(TextField), 'New');
    await tester.pumpAndSettle();
    await tap(tester, find.widgetWithText(FilledButton, 'Save preset'));

    expect(find.textContaining('The disk is full'), findsOneWidget);
    expect(find.text('New'), findsOneWidget);
  });

  testWidgets('deleting asks first', (tester) async {
    await pump(tester);
    Future<void> delete(String answer) async {
      await tap(tester, find.text('No preset'));
      await tap(tester, find.text('Delete preset'));
      await tap(tester, find.text('Other'));
      await tap(tester, find.text(answer));
    }

    Future<void> deleted() => api.crateApiPresetsDeletePluginPreset(
      ctx: any(named: 'ctx'),
      target: _target,
      name: 'Other',
    );
    await delete('Cancel');
    verifyNever(deleted);
    await delete('Delete preset');
    verify(deleted).called(1);
  });
}
