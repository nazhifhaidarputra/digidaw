import 'dart:async';

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/automation_provider.dart';
import 'package:karbeat/app/providers/transport_state.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/workspace/view/control_panel.dart';
import 'package:karbeat/src/rust/api/automation.dart';
import 'package:karbeat/src/rust/api/project.dart';

/// Records tempo writes. Each write stays pending until [finishWrite].
class _TransportNotifier extends TransportNotifier {
  _TransportNotifier({this.playingBpm});

  /// Tempo the engine reports playing.
  final double? playingBpm;

  final List<double> writes = [];
  Completer<void>? _pending;

  @override
  Future<TransportStateData> build() async => TransportStateData(
    state: const UiTransportState(bpm: 120, timeSignature: (4, 4)),
    sampleRate: 48000,
    playingBpm: playingBpm,
  );

  @override
  Future<Result<void>> setBpm(double value) async {
    writes.add(value);
    final pending = _pending = Completer<void>();
    await pending.future;
    state = AsyncData(
      state.requireValue.copyWith(
        state: state.requireValue.state!.copyWith(bpm: value),
      ),
    );
    return Result.ok(null);
  }

  void finishWrite() => _pending?.complete();
}

/// Records the tempo automation the control asks for.
class _AutomationNotifier extends AutomationNotifier {
  final List<double> added = [];
  final List<AutomationTargetDto> removed = [];

  @override
  Future<AsyncValue<void>> handleAddTempoAutomation(double bpm) async {
    added.add(bpm);
    return const AsyncData(null);
  }

  @override
  Future<void> handleRemoveAutomationForTarget({
    required AutomationTargetDto target,
  }) async {
    removed.add(target);
  }
}

void main() {
  late _TransportNotifier transport;
  late _AutomationNotifier automation;

  Future<void> pumpControl(
    WidgetTester tester, {
    bool tempoAutomated = false,
    bool hasTempoLane = false,
    double? playingBpm,
  }) async {
    transport = _TransportNotifier(playingBpm: playingBpm);
    automation = _AutomationNotifier();
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          transportProvider.overrideWith(() => transport),
          automationProvider.overrideWith(() => automation),
          tempoAutomatedProvider.overrideWithValue(tempoAutomated),
          hasTempoAutomationLaneProvider.overrideWithValue(hasTempoLane),
        ],
        child: const MaterialApp(
          home: Scaffold(
            body: Center(
              child: SizedBox(width: 80, height: 80, child: BpmControl()),
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  testWidgets('a drag previews the tempo and sends it once on release', (
    tester,
  ) async {
    await pumpControl(tester);
    final gesture = await tester.startGesture(
      tester.getCenter(find.byType(BpmControl)),
    );
    for (var i = 0; i < 5; i++) {
      await gesture.moveBy(const Offset(0, -10));
      await tester.pump();
    }

    // 50 px up at 0.5 BPM per pixel, after the drag slop.
    expect(transport.writes, isEmpty);
    final preview = double.parse(
      tester.widget<Text>(find.textContaining('.').last).data!,
    );
    expect(preview, greaterThan(120));

    await gesture.up();
    await tester.pump();
    expect(transport.writes, [preview]);
    // The released tempo stays shown while it is being stored.
    expect(find.text(preview.toStringAsFixed(1)), findsOneWidget);

    transport.finishWrite();
    await tester.pumpAndSettle();
    expect(find.text(preview.toStringAsFixed(1)), findsOneWidget);
  });

  testWidgets('a new drag waits until the last tempo is stored', (
    tester,
  ) async {
    await pumpControl(tester);
    final center = tester.getCenter(find.byType(BpmControl));
    await tester.dragFrom(center, const Offset(0, -40));
    await tester.pump();
    expect(transport.writes, hasLength(1));

    // Still storing the first tempo: this drag is ignored.
    await tester.dragFrom(center, const Offset(0, -40));
    await tester.pump();
    expect(transport.writes, hasLength(1));

    transport.finishWrite();
    await tester.pumpAndSettle();
  });

  Future<void> openContextMenu(WidgetTester tester) async {
    final gesture = await tester.createGesture(
      kind: PointerDeviceKind.mouse,
      buttons: kSecondaryMouseButton,
    );
    await gesture.down(tester.getCenter(find.byType(BpmControl)));
    await gesture.up();
    await tester.pumpAndSettle();
  }

  testWidgets('the menu automates the tempo from the project tempo', (
    tester,
  ) async {
    await pumpControl(tester);
    await openContextMenu(tester);
    expect(find.text(tr('common-automation-remove')), findsNothing);

    await tester.tap(find.text(tr('common-automation-create')));
    await tester.pumpAndSettle();
    expect(automation.added, [120.0]);
    expect(automation.removed, isEmpty);
  });

  testWidgets('with a tempo lane the menu removes it instead', (tester) async {
    await pumpControl(
      tester,
      tempoAutomated: true,
      hasTempoLane: true,
      playingBpm: 90,
    );
    await openContextMenu(tester);
    expect(find.text(tr('common-automation-create')), findsNothing);

    await tester.tap(find.text(tr('common-automation-remove')));
    await tester.pumpAndSettle();
    expect(automation.removed, [tempoAutomationTarget]);
    expect(automation.added, isEmpty);
  });

  testWidgets('a disabled tempo lane can still be removed, not added twice', (
    tester,
  ) async {
    await pumpControl(tester, hasTempoLane: true, playingBpm: 120);
    await openContextMenu(tester);
    expect(find.text(tr('common-automation-create')), findsNothing);
    expect(find.text(tr('common-automation-remove')), findsOneWidget);
  });

  testWidgets('automated tempo shows the tempo playing now', (tester) async {
    await pumpControl(
      tester,
      tempoAutomated: true,
      hasTempoLane: true,
      playingBpm: 87.5,
    );
    expect(find.text('87.5'), findsOneWidget);
    expect(find.text('120.0'), findsNothing);
    expect(
      find.byWidgetPredicate(
        (widget) =>
            widget is Tooltip &&
            widget.message == tr('workspace-tempo-automated-hint'),
      ),
      findsOneWidget,
    );
  });

  testWidgets('without automation the project tempo shows, not a stale one', (
    tester,
  ) async {
    // A disabled lane leaves the project tempo playing.
    await pumpControl(tester, hasTempoLane: true, playingBpm: 87.5);
    expect(find.text('120.0'), findsOneWidget);
    expect(find.text('87.5'), findsNothing);
    expect(find.byType(Tooltip), findsNothing);
  });

  testWidgets(
    'automated tempo without a reported tempo shows the project one',
    (tester) async {
      await pumpControl(tester, tempoAutomated: true, hasTempoLane: true);
      expect(find.text('120.0'), findsOneWidget);
    },
  );

  testWidgets('a drag while automated previews and sets the project tempo', (
    tester,
  ) async {
    await pumpControl(
      tester,
      tempoAutomated: true,
      hasTempoLane: true,
      playingBpm: 60,
    );
    final gesture = await tester.startGesture(
      tester.getCenter(find.byType(BpmControl)),
    );
    for (var i = 0; i < 5; i++) {
      await gesture.moveBy(const Offset(0, -10));
      await tester.pump();
    }
    // The drag starts from the project tempo, not the playing one.
    final preview = double.parse(
      tester.widget<Text>(find.textContaining('.').last).data!,
    );
    expect(preview, greaterThan(120));

    await gesture.up();
    await tester.pump();
    expect(transport.writes, [preview]);
    transport.finishWrite();
    await tester.pumpAndSettle();
    // Once stored, the tempo automation plays again.
    expect(find.text('60.0'), findsOneWidget);
  });
}
