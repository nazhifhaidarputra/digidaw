import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/mixer_state.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/channel_toggle_button.dart';
import 'package:karbeat/core/widgets/context_menu.dart';
import 'package:karbeat/core/widgets/db_level_meter.dart';
import 'package:karbeat/features/plugins/services/plugin_ui_launcher.dart';
import 'package:karbeat/features/setting/services/external_plugin_service.dart';
import 'package:karbeat/features/track/view/track_header.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/external_plugins.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/plugin.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:mocktail/mocktail.dart';

class _MockDawContext extends Mock implements DawContext {}

class _ProjectNotifier extends ProjectNotifier {
  _ProjectNotifier(this.project);

  final ApplicationDataStore project;
  final DawContext context = _MockDawContext();

  @override
  DawContext get dawContext => context;

  @override
  Future<ApplicationDataStore> build() async => project;
}

class _MixerNotifier extends MixerNotifier {
  void setTrackMagnitude(int trackId, double magnitude) {
    state = state.copyWith(
      trackMagnitudes: state.trackMagnitudes.add(trackId, magnitude),
    );
  }
}

class _ExternalPluginService extends ExternalPluginService {
  _ExternalPluginService({required this.isExternal});

  final bool isExternal;
  int openCount = 0;
  UiPluginTarget? openedTarget;

  @override
  Future<Result<UiExternalPluginDescriptor?>> descriptor(
    DawContext context,
    UiPluginTarget target,
  ) async => Result.ok(isExternal ? _externalDescriptor : null);

  @override
  Future<Result<UiExternalPluginCapabilities>> capabilities(
    DawContext context,
    UiPluginTarget target,
  ) async => Result.ok(
    const UiExternalPluginCapabilities(
      controller: true,
      editor: true,
      sidechain: false,
    ),
  );

  @override
  Future<Result<void>> openEditor(
    DawContext context,
    UiPluginTarget target,
  ) async {
    openCount++;
    openedTarget = target;
    return Result.ok(null);
  }
}

class _FlutterPluginLauncher extends PluginFlutterUiLauncher {
  int openCount = 0;
  UiPluginTarget? openedTarget;
  int? openedRegistryId;
  int? openedInstanceId;
  String? openedPluginName;

  @override
  void open(
    BuildContext context, {
    required UiPluginTarget target,
    required int registryId,
    required int instanceId,
    required String pluginName,
    bool forceDynamic = false,
  }) {
    openCount++;
    openedTarget = target;
    openedRegistryId = registryId;
    openedInstanceId = instanceId;
    openedPluginName = pluginName;
  }
}

const _externalDescriptor = UiExternalPluginDescriptor(
  format: UiExternalPluginFormat.vst3,
  nativeId: 'external-synth',
  path: '/plugins/ExternalSynth.vst3',
  name: 'External Synth',
  vendor: 'Vendor',
  version: '1',
  instrument: true,
);

void main() {
  testWidgets('long press opens the embedded generator plugin screen', (
    tester,
  ) async {
    final service = _ExternalPluginService(isExternal: false);
    final launcher = _FlutterPluginLauncher();
    await _pumpTrackHeader(tester, service: service, launcher: launcher);

    await tester.longPress(find.text('MIDI Track'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Go to plugin screen'));
    await tester.pumpAndSettle();

    expect(launcher.openCount, 1);
    expect(launcher.openedTarget, const UiPluginTarget.generator(7));
    expect(launcher.openedRegistryId, 42);
    expect(launcher.openedInstanceId, 7);
    expect(launcher.openedPluginName, 'Test Synth');
    expect(service.openCount, 0);
  });

  testWidgets('right click opens the external generator native editor', (
    tester,
  ) async {
    final service = _ExternalPluginService(isExternal: true);
    final launcher = _FlutterPluginLauncher();
    await _pumpTrackHeader(tester, service: service, launcher: launcher);

    final position = tester.getCenter(find.text('MIDI Track'));
    final gesture = await tester.createGesture(
      kind: PointerDeviceKind.mouse,
      buttons: kSecondaryMouseButton,
    );
    await gesture.down(position);
    await gesture.up();
    await tester.pumpAndSettle();
    await tester.tap(find.text('Go to plugin screen'));
    await tester.pumpAndSettle();

    expect(service.openCount, 1);
    expect(service.openedTarget, const UiPluginTarget.generator(7));
    expect(launcher.openCount, 0);
  });

  testWidgets('mute and solo buttons reflect the track mixer channel', (
    tester,
  ) async {
    await _pumpTrackHeader(
      tester,
      service: _ExternalPluginService(isExternal: false),
      launcher: _FlutterPluginLauncher(),
      channel: const UiMixerChannel(
        volume: 1,
        pan: 0,
        mute: true,
        solo: false,
        invertedPhase: false,
        effects: [],
      ),
    );

    expect(find.byIcon(Icons.mic_off), findsNothing);
    expect(find.byIcon(Icons.volume_up), findsNothing);
    final mute = tester.widget<ChannelToggleButton>(
      find.widgetWithText(ChannelToggleButton, 'M'),
    );
    final solo = tester.widget<ChannelToggleButton>(
      find.widgetWithText(ChannelToggleButton, 'S'),
    );
    expect(mute.isActive, isTrue);
    expect(solo.isActive, isFalse);
  });

  testWidgets('shrinking a track leaves only its title', (tester) async {
    await _pumpTrackHeader(
      tester,
      service: _ExternalPluginService(isExternal: false),
      launcher: _FlutterPluginLauncher(),
    );
    expect(find.text('MIDI'), findsOneWidget);

    await tester.tap(find.byTooltip('Shrink lane'));
    await tester.pumpAndSettle();

    expect(find.text('MIDI Track'), findsOneWidget);
    expect(find.text('MIDI'), findsNothing);
    expect(find.byType(ChannelToggleButton), findsNothing);
    expect(find.byTooltip('Expand lane'), findsOneWidget);
  });

  testWidgets('a meter tick rebuilds only the meter, not the header', (
    tester,
  ) async {
    final mixer = _MixerNotifier();
    await _pumpTrackHeader(
      tester,
      service: _ExternalPluginService(isExternal: false),
      launcher: _FlutterPluginLauncher(),
      mixer: mixer,
    );
    final headerBody = tester.widget(find.byType(ContextMenuWrapper));

    mixer.setTrackMagnitude(1, 0.5);
    await tester.pump();

    expect(
      tester.widget<DbLevelMeter>(find.byType(DbLevelMeter)).magnitude,
      0.5,
    );
    // A rebuilt TrackHeader would create a new ContextMenuWrapper instance.
    expect(tester.widget(find.byType(ContextMenuWrapper)), same(headerBody));
  });

  testWidgets('the meter spans the header from border to border', (
    tester,
  ) async {
    await _pumpTrackHeader(
      tester,
      service: _ExternalPluginService(isExternal: false),
      launcher: _FlutterPluginLauncher(),
    );

    final header = tester.getRect(find.byType(TrackHeader));
    final meter = tester.getRect(find.byType(DbLevelMeter));
    expect(meter.left, header.left);
    // Only the header's 1 px right border lies beyond the meter.
    expect(meter.right, header.right - 1);
  });

  testWidgets('the shortest header fits its buttons above the meter', (
    tester,
  ) async {
    await _pumpTrackHeader(
      tester,
      service: _ExternalPluginService(isExternal: false),
      launcher: _FlutterPluginLauncher(),
      itemHeight: 48,
    );

    expect(tester.takeException(), isNull);
    expect(find.byType(DbLevelMeter), findsOneWidget);
    expect(find.byType(ChannelToggleButton), findsNWidgets(3));
  });

  for (final height in [48.0, 90.0]) {
    testWidgets('mute, solo and record share a column at $height px', (
      tester,
    ) async {
      await _pumpTrackHeader(
        tester,
        service: _ExternalPluginService(isExternal: false),
        launcher: _FlutterPluginLauncher(),
        itemHeight: height,
        trackType: UiTrackType.audio,
      );

      expect(tester.takeException(), isNull);
      final [mute, solo, record] = [
        for (final label in ['M', 'S', 'R'])
          tester.getRect(find.widgetWithText(ChannelToggleButton, label)),
      ];
      expect(solo.left, mute.left);
      expect(record.left, mute.left);
      expect(solo.top, greaterThanOrEqualTo(mute.bottom));
      expect(record.top, greaterThanOrEqualTo(solo.bottom));
      expect(
        record.bottom,
        lessThanOrEqualTo(tester.getRect(find.byType(DbLevelMeter)).top),
      );
    });
  }

  testWidgets('tapping the header body selects the track', (tester) async {
    var selectCount = 0;
    await _pumpTrackHeader(
      tester,
      service: _ExternalPluginService(isExternal: false),
      launcher: _FlutterPluginLauncher(),
      onSelect: () => selectCount += 1,
    );

    await tester.tap(find.text('MIDI Track'));
    expect(selectCount, 1);

    // The header's own controls keep their taps
    await tester.tap(find.byTooltip('Shrink lane'));
    await tester.pumpAndSettle();
    expect(selectCount, 1);
  });
}

Future<void> _pumpTrackHeader(
  WidgetTester tester, {
  required ExternalPluginService service,
  required PluginFlutterUiLauncher launcher,
  UiMixerChannel? channel,
  VoidCallback? onSelect,
  MixerNotifier? mixer,
  double itemHeight = 90,
  UiTrackType trackType = UiTrackType.midi,
}) async {
  final project = _projectData(channel: channel, trackType: trackType);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [
        projectProvider.overrideWith(() => _ProjectNotifier(project)),
        externalPluginServiceProvider.overrideWithValue(service),
        pluginFlutterUiLauncherProvider.overrideWithValue(launcher),
        if (mixer != null) mixerStateProvider.overrideWith(() => mixer),
      ],
      child: MaterialApp(
        home: Scaffold(
          body: SizedBox(
            width: 300,
            child: TrackHeader(
              trackId: 1,
              itemHeight: itemHeight,
              onDragStarted: () {},
              onDragEnded: (_) {},
              onSelect: onSelect,
            ),
          ),
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

ApplicationDataStore _projectData({
  UiMixerChannel? channel,
  UiTrackType trackType = UiTrackType.midi,
}) {
  const master = UiMixerChannel(
    volume: 1,
    pan: 0,
    mute: false,
    solo: false,
    invertedPhase: false,
    effects: [],
  );
  return ApplicationDataStore(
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
      1: UiTrack(
        id: 1,
        name: 'MIDI Track',
        color: '#345678',
        trackType: trackType,
        clips: const [],
        generatorId: 7,
        orderIdx: 0,
        input: const UiTrackInput(firstChannel: 0, channels: 2, monitor: false),
      ),
    }),
    generators: IMap({
      7: const UiGeneratorInstance(
        id: 7,
        instanceType: UiGeneratorInstanceType.plugin(
          UiPluginInstance(
            registryId: 42,
            name: 'Test Synth',
            label: 'Test Synth',
            bypass: false,
          ),
        ),
      ),
    }),
    patterns: const IMapConst<int, UiPattern>({}),
    mixer: UiMixerState.raw(
      channels: {1: ?channel},
      masterBus: master,
      buses: {},
      routing: [],
    ),
    modulationLinks: const IMapConst<int, ModulationLinkDto>({}),
    automationPool: const IMapConst<int, AutomationLaneDto>({}),
    modulationSources: const IMapConst<int, ModulationSourceDto>({}),
  );
}
