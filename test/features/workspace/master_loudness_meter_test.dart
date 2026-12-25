import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/background_jobs_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/transport_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/track/view/performance_monitor.dart';
import 'package:karbeat/features/workspace/view/master_loudness_meter.dart';
import 'package:karbeat/features/workspace/view/master_scope.dart';
import 'package:karbeat/features/workspace/view/workspace_info_bar.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/frb_generated.dart';
import 'package:mocktail/mocktail.dart';

class _MockDawContext extends Mock implements DawContext {}

class _MockRustLibApi extends Mock implements RustLibApi {}

class _ProjectNotifier extends ProjectNotifier {
  final DawContext context = _MockDawContext();

  @override
  DawContext get dawContext => context;

  @override
  Future<ApplicationDataStore> build() =>
      Completer<ApplicationDataStore>().future;
}

class _TransportNotifier extends TransportNotifier {
  @override
  Future<TransportStateData> build() async => const TransportStateData();
}

class _BackgroundJobsNotifier extends BackgroundJobsNotifier {
  @override
  BackgroundJobsState build() => const BackgroundJobsState();
}

void main() {
  final api = _MockRustLibApi();
  MasterLoudnessDto? reading;

  setUpAll(() {
    registerFallbackValue(_MockDawContext());
    RustLib.initMock(api: api);
  });

  setUp(() {
    reset(api);
    reading = null;
    when(
      () => api.crateApiMixerGetMasterLoudnessSync(ctx: any(named: 'ctx')),
    ).thenAnswer((_) => reading);
    when(
      () => api.crateApiMixerSetMasterLoudnessSubs(
        ctx: any(named: 'ctx'),
        active: any(named: 'active'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiMixerResetMasterLoudness(ctx: any(named: 'ctx')),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiMixerSetMasterScopeSubs(
        ctx: any(named: 'ctx'),
        active: any(named: 'active'),
      ),
    ).thenAnswer((_) async {});
    when(
      () => api.crateApiMonitorStartPerformanceMonitor(),
    ).thenAnswer((_) => const Stream.empty());
  });

  Future<void> pumpBar(WidgetTester tester, double height) async {
    tester.view.physicalSize = const Size(1200, 400);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          projectProvider.overrideWith(_ProjectNotifier.new),
          transportProvider.overrideWith(_TransportNotifier.new),
          backgroundJobsProvider.overrideWith(_BackgroundJobsNotifier.new),
        ],
        child: MaterialApp(
          home: Align(
            alignment: Alignment.topCenter,
            child: SizedBox(
              height: height,
              child: const Material(child: WorkspaceInfoBar()),
            ),
          ),
        ),
      ),
    );
    await tester.pump(const Duration(milliseconds: 40));
  }

  testWidgets('the meter sits directly left of the performance monitor', (
    tester,
  ) async {
    reading = const MasterLoudnessDto(
      momentary: -12.04,
      shortTerm: -14.23,
      integrated: -16.5,
      peakLeft: 0.5,
      peakRight: 0.25,
      maxPeak: 0.5,
    );
    await pumpBar(tester, kWorkspaceInfoBarHeight);
    expect(tester.takeException(), isNull);

    final meter = tester.getRect(find.byType(MasterLoudnessMeter));
    final monitor = tester.getRect(find.byType(DawPerformanceMonitor));
    expect(monitor.left - meter.right, 8);
    expect(
      tester.getRect(find.byType(MasterScope)).right,
      lessThan(meter.left),
    );

    // The lowest bar has room for one row.
    expect(find.text('S: -14.2 LUFS'), findsOneWidget);
    expect(
      find.text('${tr('workspace-loudness-peak')}: -6.0 dB'),
      findsOneWidget,
    );
    expect(find.text('I: -16.5 LUFS'), findsNothing);
  });

  testWidgets('a taller bar shows every loudness value, and clipping in red', (
    tester,
  ) async {
    await pumpBar(tester, 80);
    expect(tester.takeException(), isNull);
    for (final name in ['M', 'S', 'I']) {
      expect(find.text('$name: -∞ LUFS'), findsOneWidget);
    }

    reading = const MasterLoudnessDto(
      momentary: -6,
      shortTerm: -7,
      integrated: -8,
      peakLeft: 1.5,
      peakRight: 1,
      maxPeak: 1.5,
    );
    await tester.pump(const Duration(milliseconds: 40));
    expect(find.text('I: -8.0 LUFS'), findsOneWidget);
    final peak = find.text('${tr('workspace-loudness-peak')}: 3.5 dB');
    final colors = Theme.of(tester.element(peak)).colorScheme;
    expect(tester.widget<Text>(peak).style?.color, colors.error);
  });

  testWidgets('the engine measures while the meter is shown, and a click '
      'starts over', (tester) async {
    await pumpBar(tester, 80);
    verify(
      () => api.crateApiMixerSetMasterLoudnessSubs(
        ctx: any(named: 'ctx'),
        active: true,
      ),
    ).called(1);

    await tester.tap(find.byType(MasterLoudnessMeter));
    verify(
      () => api.crateApiMixerResetMasterLoudness(ctx: any(named: 'ctx')),
    ).called(1);

    await tester.pumpWidget(const SizedBox());
    verify(
      () => api.crateApiMixerSetMasterLoudnessSubs(
        ctx: any(named: 'ctx'),
        active: false,
      ),
    ).called(1);
  });
}
