import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/range_select_state.dart';
import 'package:karbeat/app/providers/track_group_state.dart';
import 'package:karbeat/app/providers/track_list_state.dart';
import 'package:karbeat/core/widgets/channel_toggle_button.dart';
import 'package:karbeat/features/track/view/track_group_dialogs.dart';
import 'package:karbeat/features/track/view/track_group_header.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/track_group.dart';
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

const _drums = UiTrackGroup(
  id: 9,
  name: 'Drums',
  color: '#345678',
  mute: false,
  solo: false,
);

UiTrack _track(int id, String name, {int? groupId}) => UiTrack(
  id: id,
  name: name,
  color: '#345678',
  trackType: UiTrackType.audio,
  clips: const [],
  orderIdx: id - 1,
  groupId: groupId,
  input: const UiTrackInput(firstChannel: 0, channels: 2, monitor: false),
);

final _tracks = {
  1: _track(1, 'Kick', groupId: 9),
  2: _track(2, 'Snare', groupId: 9),
  3: _track(3, 'Bass'),
};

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
    tracks: _tracks.lock,
    trackGroups: IMap(const {9: _drums}),
    generators: const IMapConst({}),
    patterns: const IMapConst<int, UiPattern>({}),
    mixer: UiMixerState.raw(
      channels: {for (final id in _tracks.keys) id: _channel},
      masterBus: _channel,
      buses: {
        5: const UiBus(id: 5, name: 'Rhythm', channel: _channel, color: ''),
      },
      routing: [],
    ),
    modulationLinks: const IMapConst<int, ModulationLinkDto>({}),
    automationPool: const IMapConst<int, AutomationLaneDto>({}),
    modulationSources: const IMapConst<int, ModulationSourceDto>({}),
  );
}

void main() {
  final api = _MockRustLibApi();

  setUpAll(() {
    registerFallbackValue(_MockDawContext());
    RustLib.initMock(api: api);
  });

  /// The groups the mocked backend answers a sync with.
  late Map<int, UiTrackGroup> backendGroups;

  setUp(() {
    reset(api);
    backendGroups = {9: _drums};
    when(
      () => api.crateApiProjectGetTracks(ctx: any(named: 'ctx')),
    ).thenAnswer((_) async => _tracks);
    when(
      () => api.crateApiTrackGroupGetTrackGroups(ctx: any(named: 'ctx')),
    ).thenAnswer((_) async => backendGroups);
    when(
      () => api.crateApiPatternGetPatterns(ctx: any(named: 'ctx')),
    ).thenAnswer((_) async => {});
  });

  Future<ProviderContainer> container() async {
    final container = ProviderContainer(
      overrides: [projectProvider.overrideWith(_ProjectNotifier.new)],
    );
    addTearDown(container.dispose);
    await container.read(projectProvider.future);
    return container;
  }

  Future<void> pump(
    WidgetTester tester,
    ProviderContainer container,
    Widget Function(BuildContext context, WidgetRef ref) builder,
  ) => tester.pumpWidget(
    UncontrolledProviderScope(
      container: container,
      child: MaterialApp(
        home: Scaffold(
          body: Center(
            child: SizedBox(
              width: 260,
              child: Consumer(
                builder: (context, ref, _) => builder(context, ref),
              ),
            ),
          ),
        ),
      ),
    ),
  );

  Widget header(BuildContext context, WidgetRef ref) => TrackGroupHeader(
    groupId: 9,
    onSelect: () {},
    onDragStarted: () {},
    onDragEnded: (_) {},
  );

  test('the tracks of a folded group are not timeline rows', () async {
    final scope = await container();
    expect(scope.read(timelineRowsProvider), hasLength(3));
    scope.read(trackGroupProvider.notifier).toggleCollapsed(9);
    expect(scope.read(timelineRowsProvider), [const TimelineRow.track(3)]);
    scope.read(trackGroupProvider.notifier).expandGroupOf(2);
    expect(scope.read(timelineRowsProvider), hasLength(3));
  });

  test('shortcuts act on the selected group, else that of the track', () async {
    final scope = await container();
    int? active() => scope.read(activeTrackGroupProvider)?.id;
    final trackList = scope.read(trackListStateProvider.notifier);

    expect(active(), isNull);
    trackList.selectMixerChannel(const UiMixerChannelTarget.track(2));
    expect(active(), 9);
    trackList.selectMixerChannel(const UiMixerChannelTarget.track(3));
    expect(active(), isNull);
    scope.read(trackGroupProvider.notifier).select(9);
    expect(active(), 9);
  });

  testWidgets('the header mutes the group and folds it', (tester) async {
    final scope = await container();
    when(
      () => api.crateApiTrackGroupSetTrackGroupMute(
        ctx: any(named: 'ctx'),
        groupId: 9,
        mute: true,
      ),
    ).thenAnswer((_) async {
      backendGroups = {9: _drums.copyWith(mute: true)};
    });
    await pump(tester, scope, header);

    await tester.tap(find.widgetWithText(ChannelToggleButton, 'M'));
    await tester.pumpAndSettle();
    final mute = tester.widget<ChannelToggleButton>(
      find.widgetWithText(ChannelToggleButton, 'M'),
    );
    expect(mute.isActive, isTrue);

    expect(find.text('2 tracks'), findsNothing);
    await tester.tap(find.byTooltip('Collapse group'));
    await tester.pumpAndSettle();
    expect(find.text('2 tracks'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('deleting the tracks too needs a confirmation', (tester) async {
    final scope = await container();
    await pump(
      tester,
      scope,
      (context, ref) => TextButton(
        onPressed: () => confirmDeleteGroupWithTracks(context, ref, _drums),
        child: const Text('open'),
      ),
    );
    await tester.tap(find.text('open'));
    await tester.pumpAndSettle();
    expect(find.textContaining('This deletes 2 tracks'), findsOneWidget);

    await tester.tap(find.text('Cancel'));
    await tester.pumpAndSettle();
    verifyNever(
      () => api.crateApiTrackGroupDeleteTrackGroupWithTracks(
        ctx: any(named: 'ctx'),
        groupId: any(named: 'groupId'),
      ),
    );
  });

  testWidgets('the dialog groups the ticked tracks under a name', (
    tester,
  ) async {
    final scope = await container();
    when(
      () => api.crateApiTrackGroupCreateTrackGroup(
        ctx: any(named: 'ctx'),
        name: any(named: 'name'),
        trackIds: any(named: 'trackIds'),
      ),
    ).thenAnswer((_) async => 9);
    await pump(
      tester,
      scope,
      (context, ref) => TextButton(
        onPressed: () =>
            showGroupTracksDialog(context, ref, selected: {3}.lock),
        child: const Text('open'),
      ),
    );
    await tester.tap(find.text('open'));
    await tester.pumpAndSettle();
    expect(find.text('Now in Drums'), findsNWidgets(2));

    // Without a track or a name there is nothing to group.
    ElevatedButton submit() =>
        tester.widget(find.widgetWithText(ElevatedButton, 'Group tracks'));
    await tester.tap(find.text('Bass'));
    await tester.pump();
    expect(submit().onPressed, isNull);
    expect(find.text('Select at least one track'), findsOneWidget);
    await tester.tap(find.text('Bass'));
    await tester.tap(find.text('Kick'));
    await tester.enterText(find.byType(TextField), '  ');
    await tester.pump();
    expect(submit().onPressed, isNull);

    await tester.enterText(find.byType(TextField), 'Low end');
    await tester.pump();
    await tester.tap(find.widgetWithText(ElevatedButton, 'Group tracks'));
    await tester.pumpAndSettle();
    verify(
      () => api.crateApiTrackGroupCreateTrackGroup(
        ctx: any(named: 'ctx'),
        name: 'Low end',
        trackIds: [1, 3],
      ),
    ).called(1);
    expect(scope.read(trackGroupProvider).selectedId, 9);
  });

  testWidgets('routing lists the buses and a new one', (tester) async {
    final scope = await container();
    when(
      () => api.crateApiTrackGroupRouteTrackGroupToBus(
        ctx: any(named: 'ctx'),
        groupId: 9,
        busId: 5,
      ),
    ).thenAnswer((_) async => 5);
    when(
      () => api.crateApiMixerGetBuses(ctx: any(named: 'ctx')),
    ).thenAnswer((_) async => {});
    when(
      () => api.crateApiMixerGetRoutingMatrix(ctx: any(named: 'ctx')),
    ).thenAnswer((_) async => []);
    await pump(
      tester,
      scope,
      (context, ref) => TextButton(
        onPressed: () => showRouteGroupToBusMenu(context, ref, _drums),
        child: const Text('open'),
      ),
    );
    await tester.tap(find.text('open'));
    await tester.pumpAndSettle();
    expect(find.text('New bus “Drums”'), findsOneWidget);
    await tester.tap(find.text('Rhythm'));
    await tester.pumpAndSettle();
    verify(
      () => api.crateApiTrackGroupRouteTrackGroupToBus(
        ctx: any(named: 'ctx'),
        groupId: 9,
        busId: 5,
      ),
    ).called(1);
  });
}
