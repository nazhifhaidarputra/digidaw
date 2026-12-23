import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/core/file_picker/file_browser_service.dart';
import 'package:karbeat/core/file_picker/file_type_filter.dart';
import 'package:path/path.dart' as p;

void main() {
  const service = FileBrowserService();
  late Directory root;

  setUp(() => root = Directory.systemTemp.createTempSync('file_browser'));
  tearDown(() => root.deleteSync(recursive: true));

  test(
    'lists files and folders and leaves out broken links',
    () async {
      File(p.join(root.path, 'kick.wav')).writeAsBytesSync([1, 2, 3]);
      Directory(p.join(root.path, 'drums')).createSync();
      Link(p.join(root.path, 'linked')).createSync(p.join(root.path, 'drums'));
      Link(p.join(root.path, 'broken')).createSync(p.join(root.path, 'gone'));

      final entries = (await service.list(root.path)).ok();

      expect({
        for (final entry in entries) entry.name: (entry.isFolder, entry.size),
      }, containsPair('kick.wav', (false, 3)));
      expect(
        {
          for (final entry in entries)
            if (entry.isFolder) entry.name,
        },
        {'drums', 'linked'},
      );
      expect(entries, hasLength(3));
    },
    skip: Platform.isWindows,
  );

  test('a missing folder is an error', () async {
    final result = await service.list(p.join(root.path, 'gone'));
    expect(result.isErr(), isTrue);
  });

  test('creates a folder', () async {
    final created = await service.createFolder(root.path, 'Takes');
    expect(created.ok(), p.join(root.path, 'Takes'));
    expect(Directory(created.ok()).existsSync(), isTrue);
  });

  test('reads the localized user folders of Linux', () {
    const contents = r'''
# This file is written by xdg-user-dirs-update
XDG_DESKTOP_DIR="$HOME/Desktop"
XDG_MUSIC_DIR="$HOME/Musik"
XDG_DOWNLOAD_DIR="/data/Downloads"
XDG_PUBLICSHARE_DIR="$HOME/"
''';
    expect(parseUserFolders(contents, '/home/ada'), {
      'DESKTOP': '/home/ada/Desktop',
      'MUSIC': '/home/ada/Musik',
      'DOWNLOAD': '/data/Downloads',
      'PUBLICSHARE': '/home/ada',
    });
  }, skip: Platform.isWindows);

  test('a saved name keeps an offered extension or gets the first', () {
    const filter = FileTypeFilter(label: 'Logs', extensions: ['log', 'txt']);
    expect(filter.complete('/tmp/a'), '/tmp/a.log');
    expect(filter.complete('/tmp/a.txt'), '/tmp/a.txt');
    expect(filter.complete('/tmp/a.wav'), '/tmp/a.log');
  });
}
