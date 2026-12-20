import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/automation_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/plugin.dart';
import 'package:karbeat/src/rust/api/project.dart';

UiMixerChannel _channel(List<UiEffectSummary> effects) => UiMixerChannel(
  volume: 0,
  pan: 0,
  mute: false,
  solo: false,
  invertedPhase: false,
  effects: effects,
);

UiEffectSummary _effect(int id, String name) =>
    UiEffectSummary(id: id, registryId: 0, name: name, bypass: false, mix: 1);

class _ProjectNotifier extends ProjectNotifier {
  _ProjectNotifier(this.project);

  final ApplicationDataStore project;

  @override
  Future<ApplicationDataStore> build() async => project;
}

final _project = ApplicationDataStore(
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
  tracks: IMap(const {
    1: UiTrack(
      id: 1,
      name: 'Lead',
      color: '#ffffff',
      trackType: UiTrackType.midi,
      clips: [],
      generatorId: 2,
      orderIdx: 0,
      input: const UiTrackInput(firstChannel: 0, channels: 2, monitor: false),
    ),
  }),
  generators: IMap(const {
    2: UiGeneratorInstance(
      id: 2,
      instanceType: UiGeneratorInstanceType.plugin(
        UiPluginInstance(
          registryId: 0,
          name: 'Vital',
          label: 'Vital',
          bypass: false,
        ),
      ),
    ),
  }),
  patterns: const IMapConst<int, UiPattern>({}),
  mixer: UiMixerState.raw(
    channels: {
      1: _channel([_effect(4, 'Reverb')]),
    },
    masterBus: _channel([_effect(6, 'Limiter')]),
    buses: {
      5: UiBus(
        id: 5,
        name: 'Drums',
        channel: _channel([_effect(7, 'Compressor')]),
        color: '#ffffff',
      ),
    },
    routing: [],
  ),
  modulationLinks: const IMapConst<int, ModulationLinkDto>({}),
  automationPool: const IMapConst<int, AutomationLaneDto>({}),
  modulationSources: const IMapConst<int, ModulationSourceDto>({}),
);

void main() {
  test('automation lanes resize within bounds and shrink to a title row', () {
    final container = ProviderContainer();
    addTearDown(container.dispose);
    final notifier = container.read(automationProvider.notifier);

    expect(container.read(automationLaneLayoutProvider(3)), (
      collapsed: false,
      height: AutomationNotifier.defaultLaneHeight.toDouble(),
    ));

    notifier.changeAutomationLaneHeight(laneId: 3, newHeight: 10_000);
    expect(
      container.read(automationLaneLayoutProvider(3)).height,
      AutomationNotifier.maxLaneHeight,
    );

    notifier.toggleAutomationLaneCollapsed(laneId: 3);
    expect(container.read(automationLaneLayoutProvider(3)), (
      collapsed: true,
      height: TrackListNotifier.collapsedLaneHeight,
    ));
    expect(container.read(automationLaneLayoutProvider(4)).collapsed, isFalse);

    notifier.toggleAutomationLaneCollapsed(laneId: 3);
    notifier.resetAutomationLaneHeight(laneId: 3);
    expect(
      container.read(automationLaneLayoutProvider(3)).height,
      AutomationNotifier.defaultLaneHeight,
    );
  });

  test('effect parameters map to their channel automation targets', () {
    const param = EffectAutomationTargetDto.pluginParam(paramId: 9);
    const effect = MixerChannelParamTargetDto.plugin(
      effectId: 4,
      target: param,
    );

    expect(
      automationTargetForPluginParameter(const UiPluginTarget.generator(2), 9),
      const AutomationTargetDto.generator(generatorId: 2, paramId: 9),
    );
    expect(
      automationTargetForPluginParameter(
        const UiPluginTarget.trackEffect(trackId: 1, effectId: 4),
        9,
      ),
      const AutomationTargetDto.track(
        trackId: 1,
        trackTarget: TrackAutomationTargetDto.mixerChannel(effect),
      ),
    );
    expect(
      automationTargetForPluginParameter(
        const UiPluginTarget.busEffect(busId: 5, effectId: 4),
        9,
      ),
      const AutomationTargetDto.bus(busId: 5, mixTarget: effect),
    );
    expect(
      automationTargetForPluginParameter(
        const UiPluginTarget.masterEffect(4),
        9,
      ),
      const AutomationTargetDto.master(
        MasterAutomationTargetDto.mixerChannel(effect),
      ),
    );
  });

  test('automation sources name the plugin or channel that owns the '
      'parameter', () {
    const mix = EffectAutomationTargetDto.mix();
    String source(AutomationTargetDto target) =>
        automationSourceName(_project, target);

    expect(
      source(const AutomationTargetDto.generator(generatorId: 2, paramId: 1)),
      'Vital',
    );
    expect(
      source(
        const AutomationTargetDto.track(
          trackId: 1,
          trackTarget: TrackAutomationTargetDto.mixerChannel(
            MixerChannelParamTargetDto.volume(),
          ),
        ),
      ),
      'Lead',
    );
    expect(
      source(
        const AutomationTargetDto.track(
          trackId: 1,
          trackTarget: TrackAutomationTargetDto.mixerChannel(
            MixerChannelParamTargetDto.plugin(effectId: 4, target: mix),
          ),
        ),
      ),
      'Reverb',
    );
    expect(
      source(
        const AutomationTargetDto.bus(
          busId: 5,
          mixTarget: MixerChannelParamTargetDto.plugin(
            effectId: 7,
            target: mix,
          ),
        ),
      ),
      'Compressor',
    );
    expect(
      source(
        const AutomationTargetDto.bus(
          busId: 5,
          mixTarget: MixerChannelParamTargetDto.pan(),
        ),
      ),
      'Drums',
    );
    expect(
      source(
        const AutomationTargetDto.master(
          MasterAutomationTargetDto.mixerChannel(
            MixerChannelParamTargetDto.plugin(effectId: 6, target: mix),
          ),
        ),
      ),
      'Limiter',
    );
    expect(
      source(
        const AutomationTargetDto.master(MasterAutomationTargetDto.tempoBpm()),
      ),
      'Transport',
    );
    expect(
      source(const AutomationTargetDto.generator(generatorId: 9, paramId: 1)),
      'Missing instrument',
    );
  });

  test('shrinking a track is toggled per track', () {
    final container = ProviderContainer();
    addTearDown(container.dispose);
    final notifier = container.read(trackListStateProvider.notifier);

    notifier.toggleTrackCollapsed(trackId: 1);
    expect(container.read(trackListStateProvider).collapsedTrackIds, {1});

    notifier.toggleTrackCollapsed(trackId: 1);
    expect(container.read(trackListStateProvider).collapsedTrackIds, isEmpty);
  });

  group('tempo automation', () {
    const volume = AutomationTargetDto.master(
      MasterAutomationTargetDto.mixerChannel(
        MixerChannelParamTargetDto.volume(),
      ),
    );

    ModulationLinkDto link(int id, int sourceId, AutomationTargetDto target) =>
        ModulationLinkDto(
          id: id,
          sourceId: sourceId,
          target: target,
          depth: 1,
          baseValue: 0.5,
          orderIdx: 0,
        );

    AutomationLaneDto lane(int id, {bool enabled = true}) => AutomationLaneDto(
      id: id,
      label: 'Tempo',
      points: const [],
      enabled: enabled,
      defaultValue: 0.1,
      regions: const [],
    );

    /// The fixture project with one source linked to [target].
    ApplicationDataStore linked(
      ModulationSourceDto? source, {
      AutomationTargetDto target = tempoAutomationTarget,
      bool laneEnabled = true,
      bool withLane = true,
    }) => _project.copyWith(
      modulationLinks: IMap({1: link(1, 2, target)}),
      modulationSources: IMap({2: ?source}),
      automationPool: IMap({if (withLane) 3: lane(3, enabled: laneEnabled)}),
    );

    test('a project without tempo links is not tempo automated', () {
      expect(isTempoAutomated(_project), isFalse);
      expect(hasTempoAutomationLane(_project), isFalse);
    });

    test('an enabled tempo lane automates the tempo', () {
      final project = linked(const ModulationSourceDto.automation(laneId: 3));
      expect(isTempoAutomated(project), isTrue);
      expect(hasTempoAutomationLane(project), isTrue);
    });

    test('a disabled tempo lane stays a lane but leaves the tempo', () {
      final project = linked(
        const ModulationSourceDto.automation(laneId: 3),
        laneEnabled: false,
      );
      expect(isTempoAutomated(project), isFalse);
      expect(hasTempoAutomationLane(project), isTrue);
    });

    test('a tempo link to a missing lane or source does not automate', () {
      expect(
        isTempoAutomated(
          linked(
            const ModulationSourceDto.automation(laneId: 3),
            withLane: false,
          ),
        ),
        isFalse,
      );
      expect(isTempoAutomated(linked(null)), isFalse);
    });

    test('other modulation sources on the tempo automate it', () {
      expect(
        isTempoAutomated(linked(const ModulationSourceDto.lfo(rateHz: 1))),
        isTrue,
      );
    });

    test('lanes on other targets leave the tempo alone', () {
      final project = linked(
        const ModulationSourceDto.automation(laneId: 3),
        target: volume,
      );
      expect(isTempoAutomated(project), isFalse);
      expect(hasTempoAutomationLane(project), isFalse);
    });

    test('the providers follow the project', () async {
      final container = ProviderContainer(
        overrides: [
          projectProvider.overrideWith(
            () => _ProjectNotifier(
              linked(const ModulationSourceDto.automation(laneId: 3)),
            ),
          ),
        ],
      );
      addTearDown(container.dispose);
      expect(container.read(tempoAutomatedProvider), isFalse);
      await container.read(projectProvider.future);
      expect(container.read(tempoAutomatedProvider), isTrue);
      expect(container.read(hasTempoAutomationLaneProvider), isTrue);
    });
  });
}
