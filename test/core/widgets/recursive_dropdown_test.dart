import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';
import 'package:karbeat/core/widgets/shortcut_focus_anchor.dart';

/// A dropdown on a page of the workspace, whose shortcuts take back the focus.
Widget _workspace(
  ValueChanged<String> onPick, {
  Alignment alignment = Alignment.topLeft,
  bool opensOnHover = false,
}) {
  DropdownItem item(String label) =>
      DropdownItem(label: label, onSelected: () => onPick(label));

  return ProviderScope(
    child: MaterialApp(
      home: ShortcutFocusAnchor(
        child: Navigator(
          onGenerateRoute: (_) => MaterialPageRoute<void>(
            builder: (_) => Scaffold(
              body: Align(
                alignment: alignment,
                child: RecursiveDropdown(
                  opensOnHover: opensOnHover,
                  entries: (_) => [
                    for (final category in ['Bass', 'Lead', 'Pad'])
                      DropdownSubmenu(
                        label: category,
                        entries: (_) => [
                          for (var number = 1; number <= 4; number++)
                            item('$category $number'),
                          DropdownSubmenu(
                            label: 'More $category',
                            entries: (_) => [item('Deep $category')],
                          ),
                        ],
                      ),
                    const DropdownDivider(),
                    item('None'),
                  ],
                  builder: (_, toggle) => TextButton(
                    onPressed: toggle,
                    child: const Text('Presets'),
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    ),
  );
}

void main() {
  final picked = <String>[];
  late TestGesture mouse;

  setUp(picked.clear);

  Future<void> open(
    WidgetTester tester, {
    Alignment alignment = Alignment.topLeft,
  }) async {
    await tester.pumpWidget(_workspace(picked.add, alignment: alignment));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Presets'));
    await tester.pumpAndSettle();
    mouse = await tester.createGesture(kind: PointerDeviceKind.mouse);
    addTearDown(mouse.removePointer);
    await mouse.addPointer(location: const Offset(400, 590));
  }

  Future<void> pointAt(WidgetTester tester, String label) async {
    await mouse.moveTo(tester.getCenter(find.text(label)));
    await tester.pumpAndSettle();
  }

  testWidgets('a submenu stays open and its row can be chosen', (tester) async {
    await open(tester);
    await pointAt(tester, 'Bass');
    await tester.pump(const Duration(seconds: 2));
    expect(find.text('Bass 4'), findsOneWidget);

    await pointAt(tester, 'Bass 4');
    await tester.pump(const Duration(seconds: 2));
    await mouse.down(tester.getCenter(find.text('Bass 4')));
    await mouse.up();
    await tester.pumpAndSettle();

    expect(picked, ['Bass 4']);
    expect(find.text('Bass'), findsNothing);
  });

  for (final alignment in [Alignment.topLeft, Alignment.topRight]) {
    testWidgets('crossing other rows keeps the submenu, from $alignment', (
      tester,
    ) async {
      await open(tester, alignment: alignment);
      await pointAt(tester, 'Bass');
      final from = tester.getCenter(find.text('Bass'));
      final to = tester.getCenter(find.text('Bass 4'));

      // Slower over the other rows than they would take to replace it.
      const steps = 40;
      for (var step = 1; step <= steps; step++) {
        await mouse.moveTo(Offset.lerp(from, to, step / steps)!);
        await tester.pump(const Duration(milliseconds: 50));
      }
      expect(find.text('Bass 4'), findsOneWidget);
      expect(find.text('Lead 1'), findsNothing);
    });
  }

  testWidgets('another row replaces the submenu after a moment', (
    tester,
  ) async {
    await open(tester);
    await pointAt(tester, 'Bass');
    await pointAt(tester, 'Lead');
    expect(find.text('Bass 1'), findsOneWidget);

    await tester.pump(const Duration(milliseconds: 300));
    await tester.pumpAndSettle();
    expect(find.text('Bass 1'), findsNothing);
    expect(find.text('Lead 1'), findsOneWidget);

    await pointAt(tester, 'None');
    await tester.pump(const Duration(milliseconds: 300));
    await tester.pumpAndSettle();
    expect(find.text('Lead 1'), findsNothing);
  });

  testWidgets('a submenu opens submenus of its own', (tester) async {
    await open(tester);
    await pointAt(tester, 'Pad');
    await pointAt(tester, 'More Pad');
    await pointAt(tester, 'Deep Pad');
    await tester.pump(const Duration(seconds: 1));

    await tester.tap(find.text('Deep Pad'));
    await tester.pumpAndSettle();
    expect(picked, ['Deep Pad']);
    expect(find.text('Pad 1'), findsNothing);
  });

  testWidgets('the arrow keys reach every level', (tester) async {
    await open(tester);
    Future<void> press(List<LogicalKeyboardKey> keys) async {
      for (final key in keys) {
        await tester.sendKeyEvent(key);
        await tester.pumpAndSettle();
      }
    }

    const down = LogicalKeyboardKey.arrowDown;
    const right = LogicalKeyboardKey.arrowRight;
    await press([down, down, right, down]);
    expect(find.text('Lead 1'), findsOneWidget);

    await press([LogicalKeyboardKey.arrowLeft]);
    expect(find.text('Lead 1'), findsNothing);

    await press([right, down, down, LogicalKeyboardKey.enter]);
    expect(picked, ['Lead 2']);
  });

  testWidgets('a dropdown that opens on hover covers its submenus', (
    tester,
  ) async {
    await tester.pumpWidget(_workspace(picked.add, opensOnHover: true));
    mouse = await tester.createGesture(kind: PointerDeviceKind.mouse);
    addTearDown(mouse.removePointer);
    await mouse.addPointer(location: const Offset(400, 590));

    await pointAt(tester, 'Presets');
    await mouse.down(tester.getCenter(find.text('Presets')));
    await mouse.up();
    await pointAt(tester, 'Bass');
    await pointAt(tester, 'Bass 2');
    await tester.pump(const Duration(seconds: 1));
    expect(find.text('Bass 2'), findsOneWidget);

    await mouse.moveTo(const Offset(780, 590));
    await tester.pump(const Duration(milliseconds: 300));
    await tester.pumpAndSettle();
    expect(find.text('Bass'), findsNothing);
  });
}
