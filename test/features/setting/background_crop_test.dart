import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/setting/models/appearance_settings_state.dart';
import 'package:karbeat/features/setting/services/appearance_settings_provider.dart';
import 'package:karbeat/features/setting/services/background_crop.dart';
import 'package:karbeat/features/setting/view/background_crop_editor.dart';
import 'package:karbeat/features/setting/view/cropped_background_image.dart';
import 'package:karbeat/features/workspace/view/workspace_background.dart';

Future<ui.Image> _image(int width, int height) {
  final recorder = ui.PictureRecorder();
  // The left half is red and the right half is blue.
  Canvas(recorder)
    ..drawColor(const Color(0xFF0000FF), BlendMode.src)
    ..drawRect(
      Rect.fromLTWH(0, 0, width / 2, height.toDouble()),
      Paint()..color = const Color(0xFFFF0000),
    );
  return recorder.endRecording().toImage(width, height);
}

/// The RGBA pixels drawn by the repaint boundary with [key].
Future<ByteData> _pixelsOf(WidgetTester tester, Key key) async {
  final boundary = tester.renderObject<RenderRepaintBoundary>(find.byKey(key));
  final pixels = await tester.runAsync(() async {
    final drawn = await boundary.toImage();
    final data = await drawn.toByteData();
    drawn.dispose();
    return data!;
  });
  return pixels!;
}

void main() {
  group('dragging the crop', () {
    const crop = Rect.fromLTRB(0.2, 0.2, 0.6, 0.6);

    test('the body moves it without leaving the image', () {
      final moved = dragCrop(crop, CropHandle.body, const Offset(0.9, -0.9));
      expect(moved.right, closeTo(1, 1e-9));
      expect(moved.top, 0);
      expect(moved.width, closeTo(crop.width, 1e-9));
      expect(moved.height, closeTo(crop.height, 1e-9));
    });

    test('a corner resizes it and keeps the opposite corner', () {
      final resized = dragCrop(
        crop,
        CropHandle.topRight,
        const Offset(0.1, 0.1),
      );
      expect(resized.bottomLeft, crop.bottomLeft);
      expect(resized.right, closeTo(0.7, 1e-9));
      expect(resized.top, closeTo(0.3, 1e-9));
    });

    test('a corner stops at the smallest crop and at the edge', () {
      final smallest = dragCrop(
        crop,
        CropHandle.topLeft,
        const Offset(0.9, 0.9),
      );
      expect(smallest.width, closeTo(minBackgroundCropExtent, 1e-9));
      expect(smallest.height, closeTo(minBackgroundCropExtent, 1e-9));
      final largest = dragCrop(
        crop,
        CropHandle.bottomRight,
        const Offset(2, 2),
      );
      expect(largest.bottomRight, const Offset(1, 1));
    });

    test('the nearest corner in reach is taken, else the body', () {
      const frame = Rect.fromLTWH(0, 0, 100, 100);
      expect(cropHandleAt(const Offset(92, 5), frame, 20), CropHandle.topRight);
      expect(cropHandleAt(const Offset(50, 50), frame, 20), CropHandle.body);
    });
  });

  testWidgets('a drag is previewed and saved once, and can be reset', (
    tester,
  ) async {
    final image = (await tester.runAsync(() => _image(400, 200)))!;
    addTearDown(image.dispose);
    var crop = fullBackgroundCrop;
    final saved = <Rect>[];
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          backgroundCropImageProvider.overrideWith((ref) async => image),
        ],
        child: MaterialApp(
          home: Scaffold(
            body: SingleChildScrollView(
              child: StatefulBuilder(
                builder: (context, setState) => BackgroundCropEditor(
                  crop: crop,
                  fit: AppBackgroundFit.cover,
                  opacity: 1,
                  onChanged: (value) => setState(() {
                    crop = value;
                    saved.add(value);
                  }),
                ),
              ),
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    final frame = tester.getRect(
      find.byKey(const ValueKey('background-crop-frame')),
    );
    final gesture = await tester.startGesture(
      frame.bottomRight - const Offset(2, 2),
    );
    await gesture.moveBy(Offset(-frame.width / 4, 0));
    await tester.pump();
    await gesture.moveBy(Offset(-frame.width / 4, 0));
    await tester.pump();
    final preview = tester.widget<CroppedBackgroundImage>(
      find.byType(CroppedBackgroundImage),
    );
    expect(preview.crop.width, closeTo(0.5, 0.01));
    expect(saved, isEmpty);

    await gesture.up();
    await tester.pump();
    expect(saved, hasLength(1));
    expect(crop.width, closeTo(0.5, 0.01));
    expect(crop.height, closeTo(1, 0.01));

    await tester.ensureVisible(
      find.byKey(const ValueKey('reset-background-crop')),
    );
    await tester.tap(find.byKey(const ValueKey('reset-background-crop')));
    await tester.pump();
    expect(crop, fullBackgroundCrop);
  });

  testWidgets('only the crop is drawn', (tester) async {
    final image = (await tester.runAsync(() => _image(400, 200)))!;
    addTearDown(image.dispose);
    const key = ValueKey('drawn');
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: Center(
          child: RepaintBoundary(
            key: key,
            child: SizedBox(
              width: 100,
              height: 100,
              child: CroppedBackgroundImage(
                image: image,
                crop: const Rect.fromLTRB(0.5, 0, 1, 1),
                fit: AppBackgroundFit.cover,
              ),
            ),
          ),
        ),
      ),
    );
    final pixels = await _pixelsOf(tester, key);
    for (final (x, y) in [(5, 50), (50, 5), (95, 95)]) {
      expect(pixels.getUint32((y * 100 + x) * 4), 0x0000FFFF);
    }
  });

  testWidgets('the opacity blends the image into the surface color', (
    tester,
  ) async {
    final image = (await tester.runAsync(() => _image(400, 200)))!;
    addTearDown(image.dispose);
    const key = ValueKey('drawn');

    Future<int> redAt(double opacity) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            workspaceBackgroundImageProvider.overrideWith((ref) async => image),
          ],
          child: MaterialApp(
            theme: ThemeData(
              colorScheme: const ColorScheme.dark(surface: Color(0xFF000000)),
            ),
            home: Center(
              child: RepaintBoundary(
                key: key,
                child: SizedBox(
                  width: 100,
                  height: 100,
                  child: WorkspaceBackground(
                    fit: AppBackgroundFit.fill,
                    // The red half.
                    crop: const Rect.fromLTRB(0, 0, 0.5, 1),
                    opacity: opacity,
                  ),
                ),
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      final pixels = await _pixelsOf(tester, key);
      return pixels.getUint8((50 * 100 + 50) * 4);
    }

    expect(await redAt(0), 0);
    expect(await redAt(0.4), closeTo(102, 1));
    expect(await redAt(1), 255);
  });
}
