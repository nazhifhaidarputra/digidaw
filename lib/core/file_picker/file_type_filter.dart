import 'package:flutter/foundation.dart';
import 'package:karbeat/core/l10n/localizer.dart';

/// A kind of file a picker offers, such as "MIDI files".
@immutable
class FileTypeFilter {
  const FileTypeFilter({required this.label, required this.extensions});

  /// Audio files the app can decode.
  factory FileTypeFilter.audio() => FileTypeFilter(
    label: tr('common-file-type-audio'),
    extensions: audioExtensions,
  );

  static const audioExtensions = [
    'wav',
    'wave',
    'flac',
    'mp3',
    'ogg',
    'opus',
    'aac',
    'm4a',
    'mp4',
  ];

  final String label;

  /// Extensions without a dot, in lower case. A file saved without one of them
  /// gets the first.
  final List<String> extensions;

  bool get isAudio => identical(extensions, audioExtensions);

  bool accepts(String path) {
    final lower = path.toLowerCase();
    return extensions.any((extension) => lower.endsWith('.$extension'));
  }

  /// [path] ending in one of [extensions].
  String complete(String path) =>
      accepts(path) ? path : withFileExtension(path, extensions.first);
}

/// [path] with exactly [extension] as its final extension.
///
/// An existing extension is replaced so a save dialog cannot leave the file
/// with a type the app did not offer.
String withFileExtension(String path, String extension) {
  final normalizedExtension = extension.toLowerCase();
  if (path.toLowerCase().endsWith('.$normalizedExtension')) return path;

  final lastSlash = path.lastIndexOf(RegExp(r'[/\\]'));
  final lastDot = path.lastIndexOf('.');
  if (lastDot > lastSlash + 1) {
    return '${path.substring(0, lastDot)}.$normalizedExtension';
  }
  return '$path.$normalizedExtension';
}
