import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/shared/models/grid.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/session.dart';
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

UiClip _clip(int id, int startTick) => UiClip(
  name: 'Clip $id',
  id: id,
  startTime: startTick,
  source: const UiClipSource.midi(patternId: 1),
  offsetStart: 0,
  loopLength: 960,
  isSampleBased: false,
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
    tracks: IMap({
      1: UiTrack(
        id: 1,
        name: 'Lead',
        color: '#345678',
        trackType: UiTrackType.midi,
        clips: [_clip(10, 480), _clip(11, 1920)],
        orderIdx: 0,
        input: const UiTrackInput(firstChannel: 0, channels: 2, monitor: false),
      ),
    }),
    generators: const IMapConst({}),
    patterns: const IMapConst<int, UiPattern>({}),
    mixer: UiMixerState.raw(
      channels: {1: _channel},
      masterBus: _channel,
      buses: {
        5: const UiBus(id: 5, name: 'Drums', channel: _channel, color: ''),
      },
      routing: [],
    ),
    modulationLinks: const IMapConst<int, ModulationLinkDto>({}),
    automationPool: const IMapConst<int, AutomationLaneDto>({}),
    modulationSources: const IMapConst<int, ModulationSourceDto>({}),
  );
}

Future<ProviderContainer> _container() async {
  final container = ProviderContainer(
    overrides: [projectProvider.overrideWith(_ProjectNotifier.new)],
  );
  addTearDown(container.dispose);
  await container.read(projectProvider.future);
  return container;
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
      () => api.crateApiTrackMoveClipBatch(
        ctx: any(named: 'ctx'),
        sourceTrackId: any(named: 'sourceTrackId'),
        clipIds: any(named: 'clipIds'),
        deltaTicks: any(named: 'deltaTicks'),
        newTrackId: any(named: 'newTrackId'),
      ),
    ).thenAnswer((_) async => []);
  });

  group('track heights', () {
    test('a scale applies to every track within the limits', () async {
      final container = await _container();
      final notifier = container.read(trackListStateProvider.notifier);
      double heightOf(int trackId) => container
          .read(trackListStateProvider)
          .trackHeightOf(trackId, defaultHeight: 100);

      notifier.changeHeight(trackId: 1, newHeight: 150);
      notifier.setTrackHeightScale(2, defaultHeight: 100);
      expect((heightOf(1), heightOf(2)), (300, 200));

      notifier.setTrackHeightScale(50, defaultHeight: 100);
      expect((heightOf(1), heightOf(2)), (400, 400));
      notifier.setTrackHeightScale(0, defaultHeight: 100);
      expect((heightOf(1), heightOf(2)), (72, 48));

      // Pinned tracks regain their proportions.
      notifier.setTrackHeightScale(1, defaultHeight: 100);
      expect((heightOf(1), heightOf(2)), (150, 100));
    });

    test('a scaled track is resized to the height it is dragged to', () async {
      final container = await _container();
      final notifier = container.read(trackListStateProvider.notifier);
      double height() => container
          .read(trackListStateProvider)
          .trackHeightOf(1, defaultHeight: 100);

      notifier.setTrackHeightScale(1.5, defaultHeight: 100);
      notifier.changeHeight(trackId: 1, newHeight: 180);
      expect(height(), closeTo(180, 1e-9));

      notifier.toggleTrackCollapsed(trackId: 1);
      expect(height(), TrackListNotifier.collapsedLaneHeight);
      notifier.toggleTrackCollapsed(trackId: 1);
      notifier.resetTrackHeight(trackId: 1);
      expect(height(), 150);
    });
  });

  group('cloning a track', () {
    test('a failure leaves the project unchanged', () async {
      final container = await _container();
      final project = container.read(projectProvider).requireValue;
      final original = project.tracks[1]!;
      when(
        () => api.crateApiTrackCloneTrack(ctx: any(named: 'ctx'), trackId: 1),
      ).thenAnswer((_) async => throw 'the engine did not answer');

      final result = await container
          .read(trackListStateProvider.notifier)
          .cloneTrack(trackId: 1);

      expect(result.isErr(), isTrue);
      expect(
        container.read(projectProvider).requireValue.tracks,
        {1: original}.lock,
      );
    });
  });

  group('mixer channel panel', () {
    test(
      'selecting a channel opens it and selecting it again closes',
      () async {
        final container = await _container();
        final notifier = container.read(trackListStateProvider.notifier);
        const track = UiMixerChannelTarget.track(1);
        const bus = UiMixerChannelTarget.bus(5);

        expect(container.read(mixerChannelPanelTargetProvider), isNull);

        notifier.selectMixerChannel(track);
        expect(container.read(mixerChannelPanelTargetProvider), track);

        notifier.selectMixerChannel(bus);
        expect(container.read(mixerChannelPanelTargetProvider), bus);

        notifier.selectMixerChannel(bus);
        expect(container.read(mixerChannelPanelTargetProvider), isNull);

        notifier.selectMixerChannel(const UiMixerChannelTarget.master());
        notifier.closeMixerChannelPanel();
        expect(container.read(mixerChannelPanelTargetProvider), isNull);
      },
    );

    test('a channel that no longer exists is not shown', () async {
      final container = await _container();
      final notifier = container.read(trackListStateProvider.notifier);

      notifier.selectMixerChannel(const UiMixerChannelTarget.track(99));
      expect(container.read(mixerChannelPanelTargetProvider), isNull);

      notifier.selectMixerChannel(const UiMixerChannelTarget.track(1));
      expect(
        container.read(mixerChannelPanelTargetProvider),
        const UiMixerChannelTarget.track(1),
      );
      container.read(projectProvider.notifier)
        ..removeTrack(1)
        ..removeTrackMixerChannel(1);
      expect(container.read(mixerChannelPanelTargetProvider), isNull);
    });
  });

  group('timeline click tracker', () {
    test('records the last click for click-relative paste', () async {
      final container = await _container();
      final notifier = container.read(trackListStateProvider.notifier);

      notifier.recordTimelineClick(trackId: 1, tick: 1920);
      final state = container.read(trackListStateProvider);
      expect(state.lastClickedTrackId, 1);
      expect(state.lastClickedTick, 1920);

      notifier.recordTimelineClick(trackId: 1, tick: -5);
      expect(container.read(trackListStateProvider).lastClickedTick, 0);
    });
  });

  group('duplicating selected clips', () {
    test('places the copy directly after the selection end', () async {
      final container = await _container();
      when(
        () => api.crateApiSessionDuplicateClips(
          ctx: any(named: 'ctx'),
          clips: any(named: 'clips'),
          deltaTicks: any(named: 'deltaTicks'),
        ),
      ).thenAnswer(
        (_) async => [
          UiLaneClips(trackId: 1, clips: [_clip(20, 2880), _clip(21, 4320)]),
        ],
      );

      final notifier = container.read(trackListStateProvider.notifier)
        ..selectClips(trackId: 1, clipIds: [10, 11]);

      final result = await notifier.duplicateSelectedClips();

      expect(result.isOk(), isTrue);
      final delta = verify(
        () => api.crateApiSessionDuplicateClips(
          ctx: any(named: 'ctx'),
          clips: any(named: 'clips'),
          deltaTicks: captureAny(named: 'deltaTicks'),
        ),
      ).captured.single;
      // From the first clip's start at 480 to the last one's end at 2880.
      expect(delta, 2400);
      expect(container.read(trackListStateProvider).selectedClipIds, [20, 21]);
    });
  });

  group('pasting clips', () {
    test('shows and selects the clips of every track', () async {
      final container = await _container();
      final project = container.read(projectProvider.notifier);
      final lead = container.read(projectProvider).requireValue.tracks[1]!;
      project.upsertTrack(2, lead.copyWith(id: 2, clips: [], orderIdx: 1));
      when(
        () => api.crateApiSessionPasteClips(
          ctx: any(named: 'ctx'),
          targetTrackId: 1,
          pasteStartTick: 3840,
        ),
      ).thenAnswer(
        (_) async => [
          UiLaneClips(trackId: 1, clips: [_clip(20, 3840)]),
          UiLaneClips(trackId: 2, clips: [_clip(21, 4800)]),
        ],
      );

      final result = await container
          .read(trackListStateProvider.notifier)
          .pasteClips(targetTrackId: 1, pasteStartTick: 3840);

      expect(result.isOk(), isTrue);
      final tracks = container.read(projectProvider).requireValue.tracks;
      expect(tracks[1]!.clips.map((clip) => clip.id), [10, 11, 20]);
      expect(tracks[2]!.clips.map((clip) => clip.id), [21]);
      expect(
        container.read(trackListStateProvider).selectedClips,
        IMap({
          1: [20].lock,
          2: [21].lock,
        }),
      );
    });

    test('explains that clips of several tracks stay on theirs', () async {
      final container = await _container();
      when(
        () => api.crateApiSessionPasteClips(
          ctx: any(named: 'ctx'),
          targetTrackId: 1,
          pasteStartTick: 0,
        ),
      ).thenAnswer((_) async => throw const UiClipCloneError.otherLanes());

      final result = await container
          .read(trackListStateProvider.notifier)
          .pasteClips(targetTrackId: 1, pasteStartTick: 0);

      expect(result.err().toString(), contains('copied from several tracks'));
    });
  });

  group('nudging the selected clips', () {
    int movedBy() =>
        verify(
              () => api.crateApiTrackMoveClipBatch(
                ctx: any(named: 'ctx'),
                sourceTrackId: 1,
                clipIds: any(named: 'clipIds'),
                deltaTicks: captureAny(named: 'deltaTicks'),
                newTrackId: null,
              ),
            ).captured.single
            as int;

    test('moves by the grid size', () async {
      final container = await _container();
      final notifier = container.read(trackListStateProvider.notifier)
        ..selectClips(trackId: 1, clipIds: [10, 11]);

      await notifier.nudgeSelectedClips(steps: 1, grid: GridSize.quarter);
      expect(movedBy(), 960);

      await notifier.nudgeSelectedClips(steps: -1, grid: GridSize.sixteenth);
      expect(movedBy(), -240);
    });

    test('no grid moves one tick', () async {
      final container = await _container();
      final notifier = container.read(trackListStateProvider.notifier)
        ..selectClip(trackId: 1, clipId: 11);

      await notifier.nudgeSelectedClips(steps: 1, grid: GridSize.infinity);

      expect(movedBy(), 1);
    });

    test('stops at the start of the timeline', () async {
      final container = await _container();
      final notifier = container.read(trackListStateProvider.notifier)
        ..selectClips(trackId: 1, clipIds: [10, 11]);

      // The earliest clip starts at tick 480, less than one bar
      await notifier.nudgeSelectedClips(steps: -1, grid: GridSize.full);
      expect(movedBy(), -480);

      // Now at the start, there is nowhere left to go
      await notifier.nudgeSelectedClips(steps: -1, grid: GridSize.full);
      verifyNever(
        () => api.crateApiTrackMoveClipBatch(
          ctx: any(named: 'ctx'),
          sourceTrackId: any(named: 'sourceTrackId'),
          clipIds: any(named: 'clipIds'),
          deltaTicks: any(named: 'deltaTicks'),
          newTrackId: any(named: 'newTrackId'),
        ),
      );
    });

    test('does nothing without a selection', () async {
      final container = await _container();

      await container
          .read(trackListStateProvider.notifier)
          .nudgeSelectedClips(steps: 1, grid: GridSize.quarter);

      verifyNever(
        () => api.crateApiTrackMoveClipBatch(
          ctx: any(named: 'ctx'),
          sourceTrackId: any(named: 'sourceTrackId'),
          clipIds: any(named: 'clipIds'),
          deltaTicks: any(named: 'deltaTicks'),
          newTrackId: any(named: 'newTrackId'),
        ),
      );
    });
  });
}
