import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/core/widgets/popup_select.dart';

/// A select on the bottom row of a view that has a bar below it, the way the
/// track list toolbar sits above the control dock.
Widget _bottomEdgeSelect({
  required int? value,
  required ValueChanged<int?>? onChanged,
}) {
  return MaterialApp(
    home: Scaffold(
      body: Column(
        children: [
          const SizedBox(height: 40),
          Expanded(
            child: Navigator(
              onGenerateRoute: (_) => MaterialPageRoute<void>(
                builder: (_) => Column(
                  children: [
                    const Expanded(child: SizedBox.expand()),
                    Row(
                      children: [
                        const SizedBox(width: 300),
                        PopupSelect<int?>(
                          key: const Key('select'),
                          value: value,
                          items: [
                            const PopupSelectItem(value: null, label: 'None'),
                            for (var i = 0; i < 12; i++)
                              PopupSelectItem(value: i, label: 'item $i'),
                          ],
                          onChanged: onChanged,
                        ),
                      ],
                    ),
                  ],
                ),
              ),
            ),
          ),
          const SizedBox(height: 56),
        ],
      ),
    ),
  );
}

void main() {
  setUp(() {
    final view =
        TestWidgetsFlutterBinding.instance.platformDispatcher.views.first;
    view.physicalSize = const Size(1200, 800);
    view.devicePixelRatio = 1;
  });

  tearDown(() {
    final view =
        TestWidgetsFlutterBinding.instance.platformDispatcher.views.first;
    view.resetPhysicalSize();
    view.resetDevicePixelRatio();
  });

  testWidgets('opens beside a button on the bottom edge of the view', (
    tester,
  ) async {
    await tester.pumpWidget(_bottomEdgeSelect(value: 3, onChanged: (_) {}));
    final button = tester.getRect(find.byKey(const Key('select')));

    await tester.tap(find.byKey(const Key('select')));
    await tester.pumpAndSettle();

    final first = tester.getRect(find.text('None'));
    final last = tester.getRect(find.text('item 11'));
    // Beside the button rather than in the top-left corner, and inside the
    // view above the bar.
    expect(first.left, closeTo(button.left, 50));
    expect(last.bottom, lessThanOrEqualTo(744));
    expect(tester.takeException(), isNull);
  });

  testWidgets('a null item is a choice, not a dismissed menu', (tester) async {
    int? picked = 5;
    var calls = 0;
    await tester.pumpWidget(
      _bottomEdgeSelect(
        value: 5,
        onChanged: (value) {
          calls++;
          picked = value;
        },
      ),
    );

    await tester.tap(find.byKey(const Key('select')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('None'));
    await tester.pumpAndSettle();

    expect(calls, 1);
    expect(picked, isNull);
  });

  testWidgets('without onChanged the menu does not open', (tester) async {
    await tester.pumpWidget(_bottomEdgeSelect(value: 1, onChanged: null));

    await tester.tap(find.byKey(const Key('select')));
    await tester.pumpAndSettle();

    expect(find.text('item 11'), findsNothing);
  });
}
