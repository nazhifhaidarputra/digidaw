import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/automation_provider.dart';
import 'package:karbeat/app/providers/timeline_state.dart';
import 'package:karbeat/app/providers/transport_state.dart';
import 'package:karbeat/app/providers/workspace_state.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/services/workspace_settings_provider.dart';
import 'package:karbeat/features/setting/services/workspace_settings_service.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/settings.dart';
import 'package:karbeat/src/rust/frb_generated.dart';
import 'package:mocktail/mocktail.dart';

class _MockDawContext extends Mock implements DawContext {}

class _MockRustLibApi extends Mock implements RustLibApi {}

class _Store extends Fake implements ApplicationDataStore {
  @override
  UiTransportState get transport =>
      const UiTransportState(bpm: 120, timeSignature: (4, 4));
}

class _ProjectNotifier extends ProjectNotifier {
  final DawContext context = _MockDawContext();

  @override
  DawContext get dawContext => context;

  @override
  Future<ApplicationDataStore> build() async => _Store();
}

class _Service extends WorkspaceSettingsService {
  _Service(this.loaded);

  final Result<UiWorkspaceSettings> loaded;
  final saved = <UiWorkspaceSettings>[];

  @override
  Future<Result<UiWorkspaceSettings>> load() async => loaded;

  @override
  Future<Result<void>> save(UiWorkspaceSettings settings) async {
    saved.add(settings);
    return Result.ok(null);
  }
}

const _left = UiWorkspaceSettings(
  topBarHeight: 90,
  snapToGrid: true,
  followPlayhead: false,
  transport: UiTransportToggles(
    looping: true,
    metronome: true,
    punching: true,
    countInBars: 2,
  ),
);

void main() {
  final api = _MockRustLibApi();

  setUpAll(() {
    registerFallbackValue(_MockDawContext());
    RustLib.initMock(api: api);
  });

  Future<ProviderContainer> makeContainer(_Service service) async {
    reset(api);
    when(
      () => api.crateApiProjectGetTransportState(ctx: any(named: 'ctx')),
    ).thenAnswer((_) async => _Store().transport);
    when(
      () => api.crateApiTransportSetLooping(
        ctx: any(named: 'ctx'),
        val: any(named: 'val'),
      ),
    ).thenAnswer((_) async {});
    final container = ProviderContainer(
      overrides: [
        projectProvider.overrideWith(_ProjectNotifier.new),
        workspaceSettingsServiceProvider.overrideWithValue(service),
        transportPositionStreamProvider.overrideWith(
          (ref) => const Stream.empty(),
        ),
        tempoAutomatedProvider.overrideWithValue(false),
        punchRegionProvider.overrideWithValue(null),
      ],
    );
    addTearDown(container.dispose);
    await container.read(projectProvider.future);
    return container;
  }

  test('the workspace comes back as it was left and is remembered', () async {
    final service = _Service(Result.ok(_left));
    final container = await makeContainer(service);
    await container.read(workspaceSettingsProvider.notifier).initialize();

    final ctx = container.read(projectProvider.notifier).dawContext;
    verify(() => api.crateApiTransportSetLooping(ctx: ctx, val: true));
    verify(() => api.crateApiAudioSetMetronomeActive(ctx: ctx, active: true));
    verify(() => api.crateApiTransportSetCountIn(ctx: ctx, bars: 2));
    verify(() => api.crateApiTransportSetPunching(ctx: ctx, active: true));
    final transport = container.read(transportProvider).requireValue;
    expect(transport.isLooping, isTrue);
    expect(transport.isMetronomeActive, isTrue);
    expect(transport.isPunching, isTrue);
    expect(transport.countInBars, 2);
    expect(container.read(workspaceStateProvider).snapToGrid, isTrue);
    expect(container.read(workspaceSettingsProvider).topBarHeight, 90);
    expect(service.saved, isEmpty);

    final notifier = container.read(transportProvider.notifier);
    await notifier.toggleLoop();
    expect(service.saved.last.transport.looping, isFalse);
    notifier.toggleMetronomeActive();
    expect(service.saved.last.transport.metronome, isFalse);
    notifier.cycleCountIn();
    expect(service.saved.last.transport.countInBars, 4);
    // Restored punching can be turned off in a song without a punch region.
    notifier.togglePunching();
    expect(service.saved.last.transport.punching, isFalse);
    container.read(workspaceStateProvider.notifier)
      ..toggleSnapToGrid()
      ..toggleFollowPlayhead();
    container
        .read(workspaceSettingsProvider.notifier)
        .rememberTopBarHeight(120);
    expect(
      service.saved.last,
      const UiWorkspaceSettings(
        topBarHeight: 120,
        snapToGrid: false,
        followPlayhead: true,
        transport: UiTransportToggles(
          looping: false,
          metronome: false,
          punching: false,
          countInBars: 4,
        ),
      ),
    );
    final saves = service.saved.length;
    // The on-screen keyboard is not remembered.
    container
        .read(workspaceStateProvider.notifier)
        .toggleFloatingMidiKeyboard();
    expect(service.saved, hasLength(saves));
  });
}
