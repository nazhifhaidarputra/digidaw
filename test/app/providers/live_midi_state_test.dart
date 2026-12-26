import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/live_midi_state.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/frb_generated.dart';
import 'package:mocktail/mocktail.dart';

class _MockDawContext extends Mock implements DawContext {}

class _MockRustLibApi extends Mock implements RustLibApi {}

class _MockStore extends Fake implements ApplicationDataStore {
  _MockStore(this.tracks);

  @override
  final IMap<int, UiTrack> tracks;
}

UiTrack _track(int id, UiTrackType type, {int? order}) => UiTrack(
  id: id,
  name: 'Track $id',
  color: '#345678',
  trackType: type,
  clips: const [],
  orderIdx: order ?? id,
  input: const UiTrackInput(firstChannel: 0, channels: 2, monitor: false),
);

class _ProjectNotifier extends ProjectNotifier {
  final DawContext context = _MockDawContext();

  @override
  DawContext get dawContext => context;

  @override
  Future<ApplicationDataStore> build() async => _store([
    _track(1, UiTrackType.audio),
    _track(2, UiTrackType.midi, order: 9),
    _track(3, UiTrackType.midi),
  ]);

  static ApplicationDataStore _store(List<UiTrack> tracks) =>
      _MockStore(IMap({for (final track in tracks) track.id: track}));

  void show(List<UiTrack> tracks) => state = AsyncData(_store(tracks));
}

void main() {
  test('live MIDI follows the last MIDI track selected', () async {
    final api = _MockRustLibApi();
    registerFallbackValue(_MockDawContext());
    RustLib.initMock(api: api);
    final sent = <int?>[];
    when(
      () => api.crateApiMidiInputSelectLiveMidiTrack(
        ctx: any(named: 'ctx'),
        trackId: any(named: 'trackId'),
      ),
    ).thenAnswer((call) async {
      sent.add(call.namedArguments[#trackId] as int?);
    });
    final container = ProviderContainer(
      overrides: [projectProvider.overrideWith(_ProjectNotifier.new)],
    );
    addTearDown(container.dispose);
    await container.read(projectProvider.future);
    container.listen(liveMidiTrackProvider, (_, _) {});
    final tracks = container.read(trackListStateProvider.notifier);

    // The topmost MIDI track plays before any is selected.
    expect(container.read(liveMidiTrackProvider), 3);
    tracks.selectClip(trackId: 2, clipId: 5);
    await pumpEventQueue();
    expect(container.read(liveMidiTrackProvider), 2);
    // Neither an audio track nor an empty selection takes the keyboard away.
    tracks.selectClip(trackId: 1, clipId: 6);
    tracks.deselectAllClips();
    await pumpEventQueue();
    expect(container.read(liveMidiTrackProvider), 2);
    expect(sent, [3, 2]);

    // Other edits keep the selection; deleting the track moves on.
    final project =
        container.read(projectProvider.notifier) as _ProjectNotifier;
    project.show([
      _track(2, UiTrackType.midi),
      _track(4, UiTrackType.midi, order: 0),
    ]);
    await pumpEventQueue();
    expect(container.read(liveMidiTrackProvider), 2);
    project.show([_track(4, UiTrackType.midi)]);
    await pumpEventQueue();
    expect(container.read(liveMidiTrackProvider), 4);
    expect(sent.last, 4);
  });
}
