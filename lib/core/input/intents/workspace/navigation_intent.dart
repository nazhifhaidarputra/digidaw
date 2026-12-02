import 'package:flutter/material.dart';

/// Shows the track list.
class ToTrackListScreenIntent extends Intent {
  const ToTrackListScreenIntent();
}

/// Shows the piano roll, with the pattern of the focused MIDI clip.
class ToPianoRollScreenIntent extends Intent {
  const ToPianoRollScreenIntent();
}

/// Shows the mixer.
class ToMixerScreenIntent extends Intent {
  const ToMixerScreenIntent();
}

/// Shows the source list.
class ToSourceScreenIntent extends Intent {
  const ToSourceScreenIntent();
}
