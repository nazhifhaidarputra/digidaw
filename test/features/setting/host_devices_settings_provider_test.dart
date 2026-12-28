import 'dart:async';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/services/audio_discovery_service.dart';
import 'package:karbeat/features/setting/services/audio_input_preferences_service.dart';
import 'package:karbeat/features/setting/services/audio_output_preferences_service.dart';
import 'package:karbeat/features/setting/services/host_devices_settings_provider.dart';
import 'package:karbeat/features/setting/view/host_devices_settings_page.dart';
import 'package:karbeat/src/rust/api/audio_settings.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:mocktail/mocktail.dart';

class _MockDawContext extends Mock implements DawContext {}

class _FakeAudioDiscoveryService extends AudioDiscoveryService {
  final hosts = IList([
    const UiAudioHostInfo(
      hostName: null,
      displayName: 'System default (WASAPI)',
    ),
    const UiAudioHostInfo(hostName: 'ASIO', displayName: 'ASIO'),
  ]);
  final deviceRequests =
      <String?, Completer<Result<IList<UiOutputDeviceInfo>>>>{};
  String? appliedHost;
  String? appliedDevice;
  Exception? applyError;
  IList<UiInputDeviceInfo> inputDevices = IList(const [
    UiInputDeviceInfo(
      deviceId: null,
      displayName: 'System default input',
      isCurrentSystemDefault: true,
    ),
    UiInputDeviceInfo(
      deviceId: 'Microphone',
      displayName: 'Microphone',
      isCurrentSystemDefault: false,
    ),
  ]);
  ({bool enabled, String? deviceId})? appliedInput;
  Exception? inputApplyError;
  final runtimeUpdates = StreamController<UiAudioRuntimeSettings>.broadcast();
  int retries = 0;

  @override
  Stream<UiAudioRuntimeSettings> watchRuntimeSettings(DawContext context) =>
      runtimeUpdates.stream;

  @override
  Future<Result<void>> retryOutputDevice(DawContext context) async {
    retries++;
    return Result.ok(null);
  }

  @override
  Future<Result<IList<UiInputDeviceInfo>>> listInputDevices(
    String? hostName,
  ) async {
    return Result.ok(inputDevices);
  }

  @override
  Future<Result<UiAudioRuntimeSettings>> applyInputSelection(
    DawContext context,
    bool enabled,
    String? deviceId,
  ) async {
    final error = inputApplyError;
    if (error != null) return Result.error(error);
    appliedInput = (enabled: enabled, deviceId: deviceId);
    return Result.ok(
      _settings(null, null).copyWith(
        requestedInput: UiRequestedInputConfig(
          enabled: enabled,
          deviceId: deviceId,
        ),
      ),
    );
  }

  @override
  Future<Result<IList<UiAudioHostInfo>>> listOutputHosts() async {
    return Result.ok(hosts);
  }

  @override
  Future<Result<IList<UiOutputDeviceInfo>>> listOutputDevices(
    String? hostName,
  ) {
    return deviceRequests
        .putIfAbsent(hostName, Completer<Result<IList<UiOutputDeviceInfo>>>.new)
        .future;
  }

  @override
  Future<Result<UiAudioRuntimeSettings>> applyOutputSelection(
    DawContext context,
    String? hostName,
    String? deviceId,
  ) async {
    final error = applyError;
    if (error != null) return Result.error(error);
    appliedHost = hostName;
    appliedDevice = deviceId;
    return Result.ok(_settings(hostName, deviceId));
  }
}

UiAudioRuntimeSettings _settings(String? hostName, String? deviceId) {
  return UiAudioRuntimeSettings(
    requestedOutput: UiRequestedOutputConfig(
      host: hostName == null
          ? const UiOutputHostSelection.systemDefault()
          : UiOutputHostSelection.named(name: hostName),
      device: deviceId == null
          ? const UiOutputDeviceSelection.systemDefault()
          : UiOutputDeviceSelection.specific(id: deviceId, name: deviceId),
    ),
    requestedDsp: const UiRequestedDspConfig(
      sampleRate: 48000,
      blockSize: 1024,
    ),
    requestedInput: const UiRequestedInputConfig(enabled: false),
    streamStatus: const UiDeviceStreamStatus.starting(),
  );
}

class _FakeInputPreferencesService extends AudioInputPreferencesService {
  AudioInputPreferences loaded = (enabled: false, deviceId: null);
  AudioInputPreferences? saved;

  @override
  Future<Result<AudioInputPreferences>> load() async => Result.ok(loaded);

  @override
  Future<Result<void>> save(AudioInputPreferences value) async {
    saved = value;
    return Result.ok(null);
  }
}

class _FakeOutputPreferencesService extends AudioOutputPreferencesService {
  AudioOutputPreferences loaded = (hostName: null, deviceId: null);
  AudioOutputPreferences? saved;

  @override
  Future<Result<AudioOutputPreferences>> load() async => Result.ok(loaded);

  @override
  Future<Result<void>> save(AudioOutputPreferences value) async {
    saved = value;
    return Result.ok(null);
  }
}

IList<UiOutputDeviceInfo> _devices(String name) => IList([
  const UiOutputDeviceInfo(
    deviceId: null,
    displayName: 'System default output',
    isCurrentSystemDefault: true,
  ),
  UiOutputDeviceInfo(
    deviceId: name,
    displayName: name,
    isCurrentSystemDefault: false,
  ),
]);

void main() {
  test('loads typed hosts and system-default output devices', () async {
    final service = _FakeAudioDiscoveryService();
    final container = ProviderContainer(
      overrides: [audioDiscoveryServiceProvider.overrideWithValue(service)],
    );
    addTearDown(container.dispose);

    final initialization = container
        .read(hostDevicesSettingsProvider.notifier)
        .initialize();
    await Future<void>.delayed(Duration.zero);
    service.deviceRequests[null]!.complete(Result.ok(_devices('Speakers')));
    final result = await initialization;

    expect(result.isOk(), isTrue);
    final state = container.read(hostDevicesSettingsProvider);
    expect(state.availableHosts.first.hostName, isNull);
    expect(state.availableOutputDevices.first.deviceId, isNull);
    expect(state.availableOutputDevices.last.displayName, 'Speakers');
  });

  test('a stale device response cannot overwrite a newer host', () async {
    final service = _FakeAudioDiscoveryService();
    final container = ProviderContainer(
      overrides: [audioDiscoveryServiceProvider.overrideWithValue(service)],
    );
    addTearDown(container.dispose);
    final notifier = container.read(hostDevicesSettingsProvider.notifier);

    final initial = notifier.initialize();
    await Future<void>.delayed(Duration.zero);
    final newer = notifier.selectHost('ASIO');
    await Future<void>.delayed(Duration.zero);
    service.deviceRequests['ASIO']!.complete(
      Result.ok(_devices('ASIO Device')),
    );
    expect((await newer).isOk(), isTrue);
    service.deviceRequests[null]!.complete(Result.ok(_devices('Old Device')));
    expect((await initial).isOk(), isTrue);

    final state = container.read(hostDevicesSettingsProvider);
    expect(state.selectedHostName, 'ASIO');
    expect(state.availableOutputDevices.last.displayName, 'ASIO Device');
  });

  test('restores, applies, and persists a specific output selection', () async {
    final service = _FakeAudioDiscoveryService();
    final preferences = _FakeOutputPreferencesService()
      ..loaded = (hostName: 'ASIO', deviceId: 'ASIO Device');
    final container = ProviderContainer(
      overrides: [
        audioDiscoveryServiceProvider.overrideWithValue(service),
        audioOutputPreferencesServiceProvider.overrideWithValue(preferences),
        audioInputPreferencesServiceProvider.overrideWithValue(
          _FakeInputPreferencesService(),
        ),
      ],
    );
    addTearDown(container.dispose);

    final initialization = container
        .read(hostDevicesSettingsProvider.notifier)
        .initialize(_MockDawContext());
    await Future<void>.delayed(Duration.zero);
    service.deviceRequests['ASIO']!.complete(
      Result.ok(_devices('ASIO Device')),
    );

    expect((await initialization).isOk(), isTrue);
    expect(service.appliedHost, 'ASIO');
    expect(service.appliedDevice, 'ASIO Device');
    expect(preferences.saved?.hostName, 'ASIO');
    expect(preferences.saved?.deviceId, 'ASIO Device');
  });

  test('missing saved host falls back to explicit system defaults', () async {
    final service = _FakeAudioDiscoveryService();
    final preferences = _FakeOutputPreferencesService()
      ..loaded = (hostName: 'Missing', deviceId: 'Missing Device');
    final container = ProviderContainer(
      overrides: [
        audioDiscoveryServiceProvider.overrideWithValue(service),
        audioOutputPreferencesServiceProvider.overrideWithValue(preferences),
        audioInputPreferencesServiceProvider.overrideWithValue(
          _FakeInputPreferencesService(),
        ),
      ],
    );
    addTearDown(container.dispose);

    final initialization = container
        .read(hostDevicesSettingsProvider.notifier)
        .initialize(_MockDawContext());
    await Future<void>.delayed(Duration.zero);
    service.deviceRequests[null]!.complete(Result.ok(_devices('Speakers')));

    expect((await initialization).isOk(), isTrue);
    expect(service.appliedHost, isNull);
    expect(service.appliedDevice, isNull);
    expect(preferences.saved?.hostName, isNull);
    expect(
      container.read(hostDevicesSettingsProvider).fallbackReason,
      isNotNull,
    );
  });

  test('backend rejection restores the previously selected output', () async {
    final service = _FakeAudioDiscoveryService();
    final preferences = _FakeOutputPreferencesService();
    final container = ProviderContainer(
      overrides: [
        audioDiscoveryServiceProvider.overrideWithValue(service),
        audioOutputPreferencesServiceProvider.overrideWithValue(preferences),
        audioInputPreferencesServiceProvider.overrideWithValue(
          _FakeInputPreferencesService(),
        ),
      ],
    );
    addTearDown(container.dispose);
    final notifier = container.read(hostDevicesSettingsProvider.notifier);

    final initialization = notifier.initialize(_MockDawContext());
    await Future<void>.delayed(Duration.zero);
    service.deviceRequests[null]!.complete(Result.ok(_devices('Speakers')));
    expect((await initialization).isOk(), isTrue);
    service.applyError = Exception('device failed to open');

    final result = await notifier.selectOutputDevice('Speakers');

    expect(result.isErr(), isTrue);
    expect(
      container.read(hostDevicesSettingsProvider).selectedOutputDeviceId,
      isNull,
    );
  });

  test('restores, applies, and persists the input selection', () async {
    final service = _FakeAudioDiscoveryService();
    final input = _FakeInputPreferencesService()
      ..loaded = (enabled: true, deviceId: 'Microphone');
    final container = ProviderContainer(
      overrides: [
        audioDiscoveryServiceProvider.overrideWithValue(service),
        audioOutputPreferencesServiceProvider.overrideWithValue(
          _FakeOutputPreferencesService(),
        ),
        audioInputPreferencesServiceProvider.overrideWithValue(input),
      ],
    );
    addTearDown(container.dispose);
    final notifier = container.read(hostDevicesSettingsProvider.notifier);

    final initialization = notifier.initialize(_MockDawContext());
    await Future<void>.delayed(Duration.zero);
    service.deviceRequests[null]!.complete(Result.ok(_devices('Speakers')));
    expect((await initialization).isOk(), isTrue);

    expect(service.appliedInput, (enabled: true, deviceId: 'Microphone'));
    final state = container.read(hostDevicesSettingsProvider);
    expect(state.inputEnabled, isTrue);
    expect(state.availableInputDevices.last.displayName, 'Microphone');

    expect((await notifier.setInputEnabled(false)).isOk(), isTrue);
    expect(service.appliedInput, (enabled: false, deviceId: 'Microphone'));
    expect(input.saved, (enabled: false, deviceId: 'Microphone'));
  });

  test('a missing saved input device falls back to the default', () async {
    final service = _FakeAudioDiscoveryService();
    final input = _FakeInputPreferencesService()
      ..loaded = (enabled: true, deviceId: 'Unplugged');
    final container = ProviderContainer(
      overrides: [
        audioDiscoveryServiceProvider.overrideWithValue(service),
        audioOutputPreferencesServiceProvider.overrideWithValue(
          _FakeOutputPreferencesService(),
        ),
        audioInputPreferencesServiceProvider.overrideWithValue(input),
      ],
    );
    addTearDown(container.dispose);

    final initialization = container
        .read(hostDevicesSettingsProvider.notifier)
        .initialize(_MockDawContext());
    await Future<void>.delayed(Duration.zero);
    service.deviceRequests[null]!.complete(Result.ok(_devices('Speakers')));
    expect((await initialization).isOk(), isTrue);

    expect(service.appliedInput, (enabled: true, deviceId: null));
  });

  testWidgets('tells when another device plays and offers a new attempt', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(800, 1600);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    final service = _FakeAudioDiscoveryService();
    final container = ProviderContainer(
      overrides: [
        audioDiscoveryServiceProvider.overrideWithValue(service),
        audioOutputPreferencesServiceProvider.overrideWithValue(
          _FakeOutputPreferencesService(),
        ),
        audioInputPreferencesServiceProvider.overrideWithValue(
          _FakeInputPreferencesService(),
        ),
      ],
    );
    addTearDown(container.dispose);
    addTearDown(service.runtimeUpdates.close);
    final notifier = container.read(hostDevicesSettingsProvider.notifier);
    service.deviceRequests[null] = Completer()
      ..complete(Result.ok(_devices('Speakers')));
    await notifier.initialize(_MockDawContext());
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const MaterialApp(
          home: Scaffold(body: HostDevicesSettingsPage()),
        ),
      ),
    );
    final retry = find.widgetWithText(
      TextButton,
      'Try the selected output again',
    );
    int notices() {
      final queue = container.read(notificationProvider);
      return queue.pendingCount + (queue.current == null ? 0 : 1);
    }

    Future<void> report(UiAudioRuntimeSettings settings) async {
      service.runtimeUpdates.add(settings);
      await tester.pumpAndSettle();
    }

    expect(retry, findsNothing);
    expect(notices(), 0);

    final replaced = _settings('JACK', null).copyWith(
      actualStream: const UiActualDeviceStreamConfig(
        hostName: 'ALSA',
        deviceId: 'speakers',
        deviceName: 'Built-in speakers',
        sampleRate: 48000,
        channels: 2,
        callbackBufferSize: 512,
      ),
      outputFallback: 'the server is not running',
      streamStatus: const UiDeviceStreamStatus.running(),
    );
    await report(replaced);
    // The same news again, such as with a new input device, is not repeated.
    await report(replaced.copyWith(actualInput: null));

    expect(notices(), 1);
    expect(
      find.textContaining('Built-in speakers', findRichText: true),
      findsWidgets,
    );
    expect(find.textContaining('the server is not running'), findsOneWidget);
    await tester.tap(retry);
    expect(service.retries, 1);

    await report(
      replaced.copyWith(streamStatus: const UiDeviceStreamStatus.starting()),
    );
    expect(tester.widget<TextButton>(retry).onPressed, isNull);

    await report(replaced);
    expect(tester.widget<TextButton>(retry).onPressed, isNotNull);
    expect(notices(), 2);

    // An answer to a change must not hide what the stream reported.
    await notifier.selectOutputDevice('Speakers');
    await tester.pumpAndSettle();
    expect(retry, findsOneWidget);

    await report(replaced.copyWith(outputFallback: null));
    expect(retry, findsNothing);
    expect(notices(), 2);
  });
}
