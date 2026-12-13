import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/piano_roll/models/key_helper.dart';
import 'package:karbeat/src/rust/api/key_helper.dart';

void main() {
  // A minor: A, B, C, D, E, F and G, bits 9, 11, 0, 2, 4, 5 and 7.
  const aMinor = KeyHelper(
    helper: UiKeyHelper(
      root: UiNoteKey.a,
      scaleId: 'natural_minor',
      pitchClassMask: 0xAB5,
    ),
  );

  test('marks the scale notes in every octave', () {
    // C3, C4 and C5 are in A minor; C#4 is not.
    for (final c in [48, 60, 72]) {
      expect(aMinor.contains(c), isTrue);
    }
    expect(aMinor.contains(61), isFalse);
    expect(aMinor.contains(127), isTrue); // G9
    expect(aMinor.contains(0), isTrue); // C-1
  });

  test('the root is the base key in every octave', () {
    for (final a in [21, 57, 69, 117]) {
      expect(aMinor.isRoot(a), isTrue);
    }
    expect(aMinor.isRoot(60), isFalse);
  });

  test('note keys index pitch classes from C', () {
    expect(UiNoteKey.c.index, 0);
    expect(UiNoteKey.a.index, 9);
    expect(UiNoteKey.b.index, 11);
  });
}
