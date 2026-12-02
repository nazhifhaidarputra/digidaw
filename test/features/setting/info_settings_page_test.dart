import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/setting/models/app_distribution.dart';
import 'package:karbeat/features/setting/services/app_info_service.dart';
import 'package:karbeat/features/setting/view/info_settings_page.dart';

void main() {
  testWidgets('shows injected package metadata and support information', (
    tester,
  ) async {
    await tester.pumpWidget(
      ProviderScope(
        overrides: [appVersionProvider.overrideWith((ref) async => '1.2.3')],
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
