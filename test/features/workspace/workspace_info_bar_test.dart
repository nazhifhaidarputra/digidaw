import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/workspace/view/workspace_info_bar.dart';

void main() {
  testWidgets('the bar is dragged between its smallest and largest height', (
    tester,
  ) async {
    final controller = WorkspaceInfoBarSplit.createController();
    addTearDown(controller.dispose);
    await tester.pumpWidget(
      MaterialApp(
        home: WorkspaceInfoBarSplit(
          controller: controller,
          bar: const ColoredBox(key: ValueKey('bar'), color: Colors.red),
          child: const ColoredBox(key: ValueKey('view'), color: Colors.blue),
        ),
      ),
    );
    final bar = find.byKey(const ValueKey('bar'));
    double height() => tester.getSize(bar).height;
    expect(height(), kWorkspaceInfoBarHeight);

    Future<void> drag(double distance) async {
      final gesture = await tester.startGesture(
        tester.getRect(bar).bottomCenter + const Offset(0, 3),
      );
      for (var step = 0; step < 5; step++) {
        await gesture.moveBy(Offset(0, distance / 5));
        await tester.pump();
      }
      await gesture.up();
      await tester.pump();
    }

    await drag(80);
    expect(height(), greaterThan(80));
    expect(height(), lessThan(kWorkspaceInfoBarMaxHeight));
    await drag(400);
    expect(height(), kWorkspaceInfoBarMaxHeight);
    await drag(-400);
    expect(height(), kWorkspaceInfoBarHeight);
  });
}
