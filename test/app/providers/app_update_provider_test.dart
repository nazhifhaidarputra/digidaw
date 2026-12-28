import 'dart:async';
import 'dart:io';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/app_update_provider.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/theme/app_bar_colors.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/models/app_distribution.dart';
import 'package:karbeat/features/setting/services/app_info_service.dart';
import 'package:karbeat/features/update/models/app_release.dart';
import 'package:karbeat/features/update/models/release_version.dart';
import 'package:karbeat/features/update/services/release_feed.dart';
import 'package:karbeat/features/update/services/update_package.dart';
import 'package:karbeat/features/update/services/update_service.dart';
import 'package:karbeat/features/update/view/update_button.dart';
import 'package:karbeat/features/workspace/view/workspace_info_bar.dart';

const _archive = 'digidaw-0.11.0-linux-x64.tar.gz';

AppRelease _release(String tag, {List<String> assets = const []}) => AppRelease(
  tag: tag,
  version: ReleaseVersion.tryParse(tag)!,
  page: Uri.parse('https://example.com/$tag'),
  assets: [
    for (final name in assets)
      ReleaseAsset(
        name: name,
        downloadUrl: Uri.parse('https://example.com/$name'),
        size: 100,
      ),
  ].lock,
);

final _newer = _release('v0.11.0', assets: [_archive, '$_archive.sha256']);

class _FakeFeed implements ReleaseFeed {
  _FakeFeed(this.result);

  Result<IList<AppRelease>> result;
  int calls = 0;

  @override
  Future<Result<IList<AppRelease>>> fetch() async {
    calls++;
    return result;
  }
}

class _FakeService implements UpdateService {
  final downloads = <(ReleaseAsset, ReleaseAsset, String)>[];
  final installs = <InstallPlan>[];
  final restarts = <InstallPlan>[];
  Result<File> Function() downloadResult = () =>
      Result.ok(File('/downloads/$_archive'));
  Result<void> installResult = const Ok(null);

  /// Completes the running download when set.
  Completer<void>? holdDownload;

  @override
  Future<Result<File>> download(
    ReleaseAsset asset,
    ReleaseAsset checksum,
    Directory folder, {
    DownloadProgress? onProgress,
    DownloadCancellation? cancellation,
  }) async {
    downloads.add((asset, checksum, folder.path));
    onProgress?.call(50, 100);
    await holdDownload?.future;
    if (cancellation?.isCancelled ?? false) {
      return Result.error(const UpdateException('cancelled'));
    }
    return downloadResult();
  }

  @override
  Future<Result<void>> install(InstallPlan plan) async {
    installs.add(plan);
    return installResult;
  }

  @override
  Future<Result<void>> startRestart(InstallPlan plan) async {
    restarts.add(plan);
    return const Ok(null);
  }
}

typedef _Rig = ({
  ProviderContainer container,
  _FakeFeed feed,
  _FakeService service,
});

_Rig _rig({
  Result<IList<AppRelease>>? releases,
  String version = '0.10.1',
  AppDistributionInfo distribution = (
    kind: AppDistribution.archive,
    marker: 'archive',
  ),
  bool supported = true,
}) {
  final feed = _FakeFeed(releases ?? Result.ok([_newer].lock));
  final service = _FakeService();
  final container = ProviderContainer.test(
    overrides: [
      appVersionProvider.overrideWith((ref) async => version),
      appDistributionProvider.overrideWith((ref) async => distribution),
      updateHostProvider.overrideWithValue((
        supported: supported,
        processId: 7,
        executable: '/home/me/.local/share/digidaw/digidaw',
        appImage: null,
      )),
      releaseFeedProvider.overrideWithValue(feed),
      updateServiceProvider.overrideWithValue(service),
      updateFolderProvider.overrideWithValue(
        (tag) async => Directory('/downloads/$tag'),
      ),
    ],
  );
  // Riverpod 3 pauses providers nobody listens to.
  container.listen(appUpdateProvider, (_, _) {});
  container.listen(notificationProvider, (_, _) {});
  return (container: container, feed: feed, service: service);
}

AppUpdateNotifier _notifier(_Rig rig) =>
    rig.container.read(appUpdateProvider.notifier);

AppUpdateState _state(_Rig rig) => rig.container.read(appUpdateProvider);

void main() {
  group('startup check', () {
    test('announces a newer release with one notification', () async {
      final rig = _rig();

      await _notifier(rig).checkForUpdate();
      await _notifier(rig).checkForUpdate();

      expect(rig.feed.calls, 1);
      final state = _state(rig);
      expect(state.phase, UpdatePhase.available);
      expect(state.release?.tag, 'v0.11.0');
      expect(state.current, ReleaseVersion.tryParse('0.10.1'));
      expect(state.installsItself, isTrue);
      final notifications = rig.container.read(notificationProvider);
      expect(notifications.current?.title, 'Update available');
      expect(
        notifications.current?.message,
        'DigiDAW v0.11.0 is available. Click "New Update" at the top to '
        'install it.',
      );
      expect(notifications.pendingCount, 0);
    });

    test('stays quiet when this copy is current', () async {
      final rig = _rig(version: '0.11.0');

      await _notifier(rig).checkForUpdate();

      expect(_state(rig).phase, UpdatePhase.idle);
      expect(_state(rig).release, isNull);
      expect(rig.container.read(notificationProvider).isEmpty, isTrue);
    });

    test('a failed check is not shown to the user', () async {
      final rig = _rig(
        releases: Result.error(const UpdateException('offline')),
      );

      await _notifier(rig).checkForUpdate();

      expect(_state(rig).phase, UpdatePhase.idle);
      expect(rig.container.read(notificationProvider).isEmpty, isTrue);
    });

    test('an unreadable app version skips the check', () async {
      final rig = _rig(version: 'dev');

      await _notifier(rig).checkForUpdate();

      expect(rig.feed.calls, 0);
      expect(_state(rig).phase, UpdatePhase.idle);
    });

    test('platforms without release packages never ask', () async {
      final rig = _rig(supported: false);

      await _notifier(rig).checkForUpdate();

      expect(rig.feed.calls, 0);
    });

    test('packages updated another way are still told', () async {
      final rig = _rig(
        distribution: (kind: AppDistribution.flatpak, marker: 'flatpak'),
      );

      await _notifier(rig).checkForUpdate();

      expect(_state(rig).phase, UpdatePhase.available);
      expect(_state(rig).installsItself, isFalse);
    });
  });

  group('install', () {
    test('downloads the package of this copy and installs it', () async {
      final rig = _rig();
      await _notifier(rig).checkForUpdate();

      await _notifier(rig).install();

      final (package, checksum, folder) = rig.service.downloads.single;
      expect(package.name, _archive);
      expect(checksum.name, '$_archive.sha256');
      expect(folder, '/downloads/v0.11.0');
      final plan = rig.service.installs.single;
      expect(plan.install.single.arguments, contains('/downloads/$_archive'));
      expect(plan.restart.arguments, contains('7'));
      expect(_state(rig).phase, UpdatePhase.ready);
      expect(_state(rig).error, isNull);

      final restarted = await _notifier(rig).startRestart();

      expect(restarted.isOk(), isTrue);
      expect(rig.service.restarts.single, same(plan));
    });

    test('shows the download progress while it runs', () async {
      final rig = _rig();
      await _notifier(rig).checkForUpdate();
      rig.service.holdDownload = Completer<void>();

      final install = _notifier(rig).install();
      await pumpEventQueue();

      expect(_state(rig).phase, UpdatePhase.downloading);
      expect(_state(rig).progress, 0.5);
      // A second request while one runs is ignored.
      await _notifier(rig).install();
      expect(rig.service.downloads, hasLength(1));

      rig.service.holdDownload?.complete();
      await install;
      expect(_state(rig).phase, UpdatePhase.ready);
    });

    test('a cancelled download offers the update again', () async {
      final rig = _rig();
      await _notifier(rig).checkForUpdate();
      rig.service.holdDownload = Completer<void>();

      final install = _notifier(rig).install();
      await pumpEventQueue();
      _notifier(rig).cancelDownload();
      rig.service.holdDownload?.complete();
      await install;

      expect(_state(rig).phase, UpdatePhase.available);
      expect(_state(rig).error, isNull);
      expect(rig.service.installs, isEmpty);
    });

    test('a release without this package fails', () async {
      final rig = _rig(
        releases: Result.ok(
          [
            _release('v0.11.0', assets: ['digidaw_0.11.0-1_amd64.deb']),
          ].lock,
        ),
      );
      await _notifier(rig).checkForUpdate();

      await _notifier(rig).install();

      expect(_state(rig).phase, UpdatePhase.failed);
      expect(_state(rig).error, 'This release has no "archive" package.');
      expect(rig.service.downloads, isEmpty);
    });

    test('a package without a checksum is not downloaded', () async {
      final rig = _rig(
        releases: Result.ok(
          [
            _release('v0.11.0', assets: [_archive]),
          ].lock,
        ),
      );
      await _notifier(rig).checkForUpdate();

      await _notifier(rig).install();

      expect(_state(rig).phase, UpdatePhase.failed);
      expect(_state(rig).error, 'This release has no checksum for $_archive.');
      expect(rig.service.downloads, isEmpty);
    });

    test('a failed download can be tried again', () async {
      final rig = _rig();
      await _notifier(rig).checkForUpdate();
      rig.service.downloadResult = () =>
          Result.error(const UpdateException('damaged'));

      await _notifier(rig).install();

      expect(_state(rig).phase, UpdatePhase.failed);
      expect(_state(rig).error, 'damaged');
      expect(rig.service.installs, isEmpty);

      rig.service.downloadResult = () =>
          Result.ok(File('/downloads/$_archive'));
      await _notifier(rig).install();

      expect(_state(rig).phase, UpdatePhase.ready);
      expect(_state(rig).error, isNull);
    });

    test('a failed install keeps the app as it is', () async {
      final rig = _rig();
      await _notifier(rig).checkForUpdate();
      rig.service.installResult = Result.error(
        const UpdateException('The installer stopped with exit code 126.'),
      );

      await _notifier(rig).install();

      expect(_state(rig).phase, UpdatePhase.failed);
      expect(_state(rig).error, 'The installer stopped with exit code 126.');
      final restarted = await _notifier(rig).startRestart();
      expect(restarted.isErr(), isTrue);
      expect(rig.service.restarts, isEmpty);
    });

    test('nothing restarts before the update is ready', () async {
      final rig = _rig();
      await _notifier(rig).checkForUpdate();

      final restarted = await _notifier(rig).startRestart();

      expect(restarted.err().toString(), "The update isn't installed yet.");
      expect(rig.service.restarts, isEmpty);
    });
  });

  group('top bar', () {
    Future<void> pumpButton(WidgetTester tester, _Rig rig) async {
      await tester.pumpWidget(
        UncontrolledProviderScope(
          container: rig.container,
          child: const MaterialApp(home: Scaffold(body: UpdateButton())),
        ),
      );
    }

    testWidgets('shows nothing until a newer release is found', (tester) async {
      final rig = _rig();
      await pumpButton(tester, rig);

      expect(find.byKey(const ValueKey('update-button')), findsNothing);

      await tester.runAsync(_notifier(rig).checkForUpdate);
      await tester.pump();

      expect(find.text('New Update v0.11.0'), findsOneWidget);
    });

    testWidgets('confirms, installs, then offers the restart', (tester) async {
      final rig = _rig();
      await tester.runAsync(_notifier(rig).checkForUpdate);
      await pumpButton(tester, rig);

      await tester.tap(find.text('New Update v0.11.0'));
      await tester.pumpAndSettle();

      expect(find.text('Update to v0.11.0?'), findsOneWidget);
      expect(rig.service.downloads, isEmpty);

      await tester.tap(find.byKey(const ValueKey('update-install')));
      await tester.runAsync(pumpEventQueue);
      await tester.pumpAndSettle();

      expect(rig.service.installs, hasLength(1));
      expect(find.byKey(const ValueKey('update-restart')), findsOneWidget);
      expect(find.text('Restart to update'), findsOneWidget);
    });

    testWidgets('a copy that cannot update itself links the release', (
      tester,
    ) async {
      final rig = _rig(
        distribution: (kind: AppDistribution.snap, marker: 'snap'),
      );
      await tester.runAsync(_notifier(rig).checkForUpdate);
      await pumpButton(tester, rig);

      await tester.tap(find.text('New Update v0.11.0'));
      await tester.pumpAndSettle();

      expect(find.textContaining('installed as "snap"'), findsOneWidget);
      expect(find.text('Release page'), findsOneWidget);
      expect(find.byKey(const ValueKey('update-install')), findsNothing);
    });

    testWidgets('the small-screen bar appears for an update in bar colours', (
      tester,
    ) async {
      const pink = Color(0xFFEE7392);
      const white = Color(0xFFFFFFFF);
      final rig = _rig();
      await tester.pumpWidget(
        UncontrolledProviderScope(
          container: rig.container,
          child: MaterialApp(
            theme: ThemeData.light().copyWith(
              extensions: const [
                AppBarColors(background: pink, foreground: white),
              ],
            ),
            home: const Scaffold(body: WorkspaceUpdateBar()),
          ),
        ),
      );

      expect(find.byType(UpdateButton), findsNothing);

      await tester.runAsync(_notifier(rig).checkForUpdate);
      await tester.pump();

      final bar = tester.widget<Container>(
        find
            .ancestor(
              of: find.byType(UpdateButton),
              matching: find.byType(Container),
            )
            .first,
      );
      expect((bar.decoration! as BoxDecoration).color, pink);
      final label = tester.widget<Text>(find.text('New Update v0.11.0'));
      final style = DefaultTextStyle.of(
        tester.element(find.text('New Update v0.11.0')),
      ).style.merge(label.style);
      expect(style.color, white);
    });
  });
}
