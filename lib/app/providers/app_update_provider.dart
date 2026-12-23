import 'dart:async';
import 'dart:io';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/models/app_distribution.dart';
import 'package:karbeat/features/setting/services/app_info_service.dart';
import 'package:karbeat/features/update/models/app_release.dart';
import 'package:karbeat/features/update/models/release_version.dart';
import 'package:karbeat/features/update/services/release_feed.dart';
import 'package:karbeat/features/update/services/update_package.dart';
import 'package:karbeat/features/update/services/update_service.dart';
import 'package:path_provider/path_provider.dart';

part 'app_update_provider.freezed.dart';

/// Where an update stands.
enum UpdatePhase {
  /// No newer release is known.
  idle,

  /// A newer release was found and can be installed.
  available,
  downloading,
  installing,

  /// The update is installed, or ready to install, once the app restarts.
  ready,

  /// The last attempt failed; it can be tried again.
  failed,
}

@freezed
abstract class AppUpdateState with _$AppUpdateState {
  const AppUpdateState._();

  const factory AppUpdateState({
    /// The newer release, once one was found.
    AppRelease? release,

    /// Version of this copy.
    ReleaseVersion? current,

    /// How this copy was installed.
    AppDistributionInfo? distribution,
    @Default(UpdatePhase.idle) UpdatePhase phase,

    /// Bytes downloaded so far, and the total when known.
    @Default(0) int received,
    int? total,

    /// Why the last attempt failed.
    String? error,
  }) = _AppUpdateState;

  /// Fraction of the download done, or null while the size is unknown.
  double? get progress => switch (total) {
    final total? when total > 0 => (received / total).clamp(0.0, 1.0),
    _ => null,
  };

  /// Whether this copy can download and install the release itself.
  bool get installsItself => canSelfUpdate(distribution?.kind);
}

/// Where this copy runs from.
typedef UpdateHost = ({
  /// Whether this platform gets packages from the releases.
  bool supported,
  int processId,
  String executable,

  /// Path of the AppImage this copy runs from, if any.
  String? appImage,
});

final updateHostProvider = Provider<UpdateHost>((ref) {
  return (
    supported: Platform.isLinux || Platform.isWindows,
    processId: pid,
    executable: Platform.resolvedExecutable,
    appImage: Platform.environment['APPIMAGE'],
  );
});

final releaseFeedProvider = Provider<ReleaseFeed>((ref) => GitHubReleaseFeed());

final updateServiceProvider = Provider<UpdateService>((ref) => UpdateService());

/// Folder the packages of [tag] are downloaded to.
final updateFolderProvider = Provider<Future<Directory> Function(String tag)>((
  ref,
) {
  return (tag) async {
    final temporary = await getTemporaryDirectory();
    final separator = Platform.pathSeparator;
    return Directory(
      '${temporary.path}${separator}digidaw-update$separator$tag',
    );
  };
});

/// Finds a newer release at startup and installs it on request.
class AppUpdateNotifier extends Notifier<AppUpdateState> {
  bool _checked = false;
  DownloadCancellation? _cancellation;
  InstallPlan? _plan;

  @override
  AppUpdateState build() => const AppUpdateState();

  /// Looks for a newer release, once per run. A newer one is announced with
  /// one notification; a failed check is only logged.
  Future<void> checkForUpdate() async {
    if (_checked) return;
    _checked = true;
    if (!ref.read(updateHostProvider).supported) return;

    final versionText = await attemptAsync(
      () => ref.read(appVersionProvider.future),
    );
    final current = switch (versionText) {
      Ok(:final value) => ReleaseVersion.tryParse(value),
      Error() => null,
    };
    if (current == null) {
      AppLogger.warn('Update check skipped: unreadable app version');
      return;
    }
    final distribution = await attemptAsync(
      () => ref.read(appDistributionProvider.future),
    );
    final releases = await ref.read(releaseFeedProvider).fetch();
    if (!ref.mounted) return;
    final IList<AppRelease> list;
    switch (releases) {
      case Ok(:final value):
        list = value;
      case Error(:final error):
        AppLogger.warn('Could not check for updates: $error');
        return;
    }
    final release = newerRelease(list, current);
    if (release == null) {
      AppLogger.info('DigiDAW $current is up to date');
      return;
    }
    AppLogger.info('DigiDAW ${release.version} is available');
    state = state.copyWith(
      release: release,
      current: current,
      distribution: distribution.unwrapOr((kind: null, marker: 'unknown')),
      phase: UpdatePhase.available,
    );
    ref
        .read(notificationProvider.notifier)
        .info(
          tr('app-update-notification-message', {'version': release.tag}),
          title: tr('app-update-notification-title'),
          duration: const Duration(seconds: 8),
        );
  }

  /// Downloads, verifies and installs the newer release. Ends [UpdatePhase.ready]
  /// or [UpdatePhase.failed]; a cancelled download goes back to
  /// [UpdatePhase.available].
  Future<void> install() async {
    final release = state.release;
    if (release == null) return;
    if (state.phase
        case UpdatePhase.downloading ||
            UpdatePhase.installing ||
            UpdatePhase.ready) {
      return;
    }
    final kind = state.distribution?.kind;
    final marker = state.distribution?.marker ?? 'unknown';
    ReleaseAsset? package;
    for (final asset in release.assets) {
      if (isUpdateAsset(kind, asset.name)) package = asset;
    }
    if (package == null) {
      _fail(tr('app-update-error-no-package', {'package': marker}));
      return;
    }
    final checksum = release.asset('${package.name}.sha256');
    if (checksum == null) {
      _fail(tr('app-update-error-no-checksum', {'file': package.name}));
      return;
    }

    state = state.copyWith(
      phase: UpdatePhase.downloading,
      received: 0,
      total: package.size > 0 ? package.size : null,
      error: null,
    );
    final cancellation = _cancellation = DownloadCancellation();
    final folder = await attemptAsync(
      () => ref.read(updateFolderProvider)(release.tag),
    );
    if (folder case Error(:final error)) {
      _fail(error);
      return;
    }
    var shownPercent = -1;
    final download = await ref
        .read(updateServiceProvider)
        .download(
          package,
          checksum,
          folder.ok(),
          cancellation: cancellation,
          onProgress: (received, total) {
            // Publishing every chunk would rebuild the progress views
            // thousands of times; whole percents are enough.
            final percent = total == null ? -1 : received * 100 ~/ total;
            if (!ref.mounted || percent == shownPercent) return;
            shownPercent = percent;
            state = state.copyWith(received: received, total: total);
          },
        );
    _cancellation = null;
    if (!ref.mounted) return;
    if (cancellation.isCancelled) {
      state = state.copyWith(phase: UpdatePhase.available, received: 0);
      return;
    }
    final File file;
    switch (download) {
      case Ok(:final value):
        file = value;
      case Error(:final error):
        _fail(error);
        return;
    }

    final host = ref.read(updateHostProvider);
    final plan = planInstall(kind, (
      processId: host.processId,
      executable: host.executable,
      appImage: host.appImage,
      package: file.path,
    ));
    if (plan == null) {
      _fail(tr('app-update-error-no-package', {'package': marker}));
      return;
    }
    state = state.copyWith(phase: UpdatePhase.installing);
    final installed = await ref.read(updateServiceProvider).install(plan);
    if (!ref.mounted) return;
    if (installed case Error(:final error)) {
      _fail(error);
      return;
    }
    _plan = plan;
    state = state.copyWith(phase: UpdatePhase.ready);
  }

  /// Stops a running download.
  void cancelDownload() => _cancellation?.cancel();

  /// Starts the step that restarts into the new version once this process
  /// has exited. The caller closes the app after it succeeds.
  Future<Result<void>> startRestart() async {
    final plan = _plan;
    if (plan == null || state.phase != UpdatePhase.ready) {
      return Result.error(UpdateException(tr('app-update-error-not-ready')));
    }
    final started = await ref.read(updateServiceProvider).startRestart(plan);
    if (started case Error(:final error) when ref.mounted) {
      _fail(tr('app-update-error-restart', {'reason': error.toString()}));
    }
    return started;
  }

  void _fail(Object error) {
    AppLogger.warn('Update failed: $error');
    state = state.copyWith(phase: UpdatePhase.failed, error: error.toString());
  }
}

final appUpdateProvider = NotifierProvider<AppUpdateNotifier, AppUpdateState>(
  AppUpdateNotifier.new,
);
