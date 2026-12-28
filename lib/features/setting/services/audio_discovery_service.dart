import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/src/rust/api/audio_settings.dart' as audio_settings_api;
import 'package:karbeat/src/rust/api/project.dart';

class AudioDiscoveryService {
  Future<Result<IList<audio_settings_api.UiAudioHostInfo>>> listOutputHosts() {
    return attemptAsync(() async {
      return (await audio_settings_api.listOutputHosts()).lock;
    });
  }

  Future<Result<IList<audio_settings_api.UiOutputDeviceInfo>>>
  listOutputDevices(String? hostName) {
    return attemptAsync(() async {
      return (await audio_settings_api.listOutputDevices(
        hostName: hostName,
      )).lock;
    });
  }

  Future<Result<IList<audio_settings_api.UiInputDeviceInfo>>> listInputDevices(
    String? hostName,
  ) {
    return attemptAsync(() async {
      return (await audio_settings_api.listInputDevices(
        hostName: hostName,
      )).lock;
    });
  }

  Future<Result<audio_settings_api.UiAudioRuntimeSettings>> applyInputSelection(
    DawContext context,
    bool enabled,
    String? deviceId,
  ) {
    return attemptAsync(
      () => audio_settings_api.setInputSelection(
        ctx: context,
        enabled: enabled,
        deviceId: deviceId,
      ),
    );
  }

  Future<Result<audio_settings_api.UiAudioRuntimeSettings>>
  applyOutputSelection(DawContext context, String? hostName, String? deviceId) {
    return attemptAsync(
      () => audio_settings_api.setOutputSelection(
        ctx: context,
        hostName: hostName,
        deviceId: deviceId,
      ),
    );
  }

  /// Reports what the engine runs with now, and whenever the device stream
  /// changes, such as when another device takes over.
  Stream<audio_settings_api.UiAudioRuntimeSettings> watchRuntimeSettings(
    DawContext context,
  ) => audio_settings_api.subscribeAudioRuntimeSettings(ctx: context);

  /// Tries the selected output again after another device took its place.
  Future<Result<void>> retryOutputDevice(DawContext context) =>
      attemptAsync(() => audio_settings_api.retryOutputDevice(ctx: context));
}
