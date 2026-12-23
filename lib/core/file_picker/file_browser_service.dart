import 'dart:io';
import 'dart:isolate';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:path/path.dart' as p;

/// A file or folder listed by the file picker.
typedef FileEntry = ({
  String path,
  String name,
  bool isFolder,
  int size,
  DateTime modified,
});

enum FilePlaceKind {
  home,
  desktop,
  documents,
  downloads,
  music,
  computer,

  /// A Windows drive or a mounted disk, shown by name.
  drive,
}

/// A shortcut in the file picker's sidebar.
typedef FilePlace = ({FilePlaceKind kind, String path});

/// Reads the file system for the file picker. Listing happens on another
/// isolate, since slow disks would block the interface.
class FileBrowserService {
  const FileBrowserService();

  /// What [folder] contains, in no particular order. Entries that cannot be
  /// read, such as broken links, are left out.
  Future<Result<List<FileEntry>>> list(String folder) {
    return attemptAsync(() => Isolate.run(() => _list(folder)));
  }

  /// Existing folders worth a shortcut.
  Future<List<FilePlace>> places() async {
    final result = await attemptAsync(() => Isolate.run(_places));
    return switch (result) {
      Ok(:final value) => value,
      Error() => const [],
    };
  }

  /// Creates the folder [name] in [parent] and returns its path.
  Future<Result<String>> createFolder(String parent, String name) {
    return attemptAsync(() async {
      final folder = await Directory(p.join(parent, name)).create();
      return folder.path;
    });
  }

  Future<FileSystemEntityType> typeOf(String path) =>
      FileSystemEntity.type(path);

  /// The user's home folder, or the root when it is not known.
  String get home => _home() ?? p.rootPrefix(p.current);
}

final fileBrowserServiceProvider = Provider<FileBrowserService>(
  (ref) => const FileBrowserService(),
);

String? _home() =>
    Platform.environment[Platform.isWindows ? 'USERPROFILE' : 'HOME'];

List<FileEntry> _list(String folder) {
  return [
    for (final entity in Directory(folder).listSync())
      if (entity.statSync() case final stat
          when stat.type == FileSystemEntityType.file ||
              stat.type == FileSystemEntityType.directory)
        (
          path: entity.path,
          name: p.basename(entity.path),
          isFolder: stat.type == FileSystemEntityType.directory,
          size: stat.size,
          modified: stat.modified,
        ),
  ];
}

List<FilePlace> _places() {
  final home = _home();
  final places = <FilePlace>[];
  if (home != null) {
    final folders = Platform.isLinux
        ? _linuxUserFolders(home)
        : const <String, String>{};
    String userFolder(String key, String fallback) =>
        folders[key] ?? p.join(home, fallback);
    places.addAll([
      (kind: FilePlaceKind.home, path: home),
      (kind: FilePlaceKind.desktop, path: userFolder('DESKTOP', 'Desktop')),
      (
        kind: FilePlaceKind.documents,
        path: userFolder('DOCUMENTS', 'Documents'),
      ),
      (
        kind: FilePlaceKind.downloads,
        path: userFolder('DOWNLOAD', 'Downloads'),
      ),
      (kind: FilePlaceKind.music, path: userFolder('MUSIC', 'Music')),
    ]);
  }
  if (Platform.isWindows) {
    for (
      var letter = 'A'.codeUnitAt(0);
      letter <= 'Z'.codeUnitAt(0);
      letter++
    ) {
      places.add((
        kind: FilePlaceKind.drive,
        path: '${String.fromCharCode(letter)}:\\',
      ));
    }
  } else {
    places.add((kind: FilePlaceKind.computer, path: '/'));
    places.addAll(_mountedMedia());
  }

  // A user folder that is switched off points at the home folder.
  final seen = <String>{};
  return [
    for (final place in places)
      if (seen.add(place.path) && Directory(place.path).existsSync()) place,
  ];
}

Map<String, String> _linuxUserFolders(String home) {
  final config =
      Platform.environment['XDG_CONFIG_HOME'] ?? p.join(home, '.config');
  try {
    return parseUserFolders(
      File(p.join(config, 'user-dirs.dirs')).readAsStringSync(),
      home,
    );
  } on FileSystemException {
    return const {};
  }
}

/// Folders of an XDG `user-dirs.dirs` file by key, such as `MUSIC`. They have
/// localized names, so they cannot be guessed.
Map<String, String> parseUserFolders(String contents, String home) {
  final line = RegExp(r'^\s*XDG_(\w+)_DIR="(.*)"\s*$', multiLine: true);
  return {
    for (final match in line.allMatches(contents))
      match[1]!: p.normalize(match[2]!.replaceFirst(r'$HOME', home)),
  };
}

Iterable<FilePlace> _mountedMedia() sync* {
  final user = Platform.environment['USER'];
  if (user == null) return;
  for (final parent in ['/run/media/$user', '/media/$user']) {
    try {
      for (final entity in Directory(parent).listSync()) {
        yield (kind: FilePlaceKind.drive, path: entity.path);
      }
    } on FileSystemException {
      continue;
    }
  }
}
