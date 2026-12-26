import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/app/providers/recording_state.dart';
import 'package:karbeat/features/track/view/recording_notes_painter.dart';
import 'package:karbeat/features/track/view/track_recording_ghost.dart';
import 'package:karbeat/src/rust/api/recording.dart';

void main() {
  test('notes of a take are drawn where they were played', () {
    final painter = RecordingNotesPainter(
      notes: const IListConst([
        UiRecordedNote(key: 60, startTick: 0, duration: 480),
      ]),
      heldNotes: const IListConst([
        UiRecordedNote(key: 71, startTick: 960, duration: 240),
      ]),
      color: const Color(0xFFFF0000),
      ticksPerPixel: 10,
    );
    // Twelve keys of ten pixels, the highest on top.
    expect(
      (Canvas canvas) => painter.paint(canvas, const Size(200, 120)),
      paints
        ..rect(rect: const Rect.fromLTWH(0, 110, 48, 9))
        ..rect(rect: const Rect.fromLTWH(96, 0, 24, 9)),
    );
  });

  testWidgets('an idle recording layer keeps the lane at its full size', (
    tester,
  ) async {
    final lane = GlobalKey();
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          recordingProgressStreamProvider.overrideWith(
            (ref) => const Stream.empty(),
          ),
        ],
        child: Directionality(
          textDirection: TextDirection.ltr,
          // Loose constraints, as the lane gets: a Stack of only positioned
          // children fills them, while a non-positioned child shrinks it.
          child: Center(
            child: Stack(
              key: lane,
              children: const [
                Positioned.fill(child: ColoredBox(color: Color(0xFF000000))),
                TrackRecordingGhost(trackId: 1, trackHeight: 80, zoomLevel: 4),
              ],
            ),
          ),
        ),
      ),
    );

    expect(
      tester.getSize(find.byKey(lane)),
      tester.getSize(find.byType(Center)),
    );
  });
}
