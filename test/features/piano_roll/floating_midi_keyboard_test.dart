import 'dart:async';

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/workspace_state.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/popup_select.dart';
import 'package:karbeat/features/piano_roll/services/midi_keyboard_service.dart';
import 'package:karbeat/features/piano_roll/view/floating_midi_keyboard.dart';
import 'package:karbeat/features/piano_roll/view/midi_keyboard_expression.dart';
import 'package:karbeat/src/rust/api/pattern.dart';

class _LoadingProjectNotifier extends ProjectNotifier {
  @override
  Future<ApplicationDataStore> build() =>
      Completer<ApplicationDataStore>().future;
}

/// Writes down what the keyboard plays.
class _Keyboard implements MidiKeyboardService {
  final played = <String>[];

  Result<void> _add(String event) {
    played.add(event);
    return Result.ok(null);
  }

  /// What was played since the last call.
  List<String> take() {
    final events = [...played];
    played.clear();
    return events;
  }

  static String _on(int? generatorId) =>
      generatorId == null ? '' : ' synth $generatorId';

  @override
  Result<void> noteOn(int key, {required int velocity, int? generatorId}) =>
      _add('on $key $velocity${_on(generatorId)}');

  @override
  Result<void> noteOff(int key) => _add('off $key');

  @override
  Result<void> control(
    UiControllerTarget target,
    double value, {
    int? generatorId,
  }) {
    final name = switch (target) {
      UiControllerTarget_PitchBend() => 'bend',
      UiControllerTarget_Control(:final number) => 'cc$number',
    };
    return _add('$name ${value.toStringAsFixed(2)}${_on(generatorId)}');
  }

  @override
  Result<void> releaseAll() => _add('release');

  @override
  double neutralOf(UiControllerTarget target) => switch (target) {
    UiControllerTarget_PitchBend() => 0.5,
    UiControllerTarget_Control(number: 11) => 1,
    _ => 0,
  };

  @override
  dynamic noSuchMethod(Invocation invocation) => super.noSuchMethod(invocation);
}

void main() {
  late _Keyboard keyboard;
  late ProviderContainer container;

  setUp(() => keyboard = _Keyboard());

  Future<void> show(WidgetTester tester) async {
    container = ProviderContainer(
      overrides: [
        projectProvider.overrideWith(_LoadingProjectNotifier.new),
        midiKeyboardServiceProvider.overrideWithValue(keyboard),
      ],
    );
    addTearDown(container.dispose);
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const MaterialApp(
          home: Scaffold(
            body: Stack(
              children: [
                Focus(autofocus: true, child: SizedBox.expand()),
                FloatingMidiKeyboard(),
              ],
            ),
          ),
        ),
      ),
    );
    await tester.pump();
  }

  testWidgets('reclaims focus and maps computer keys to visible notes', (
    tester,
  ) async {
    await show(tester);

    final handled = await tester.sendKeyDownEvent(
      LogicalKeyboardKey.keyQ,
      physicalKey: PhysicalKeyboardKey.keyQ,
    );
    await tester.pump();

    expect(handled, isTrue);
    expect(tester.widget<Text>(find.text('C4')).style?.color, Colors.black);
    expect(keyboard.take(), ['on 60 100']);

    await tester.sendKeyDownEvent(
      LogicalKeyboardKey.comma,
      physicalKey: PhysicalKeyboardKey.comma,
    );
    await tester.sendKeyUpEvent(
      LogicalKeyboardKey.keyQ,
      physicalKey: PhysicalKeyboardKey.keyQ,
    );
    await tester.pump();

    expect(tester.widget<Text>(find.text('C4')).style?.color, Colors.black);
    expect(keyboard.take(), isEmpty);

    await tester.sendKeyUpEvent(
      LogicalKeyboardKey.comma,
      physicalKey: PhysicalKeyboardKey.comma,
    );
    await tester.pump();

    expect(
      tester.widget<Text>(find.text('C4')).style?.color,
      Colors.grey.shade600,
    );
    expect(keyboard.take(), ['off 60']);
  });

  testWidgets('the pedal is down while its button is latched or Tab is held', (
    tester,
  ) async {
    await show(tester);
    await tester.sendKeyDownEvent(LogicalKeyboardKey.tab);
    await tester.sendKeyRepeatEvent(LogicalKeyboardKey.tab);
    expect(keyboard.take(), ['cc64 1.00']);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.tab);
    expect(keyboard.take(), ['cc64 0.00']);

    await tester.tap(find.byType(SustainPedalButton));
    await tester.pump();
    expect(keyboard.take(), ['cc64 1.00']);
    // The latched pedal stays down whatever Tab does.
    await tester.sendKeyEvent(LogicalKeyboardKey.tab);
    expect(keyboard.take(), isEmpty);
    await tester.tap(find.byType(SustainPedalButton));
    expect(keyboard.take(), ['cc64 0.00']);
  });

  testWidgets('the pitch wheel springs back and the mod wheel stays', (
    tester,
  ) async {
    await show(tester);
    final wheels = find.byType(MidiWheel);

    await tester.drag(wheels.first, const Offset(0, -200));
    await tester.pump();
    var played = keyboard.take();
    expect(played, contains('bend 1.00'));
    expect(played.last, 'bend 0.50');

    await tester.drag(wheels.last, const Offset(0, -200));
    await tester.pump();
    played = keyboard.take();
    expect(played.last, 'cc1 1.00');
    // Past the double tap that resets a wheel.
    await tester.pump(kDoubleTapTimeout);
  });

  testWidgets('plays with the chosen velocity and controller', (tester) async {
    await show(tester);
    container.read(workspaceStateProvider.notifier)
      ..setMidiKeyboardVelocity(40)
      ..setMidiKeyboardKnob(const UiControllerTarget.control(number: 74));
    await tester.pump();

    await tester.tap(find.text('C4'));
    expect(keyboard.take(), ['on 60 40', 'off 60']);

    await tester.dragFrom(
      tester.getTopLeft(find.byKey(const ValueKey('midi-keyboard-knob'))) +
          const Offset(15, 17),
      const Offset(0, -60),
    );
    expect(keyboard.take().last, startsWith('cc74 0.'));
    await tester.pump(kDoubleTapTimeout);
  });

  testWidgets('every control sits in one row, up to three octaves of keys', (
    tester,
  ) async {
    await show(tester);
    container.read(workspaceStateProvider.notifier).setMidiKeyboardRange(36);
    await tester.pump();
    expect(tester.takeException(), isNull);
    // C3 up to B5.
    expect(find.text('C5'), findsOneWidget);
    final centers = [
      for (final control in [
        find.byKey(const ValueKey('midi-keyboard-velocity')),
        find.byType(SustainPedalButton),
        find.byKey(const ValueKey('midi-keyboard-knob')),
        find.byWidgetPredicate((widget) => widget is PopupSelect<int?>).last,
      ])
        tester.getCenter(control),
    ];
    for (final (index, center) in centers.indexed.skip(1)) {
      expect(center.dy, moreOrLessEquals(centers.first.dy, epsilon: 1));
      expect(center.dx, greaterThan(centers[index - 1].dx));
    }
  });

  testWidgets('dragging the corner resizes the panel in proportion', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(1800, 900);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await show(tester);
    final keys = find.byType(MidiWheel).first;
    Size panel() => tester.getSize(
      find.ancestor(of: keys, matching: find.byType(FittedBox)),
    );
    final before = panel();

    Future<void> drag(Offset offset) async {
      final gesture = await tester.startGesture(
        tester.getCenter(find.byType(PanelResizeGrip)),
      );
      for (var step = 0; step < 10; step++) {
        await gesture.moveBy(offset / 10);
        await tester.pump();
      }
      await gesture.up();
      await tester.pump();
    }

    double ratio(Size size) => size.width / size.height;
    await drag(const Offset(300, 80));
    expect(panel().width, greaterThan(before.width + 150));
    expect(ratio(panel()), moreOrLessEquals(ratio(before), epsilon: 0.01));
    // Keys still play where they are drawn.
    await tester.tap(find.text('C4'));
    expect(keyboard.take(), ['on 60 100', 'off 60']);

    await drag(const Offset(-2000, -900));
    expect(
      panel().width,
      before.width * FloatingMidiKeyboardFieldState.minScale,
    );
    expect(ratio(panel()), moreOrLessEquals(ratio(before), epsilon: 0.01));
  });

  testWidgets('losing focus lets go of the keys, closing of everything', (
    tester,
  ) async {
    await show(tester);
    await tester.sendKeyDownEvent(
      LogicalKeyboardKey.keyQ,
      physicalKey: PhysicalKeyboardKey.keyQ,
    );
    await tester.sendKeyDownEvent(LogicalKeyboardKey.tab);
    keyboard.take();
    FocusManager.instance.primaryFocus!.unfocus();
    await tester.pump();
    expect(keyboard.take(), ['off 60', 'cc64 0.00']);

    await tester.pumpWidget(const SizedBox());
    expect(keyboard.take(), ['release']);
    await tester.sendKeyUpEvent(
      LogicalKeyboardKey.keyQ,
      physicalKey: PhysicalKeyboardKey.keyQ,
    );
    await tester.sendKeyUpEvent(LogicalKeyboardKey.tab);
  });
}
