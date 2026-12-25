import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/src/rust/api/project.dart' show BitDepthDTO;

enum BitPerSample { b8, b16, b24, b32 }

enum TailHandling { cutRemainder, leaveRemainder, wrapRemainder }

/// Part of the song an export renders.
enum ExportRangeMode {
  wholeSong,
  loopRegion;

  String get label => switch (this) {
    ExportRangeMode.wholeSong => tr('workspace-export-range-whole-song'),
    ExportRangeMode.loopRegion => tr('workspace-export-range-loop'),
  };
}

/// File format of a project export: rendered audio, or the notes of the MIDI
/// tracks.
enum ExportFormat {
  wav,
  mp3,
  ogg,
  flac,
  midi;

  /// Extension of its files, without the dot.
  String get extension => switch (this) {
    ExportFormat.midi => 'mid',
    _ => name,
  };

  String get label => switch (this) {
    ExportFormat.midi => 'MIDI (.mid)',
    _ => name.toUpperCase(),
  };
}

enum SampleRate {
  hz44100(44100),
  hz48000(48000),
  hz88200(88200),
  hz96000(96000),
  hz192000(192000);

  final int value;
  const SampleRate(this.value);

  String get label =>
      '${(value / 1000).toStringAsFixed(value % 1000 == 0 ? 0 : 1)} kHz';
}
