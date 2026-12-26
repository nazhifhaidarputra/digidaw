import 'dart:async';
import 'dart:typed_data';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/recording_state.dart';
import 'package:karbeat/app/providers/transport_state.dart';
import 'package:karbeat/src/rust/api/audio.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/recording.dart';
import 'package:karbeat/src/rust/api/timeline.dart';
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

const _input = UiTrackInput(firstChannel: 0, channels: 2, monitor: false);

UiTrack _track({List<UiClip> clips = const []}) => UiTrack(
  id: 1,
  name: 'Vocals',
  color: '#345678',
  trackType: UiTrackType.audio,
  clips: clips,
  orderIdx: 0,
  input: _input,
);

UiTrack _midiTrack({List<UiClip> clips = const []}) => UiTrack(
  id: 2,
  name: 'Synth',
  color: '#345678',
  trackType: UiTrackType.midi,
  clips: clips,
  orderIdx: 1,
  input: _input,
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
    tracks: IMap({1: _track(), 2: _midiTrack()}),
    generators: const IMapConst({}),
    patterns: const IMapConst<int, UiPattern>({}),
    mixer: UiMixerState.raw(
      channels: {1: _channel},
      masterBus: _channel,
      buses: {},
      routing: [],
    ),
    modulationLinks: const IMapConst<int, ModulationLinkDto>({}),
    automationPool: const IMapConst<int, AutomationLaneDto>({}),
    modulationSources: const IMapConst<int, ModulationSourceDto>({}),
  );
}

UiRecordingProgress _progress({
  required int frames,
  int trackId = 1,
  int peakOffset = 0,
  List<double> peaks = const [],
  int noteOffset = 0,
  List<UiRecordedNote> notes = const [],
  List<UiRecordedNote> heldNotes = const [],
  bool ended = false,
}) => UiRecordingProgress(
  trackId: trackId,
  startSamples: 48000,
  frames: frames,
  sampleRate: 48000,
  peakOffset: peakOffset,
  peaks: Float32List.fromList(peaks),
  noteOffset: noteOffset,
  notes: notes,
  heldNotes: heldNotes,
  ended: ended,
);

const _position = UiTransportFeedback(
  samples: 0,
  ticks: 0,
  beat: 1,
  bar: 1,
  tempo: 120,
  sampleRate: 48000,
  isPlaying: false,
  isLooping: false,
  isRecording: true,
  countInBeats: 0,
  isPunching: true,
  isPatternPlaying: false,
  isPatternMode: false,
  patternSamples: 0,
  patternTicks: 0,
  patternBeat: 1,
  patternBar: 1,
);

void main() {
  final api = _MockRustLibApi();
  late StreamController<UiRecordingProgress> progress;
  late StreamController<UiTransportFeedback> positions;

  setUpAll(() {
    registerFallbackValue(_MockDawContext());
    RustLib.initMock(api: api);
  });

  setUp(() {
    reset(api);
    progress = StreamController<UiRecordingProgress>.broadcast();
    positions = StreamController<UiTransportFeedback>.broadcast();
    when(
      () => api.crateApiRecordingStartTrackRecording(
        ctx: any(named: 'ctx'),
        trackId: any(named: 'trackId'),
      ),
    ).thenAnswer((_) async => const UiStartedTake(enabledInput: false));
  });

  Future<ProviderContainer> makeContainer() async {
    final container = ProviderContainer(
      overrides: [
        projectProvider.overrideWith(_ProjectNotifier.new),
        recordingProgressStreamProvider.overrideWith((ref) => progress.stream),
        transportPositionStreamProvider.overrideWith((ref) => positions.stream),
      ],
    );
    addTearDown(container.dispose);
    addTearDown(progress.close);
    addTearDown(positions.close);
    await container.read(projectProvider.future);
    // Track headers keep the notifier listened to, which keeps its progress
    // listener running.
    container.listen(recordingProvider, (_, _) {});
    return container;
  }

  test('a MIDI take grows by its notes and becomes a clip with its new '
      'pattern', () async {
    const first = UiRecordedNote(key: 60, startTick: 0, duration: 480);
    const second = UiRecordedNote(key: 64, startTick: 480, duration: 240);
    const held = UiRecordedNote(key: 67, startTick: 960, duration: 100);
    const pattern = UiPattern(
      id: 7,
      name: 'Recording',
      lengthTicks: 1920,
      notes: [],
      controllerLanes: [],
    );
    final container = await makeContainer();
    final notifier = container.read(recordingProvider.notifier);
    when(
      () => api.crateApiRecordingStopTrackRecording(
        ctx: any(named: 'ctx'),
        trackId: 2,
      ),
    ).thenAnswer(
      (_) async => _midiTrack(
        clips: const [
          UiClip(
            name: 'Recording',
            id: 9,
            startTime: 0,
            source: UiClipSource.midi(patternId: 7),
            offsetStart: 0,
            loopLength: 1920,
            isSampleBased: false,
          ),
        ],
      ),
    );
    when(
      () => api.crateApiPatternGetPattern(ctx: any(named: 'ctx'), patternId: 7),
    ).thenAnswer((_) async => pattern);

    await notifier.startTrack(2);
    progress.add(
      _progress(trackId: 2, frames: 24000, notes: [first], heldNotes: [second]),
    );
    await pumpEventQueue();
    // A repeated note is shown once.
    progress.add(
      _progress(
        trackId: 2,
        frames: 48000,
        notes: [first, second],
        heldNotes: [held],
      ),
    );
    await pumpEventQueue();
    final take = container.read(recordingProvider).takes[2]!;
    expect(take.notes, [first, second]);
    expect(take.heldNotes, [held]);

    await notifier.stopTrack(2);
    final project = container.read(projectProvider).requireValue;
    expect(project.tracks[2]!.clips.single.id, 9);
    expect(project.patterns[7], pattern);
    expect(container.read(recordingProvider).takes.containsKey(2), isFalse);
  });

  test('an armed take grows with its progress and becomes a clip when the '
      'engine ends it', () async {
    final recorded = UiClip(
      name: 'Recording_2026-10-30T14:05:33+07:00',
      id: 9,
      startTime: 1920,
      source: const UiClipSource.audio(sourceId: 3),
      offsetStart: 0,
      loopLength: 512,
      isSampleBased: true,
    );
    final stopped = Completer<UiTrack?>();
    when(
      () => api.crateApiRecordingStopTrackRecording(
        ctx: any(named: 'ctx'),
        trackId: 1,
      ),
    ).thenAnswer((_) => stopped.future);

    final container = await makeContainer();
    final notifier = container.read(recordingProvider.notifier);
    expect((await notifier.toggleTrack(1)).isOk(), isTrue);
    expect(container.read(recordingProvider).takes[1], const TrackTake());

    progress.add(_progress(frames: 256, peakOffset: 0, peaks: [-0.5, 0.5]));
    await Future<void>.delayed(Duration.zero);
    // A report repeating a known pair adds only the new one.
    progress.add(
      _progress(frames: 512, peakOffset: 0, peaks: [-0.5, 0.5, -0.25, 0.25]),
    );
    await Future<void>.delayed(Duration.zero);
    final take = container.read(recordingProvider).takes[1]!;
    expect(take.startSamples, 48000);
    expect(take.frames, 512);
    expect(take.peaks, [-0.5, 0.5, -0.25, 0.25].lock);

    progress.add(
      _progress(frames: 512, peakOffset: 2, peaks: const [], ended: true),
    );
    await Future<void>.delayed(Duration.zero);
    expect(container.read(recordingProvider).takes[1]?.isStopping, isTrue);

    stopped.complete(_track(clips: [recorded]));
    await Future<void>.delayed(Duration.zero);
    await Future<void>.delayed(Duration.zero);
    expect(container.read(recordingProvider).takes, isEmpty);
    expect(
      container.read(projectProvider).value!.tracks[1]!.clips.single,
      recorded,
    );
  });

  test('playback that starts past the punch-out warns that nothing '
      'records', () async {
    final container = await makeContainer();
    container
        .read(projectProvider.notifier)
        .updateTimeline(
          const UiTimelineState(
            punchRegion: UiPunchRegion(inTick: 960, outTick: 1920),
            markers: [],
          ),
        );
    await container.read(recordingProvider.notifier).startTrack(1);
    Future<void> play({required int ticks, bool isPunching = true}) async {
      for (final isPlaying in [false, true]) {
        positions.add(
          _position.copyWith(
            ticks: ticks,
            isPlaying: isPlaying,
            isPunching: isPunching,
          ),
        );
        await Future<void>.delayed(Duration.zero);
      }
    }

    await play(ticks: 0);
    await play(ticks: 1920, isPunching: false);
    expect(container.read(notificationProvider).current, isNull);
    await play(ticks: 1920);
    expect(container.read(notificationProvider).current, isNotNull);
  });

  test(
    'recording without a selected audio track warns and arms nothing',
    () async {
      final container = await makeContainer();
      await container.read(recordingProvider.notifier).recordSelectedTrack();

      expect(container.read(recordingProvider).takes, isEmpty);
      expect(container.read(notificationProvider).current, isNotNull);
      verifyNever(
        () => api.crateApiRecordingStartTrackRecording(
          ctx: any(named: 'ctx'),
          trackId: any(named: 'trackId'),
        ),
      );
    },
  );
}
