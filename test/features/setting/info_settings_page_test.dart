import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_riverpod/misc.dart' show Override;
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/models/app_distribution.dart';
import 'package:karbeat/features/setting/services/app_info_service.dart';
import 'package:karbeat/features/setting/services/cache_service.dart';
import 'package:karbeat/features/setting/view/info_settings_page.dart';
import 'package:karbeat/src/rust/api/cache.dart';

class _FakeCacheService extends CacheService {
  _FakeCacheService(this.current);

  UiCacheUsage current;
  int clearCount = 0;

  @override
  Future<Result<UiCacheUsage>> usage() async => Result.ok(current);

  @override
  Future<Result<UiCacheUsage>> clear() async {
    clearCount++;
    return Result.ok(
      current = UiCacheUsage(
        totalBytes: current.totalBytes - current.clearableBytes,
        clearableBytes: 0,
      ),
    );
  }
}

Override _cache([_FakeCacheService? service]) =>
    cacheServiceProvider.overrideWithValue(
      service ??
          _FakeCacheService(
            const UiCacheUsage(totalBytes: 0, clearableBytes: 0),
          ),
    );

void main() {
  testWidgets('shows the cache size and clears it after confirming', (
    tester,
  ) async {
    final service = _FakeCacheService(
      const UiCacheUsage(
        totalBytes: 600 * 1024 * 1024,
        clearableBytes: 500 * 1024 * 1024,
      ),
    );
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          _cache(service),
          appVersionProvider.overrideWith((ref) async => '1.2.3'),
        ],
        child: MaterialApp(
          theme: ThemeData.dark(),
          home: const Scaffold(body: InfoSettingsPage()),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.text('600 MB'), findsOneWidget);
    expect(find.text('500 MB'), findsOneWidget);

    final clear = find.byKey(const ValueKey('clear-cache'));
    await tester.ensureVisible(clear);
    await tester.tap(clear);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Cancel'));
    await tester.pumpAndSettle();
    expect(service.clearCount, 0);

    await tester.tap(clear);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('confirm-clear-cache')));
    await tester.pumpAndSettle();
    expect(service.clearCount, 1);
    expect(find.text('100 MB'), findsOneWidget);
    expect(find.text('0 B'), findsOneWidget);
    // Nothing is left to clear.
    expect(tester.widget<ButtonStyleButton>(clear).enabled, isFalse);
  });

  testWidgets('shows injected package metadata and support information', (
    tester,
  ) async {
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          _cache(),
          appVersionProvider.overrideWith((ref) async => '1.2.3'),
        ],
        child: MaterialApp(
          theme: ThemeData.dark(),
          home: const Scaffold(body: InfoSettingsPage()),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('1.2.3'), findsOneWidget);
    expect(find.text(InfoSettingsPage.supportUrl), findsOneWidget);
    expect(find.byTooltip('Copy bug report URL'), findsOneWidget);
    expect(find.text('View licenses'), findsNothing);
  });

  testWidgets('offers retry when package metadata fails', (tester) async {
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          _cache(),
          appVersionProvider.overrideWith(
            (ref) => Future.error(Exception('metadata unavailable')),
          ),
        ],
        child: MaterialApp(
          theme: ThemeData.dark(),
          home: const Scaffold(body: InfoSettingsPage()),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Version information is unavailable.'), findsOneWidget);
    expect(find.text('Retry'), findsOneWidget);
  });

  test('package markers name their distribution', () {
    expect(AppDistribution.fromMarker('rpm\n'), AppDistribution.rpm);
    expect(AppDistribution.fromMarker('deb'), AppDistribution.debian);
    expect(AppDistribution.fromMarker('AppImage'), AppDistribution.appImage);
    expect(
      AppDistribution.fromMarker('windows-installer'),
      AppDistribution.windowsInstaller,
    );
    expect(AppDistribution.fromMarker('choco'), AppDistribution.chocolatey);
    expect(AppDistribution.fromMarker('nix'), isNull);
  });

  for (final (distribution, label) in [
    ((kind: AppDistribution.rpm, marker: 'rpm'), 'RPM package'),
    ((kind: AppDistribution.source, marker: 'source'), 'Built from source'),
    // A package newer than this version is named as its marker says.
    ((kind: null, marker: 'nix'), 'nix'),
  ]) {
    testWidgets('shows the distribution ${distribution.marker}', (
      tester,
    ) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            _cache(),
            appVersionProvider.overrideWith((ref) async => '1.2.3'),
            appDistributionProvider.overrideWith((ref) async => distribution),
          ],
          child: MaterialApp(
            theme: ThemeData.dark(),
            home: const Scaffold(body: InfoSettingsPage()),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Package'), findsOneWidget);
      expect(find.text(label), findsOneWidget);
    });
  }
}
