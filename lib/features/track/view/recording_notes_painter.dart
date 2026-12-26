import 'dart:math' as math;

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:karbeat/src/rust/api/recording.dart';

/// Draws the notes of a MIDI take being recorded, spread over the keys played
/// so far.
class RecordingNotesPainter extends CustomPainter {
  const RecordingNotesPainter({
    required this.notes,
    required this.heldNotes,
    required this.color,
    required this.ticksPerPixel,
  });

  /// Fewest keys the height covers, so one note does not fill the clip.
  static const _minKeys = 12;

  final IList<UiRecordedNote> notes;
  final IList<UiRecordedNote> heldNotes;
  final Color color;
  final double ticksPerPixel;

  @override
  void paint(Canvas canvas, Size size) {
    if (ticksPerPixel <= 0 || (notes.isEmpty && heldNotes.isEmpty)) return;
    var low = 127;
    var high = 0;
    for (final note in notes.followedBy(heldNotes)) {
      low = math.min(low, note.key);
      high = math.max(high, note.key);
    }
    final spare = math.max(0, _minKeys - (high - low + 1));
    final top = high + spare ~/ 2;
    final keyHeight = size.height / (high - low + 1 + spare);
    final paint = Paint()..color = color;
    for (final note in notes.followedBy(heldNotes)) {
      canvas.drawRect(
        Rect.fromLTWH(
          note.startTick / ticksPerPixel,
          (top - note.key) * keyHeight,
          math.max(1, note.duration / ticksPerPixel),
          math.max(1, keyHeight - 1),
        ),
        paint,
      );
    }
  }

  @override
  bool shouldRepaint(RecordingNotesPainter oldDelegate) =>
      oldDelegate.notes != notes ||
      oldDelegate.heldNotes != heldNotes ||
      oldDelegate.color != color ||
      oldDelegate.ticksPerPixel != ticksPerPixel;
}
