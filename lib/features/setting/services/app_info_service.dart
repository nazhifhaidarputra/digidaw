import 'dart:io';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/models/app_distribution.dart';
import 'package:karbeat/features/setting/models/info_settings_state.dart';
import 'package:package_info_plus/package_info_plus.dart';

class AppInfoService {
  Future<String> loadVersion() async {
    final info = await PackageInfo.fromPlatform();
    return info.version;
  }

  /// How this copy was packaged: from the sandbox it runs in, else from the
  /// `distribution` marker its package put next to the executable.
  Future<AppDistributionInfo> loadDistribution() async {
    final environment = Platform.environment;
    if (environment.containsKey('FLATPAK_ID')) {
      return (kind: AppDistribution.flatpak, marker: 'flatpak');
    }
    if (environment.containsKey('SNAP')) {
      return (kind: AppDistribution.snap, marker: 'snap');
    }
    final separator = Platform.pathSeparator;
    final directory = File(Platform.resolvedExecutable).parent.path;
    final file = File('$directory${separator}distribution');
    final read = await attemptAsync(() async {
      if (!await file.exists()) return null;
      return (await file.readAsString()).trim();
    });
    String? marker;
    switch (read) {
      case Ok(:final value):
        marker = value;
      case Error(:final error):
        AppLogger.warn('Could not read the distribution marker: $error');
    }
    if (marker != null && marker.isNotEmpty) {
      return (kind: AppDistribution.fromMarker(marker), marker: marker);
    }
    // An AppImage runtime names its image even when the marker is missing.
    if (environment.containsKey('APPIMAGE')) {
      return (kind: AppDistribution.appImage, marker: 'appimage');
    }
    return (kind: AppDistribution.source, marker: 'source');
  }
}

final appInfoServiceProvider = Provider<AppInfoService>((ref) {
  return AppInfoService();
});

final appVersionProvider = FutureProvider<String>((ref) {
  return ref.read(appInfoServiceProvider).loadVersion();
});

final appDistributionProvider = FutureProvider<AppDistributionInfo>((ref) {
  return ref.read(appInfoServiceProvider).loadDistribution();
});

final infoSettingsProvider = Provider<InfoSettingsState>((ref) {
  return ref
      .watch(appVersionProvider)
      .when(
        data: (version) => InfoSettingsState(version: version),
        loading: () => const InfoSettingsState(isLoading: true),
        error: (error, _) => InfoSettingsState(errorMessage: error.toString()),
      );
});
