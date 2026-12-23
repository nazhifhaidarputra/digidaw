import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_riverpod/misc.dart' show Override;
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/core/input/cursor/cursor_gesture_controller.dart';
import 'package:karbeat/core/input/cursor/cursor_gesture_region.dart';

/// Offset of the region in the window, so local and global positions differ.
const _inset = Offset(100, 50);

const _target = Key('target');

/// What a region reported.
class _Log {
  final zooms = <CursorZoom>[];
  final secondaryZooms = <CursorZoom>[];
  final scrolls = <Offset>[];
  final pans = <Offset>[];

  bool get isEmpty =>
      zooms.isEmpty &&
      secondaryZooms.isEmpty &&
      scrolls.isEmpty &&
      pans.isEmpty;
}

Future<_Log> _pump(
  WidgetTester tester, {
  bool zoom = true,
  bool secondaryZoom = true,
  bool scroll = true,
  bool pan = true,
  Widget? inside,
  List<Override> overrides = const [],
}) async {
  final log = _Log();
  await tester.pumpWidget(
    ProviderScope(
      overrides: overrides,
      child: MaterialApp(
        home: Padding(
          padding: EdgeInsets.only(left: _inset.dx, top: _inset.dy),
          child: CursorGestureRegion(
            onZoom: zoom ? log.zooms.add : null,
            onSecondaryZoom: secondaryZoom ? log.secondaryZooms.add : null,
            onScroll: scroll ? log.scrolls.add : null,
            onPan: pan ? log.pans.add : null,
            child: inside ?? const SizedBox.expand(key: _target),
          ),
        ),
      ),
    ),
  );
  return log;
}

Offset _center(WidgetTester tester) => tester.getCenter(find.byKey(_target));

/// Turns a mouse wheel over the region by [delta].
Future<void> _wheel(WidgetTester tester, Offset delta) async {
  final mouse = TestPointer(1, PointerDeviceKind.mouse);
  await tester.sendEventToBinding(mouse.hover(_center(tester)));
  await tester.sendEventToBinding(mouse.scroll(delta));
  await tester.pump();
}

/// Holds [key] while [body] runs.
Future<void> _holding(
  WidgetTester tester,
  LogicalKeyboardKey key,
  Future<void> Function() body,
) async {
  await tester.sendKeyDownEvent(key);
  await body();
  await tester.sendKeyUpEvent(key);
}

/// A touchpad gesture over the region: each update gives the total pan and
/// scale since it began, as the platform reports them.
Future<void> _touchpad(
  WidgetTester tester,
  List<({Offset pan, double scale})> updates,
) async {
  final pad = TestPointer(2, PointerDeviceKind.trackpad);
  final at = _center(tester);
  await tester.sendEventToBinding(pad.panZoomStart(at));
  for (final update in updates) {
    await tester.sendEventToBinding(
      pad.panZoomUpdate(at, pan: update.pan, scale: update.scale),
    );
  }
  await tester.sendEventToBinding(pad.panZoomEnd());
  await tester.pump();
}

double _product(Iterable<CursorZoom> zooms) =>
    zooms.fold(1.0, (product, zoom) => product * zoom.scale);

/// Records the handlers it is given instead of reading any input.
class _RecordingController implements CursorGestureController {
  _RecordingController(this.name);

  final String name;
  final attached = <CursorGestureHandlers>[];

  @override
  Widget attach({
    required CursorGestureHandlers handlers,
    required Widget child,
  }) {
    attached.add(handlers);
    return KeyedSubtree(key: ValueKey(name), child: child);
  }
}

void main() {
  // The behaviour DawInputDetector and the piano roll's own wheel handling
  // had before the controller replaced them.
  group('regressions', () {
    testWidgets('routes one-finger movement to pan on both axes', (
      tester,
    ) async {
      final log = await _pump(tester);

      final gesture = await tester.startGesture(_center(tester));
      await gesture.moveBy(const Offset(-30, -45));
      await tester.pump();
      await gesture.up();

      expect(log.pans, isNotEmpty);
      expect(log.pans.any((delta) => delta.dx < 0), isTrue);
      expect(log.pans.any((delta) => delta.dy < 0), isTrue);
      expect(log.zooms, isEmpty);
    });

    testWidgets('routes two-finger movement to pinch zoom', (tester) async {
      final log = await _pump(tester);

      final center = _center(tester);
      final first = await tester.startGesture(
        center.translate(-20, 0),
        pointer: 1,
      );
      final second = await tester.startGesture(
        center.translate(20, 0),
        pointer: 2,
      );
      log.pans.clear();
      log.zooms.clear();

      await first.moveBy(const Offset(-20, 0));
      await second.moveBy(const Offset(20, 0));
      await tester.pump();
      await first.up();
      await second.up();

      expect(log.zooms, isNotEmpty);
      expect(log.zooms.every((zoom) => zoom.scale > 1), isTrue);
      expect(log.pans, isEmpty);
    });

    testWidgets('a mouse drag pans, as the pan tool expects', (tester) async {
      final log = await _pump(tester);

      final gesture = await tester.startGesture(
        _center(tester),
        kind: PointerDeviceKind.mouse,
      );
      await gesture.moveBy(const Offset(40, 0));
      await tester.pump();
      await gesture.up();

      expect(log.pans, isNotEmpty);
      expect(log.pans.fold(0.0, (sum, delta) => sum + delta.dx), 40);
    });

    testWidgets('Ctrl+wheel zooms by fixed steps around the pointer', (
      tester,
    ) async {
      final log = await _pump(tester);

      await _holding(tester, LogicalKeyboardKey.controlLeft, () async {
        await _wheel(tester, const Offset(0, 20));
        await _wheel(tester, const Offset(0, -20));
      });
      await _holding(tester, LogicalKeyboardKey.controlRight, () async {
        await _wheel(tester, const Offset(0, -120));
      });

      expect(log.zooms.map((zoom) => zoom.scale), [0.9, 1.1, 1.1]);
      final local = _center(tester) - _inset;
      expect(log.zooms.every((zoom) => zoom.focalPoint == local), isTrue);
      expect(log.secondaryZooms, isEmpty);
      expect(log.scrolls, isEmpty);
    });

    testWidgets('Alt+wheel zooms the cross axis', (tester) async {
      final log = await _pump(tester);

      await _holding(tester, LogicalKeyboardKey.altLeft, () async {
        await _wheel(tester, const Offset(0, 20));
        await _wheel(tester, const Offset(0, -20));
      });

      expect(log.secondaryZooms.map((zoom) => zoom.scale), [0.9, 1.1]);
      expect(log.secondaryZooms.first.focalPoint, _center(tester) - _inset);
      expect(log.zooms, isEmpty);
      expect(log.scrolls, isEmpty);
    });

    testWidgets('Ctrl+Alt+wheel falls to the cross axis without a zoom', (
      tester,
    ) async {
      final log = await _pump(tester, zoom: false);

      await _holding(tester, LogicalKeyboardKey.controlLeft, () async {
        await _holding(tester, LogicalKeyboardKey.altLeft, () async {
          await _wheel(tester, const Offset(0, 20));
        });
      });

      expect(log.secondaryZooms.map((zoom) => zoom.scale), [0.9]);
    });

    testWidgets('a modifier the surface does not take neither zooms nor '
        'scrolls', (tester) async {
      final log = await _pump(tester, zoom: false, secondaryZoom: false);

      await _holding(tester, LogicalKeyboardKey.controlLeft, () async {
        await _wheel(tester, const Offset(0, 20));
      });
      await _holding(tester, LogicalKeyboardKey.altLeft, () async {
        await _wheel(tester, const Offset(0, 20));
      });

      expect(log.isEmpty, isTrue);
    });

    testWidgets('the plain wheel scrolls both axes', (tester) async {
      final log = await _pump(tester);

      await _wheel(tester, const Offset(0, 30));
      await _wheel(tester, const Offset(12, -7));

      expect(log.scrolls, [const Offset(0, 30), const Offset(12, -7)]);
      expect(log.zooms, isEmpty);
    });

    testWidgets('Shift turns a vertical wheel sideways', (tester) async {
      final log = await _pump(tester);

      await _holding(tester, LogicalKeyboardKey.shiftLeft, () async {
        await _wheel(tester, const Offset(0, 30));
        await _wheel(tester, const Offset(15, 30));
      });

      expect(log.scrolls, [const Offset(30, 0), const Offset(15, 0)]);
    });

    testWidgets('an inner surface that takes the wheel first wins it', (
      tester,
    ) async {
      var innerScrolls = 0;
      final log = await _pump(
        tester,
        inside: Listener(
          behavior: HitTestBehavior.opaque,
          onPointerSignal: (event) => GestureBinding
              .instance
              .pointerSignalResolver
              .register(event, (_) => innerScrolls++),
          child: const SizedBox.expand(key: _target),
        ),
      );

      await _wheel(tester, const Offset(0, 30));

      expect(innerScrolls, 1);
      expect(log.scrolls, isEmpty);
    });

    testWidgets('a region without zoom or pan adds no gesture recognizer', (
      tester,
    ) async {
      await _pump(tester, zoom: false, pan: false);

      expect(
        find.descendant(
          of: find.byType(CursorGestureRegion),
          matching: find.byType(GestureDetector),
        ),
        findsNothing,
      );
    });

    testWidgets('taps still reach the widgets inside', (tester) async {
      var taps = 0;
      await _pump(
        tester,
        inside: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: () => taps++,
          child: const SizedBox.expand(key: _target),
        ),
      );

      await tester.tap(find.byKey(_target));

      expect(taps, 1);
    });
  });

  group('touchpad', () {
    testWidgets('a pinch zooms around the fingers', (tester) async {
      final log = await _pump(tester);

      await _touchpad(tester, [
        (pan: Offset.zero, scale: 1.2),
        (pan: Offset.zero, scale: 1.5),
        (pan: Offset.zero, scale: 1.5),
        (pan: Offset.zero, scale: 1.25),
      ]);

      expect(log.zooms, hasLength(3));
      expect(_product(log.zooms), closeTo(1.25, 1e-9));
      expect(log.zooms.first.focalPoint, _center(tester) - _inset);
      expect(log.pans, isEmpty);
      expect(log.scrolls, isEmpty);
    });

    testWidgets('each pinch starts from its own scale', (tester) async {
      final log = await _pump(tester);

      await _touchpad(tester, [(pan: Offset.zero, scale: 2)]);
      await _touchpad(tester, [(pan: Offset.zero, scale: 0.5)]);

      expect(log.zooms.map((zoom) => zoom.scale), [2, 0.5]);
    });

    testWidgets('fingers drifting while pinching do not scroll', (
      tester,
    ) async {
      final log = await _pump(tester);

      await _touchpad(tester, [(pan: const Offset(3, 4), scale: 1.1)]);

      expect(log.zooms, hasLength(1));
      expect(log.scrolls, isEmpty);
    });

    testWidgets('a two-finger scroll scrolls, never pans', (tester) async {
      final log = await _pump(tester);

      await _touchpad(tester, [
        (pan: const Offset(0, -10), scale: 1),
        (pan: const Offset(5, -30), scale: 1),
      ]);

      // Fingers moving up scroll the view down.
      expect(log.scrolls, [const Offset(0, 10), const Offset(-5, 20)]);
      expect(log.pans, isEmpty);
      expect(log.zooms, isEmpty);
    });

    testWidgets('Ctrl+two-finger scroll zooms like the wheel', (tester) async {
      final log = await _pump(tester);

      await _holding(tester, LogicalKeyboardKey.controlLeft, () async {
        // 40 pixels up is one zoom step in, then 40 down one step out.
        await _touchpad(tester, [
          (pan: const Offset(0, 40), scale: 1),
          (pan: Offset.zero, scale: 1),
        ]);
      });

      expect(log.zooms.map((zoom) => zoom.scale).toList(), [
        closeTo(1.1, 1e-9),
        closeTo(1 / 1.1, 1e-9),
      ]);
      expect(log.scrolls, isEmpty);
    });

    testWidgets('Alt makes a pinch and a scroll zoom the cross axis', (
      tester,
    ) async {
      final log = await _pump(tester);

      await _holding(tester, LogicalKeyboardKey.altLeft, () async {
        await _touchpad(tester, [(pan: Offset.zero, scale: 1.5)]);
        await _touchpad(tester, [(pan: const Offset(0, 40), scale: 1)]);
      });

      expect(log.secondaryZooms.map((zoom) => zoom.scale).toList(), [
        1.5,
        closeTo(1.1, 1e-9),
      ]);
      expect(log.zooms, isEmpty);
    });

    testWidgets('a surface that only zooms leaves scrolls alone', (
      tester,
    ) async {
      final log = await _pump(
        tester,
        secondaryZoom: false,
        scroll: false,
        pan: false,
      );

      await _touchpad(tester, [(pan: const Offset(0, 30), scale: 1)]);
      await _touchpad(tester, [(pan: Offset.zero, scale: 2)]);

      expect(log.scrolls, isEmpty);
      expect(log.zooms.map((zoom) => zoom.scale), [2]);
    });
  });

  group('touchscreen', () {
    testWidgets('a pinch reports each change, not the running total', (
      tester,
    ) async {
      final log = await _pump(tester);
      final center = _center(tester);
      final first = await tester.startGesture(
        center.translate(-20, 0),
        pointer: 1,
      );
      final second = await tester.startGesture(
        center.translate(20, 0),
        pointer: 2,
      );

      // The fingers go from 40 to 80 pixels apart, a zoom of two in all.
      for (var step = 0; step < 4; step++) {
        await first.moveBy(const Offset(-5, 0));
        await second.moveBy(const Offset(5, 0));
        await tester.pump();
      }
      await first.up();
      await second.up();

      expect(log.zooms.length, greaterThan(1));
      expect(_product(log.zooms), closeTo(2, 1e-6));
      expect(log.zooms.last.focalPoint.dx, closeTo((center - _inset).dx, 1e-6));
    });
  });

  testWidgets('a scale signal zooms', (tester) async {
    final log = await _pump(tester);
    final mouse = TestPointer(1, PointerDeviceKind.mouse);
    await tester.sendEventToBinding(mouse.hover(_center(tester)));

    await tester.sendEventToBinding(mouse.scale(1.25));

    expect(log.zooms.map((zoom) => zoom.scale), [1.25]);
  });

  group('controller injection', () {
    testWidgets('the region uses the controller the app provides', (
      tester,
    ) async {
      final custom = _RecordingController('custom');
      final log = await _pump(
        tester,
        pan: false,
        overrides: [cursorGestureControllerProvider.overrideWithValue(custom)],
      );

      expect(find.byKey(const ValueKey('custom')), findsOneWidget);
      final handlers = custom.attached.last;
      expect(handlers.onPan, isNull);
      handlers.onZoom?.call((scale: 3, focalPoint: Offset.zero));
      handlers.onScroll?.call(const Offset(1, 2));
      expect(log.zooms.single.scale, 3);
      expect(log.scrolls.single, const Offset(1, 2));

      // The standard adapters are not installed.
      await _wheel(tester, const Offset(0, 30));
      expect(log.scrolls, hasLength(1));
    });

    testWidgets('a region with no handlers does not ask the controller', (
      tester,
    ) async {
      final custom = _RecordingController('custom');
      await _pump(
        tester,
        zoom: false,
        secondaryZoom: false,
        scroll: false,
        pan: false,
        overrides: [cursorGestureControllerProvider.overrideWithValue(custom)],
      );

      expect(custom.attached, isEmpty);
    });

    testWidgets('a composite wraps in order, the first outermost', (
      tester,
    ) async {
      final outer = _RecordingController('outer');
      final inner = _RecordingController('inner');
      await _pump(
        tester,
        overrides: [
          cursorGestureControllerProvider.overrideWithValue(
            CompositeCursorGestureController([outer, inner]),
          ),
        ],
      );

      expect(
        find.descendant(
          of: find.byKey(const ValueKey('outer')),
          matching: find.byKey(const ValueKey('inner')),
        ),
        findsOneWidget,
      );
      expect(outer.attached.single, same(inner.attached.single));
    });
  });
}
