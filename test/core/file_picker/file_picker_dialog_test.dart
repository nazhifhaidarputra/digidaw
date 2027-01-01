import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/core/file_picker/file_browser_service.dart';
import 'package:karbeat/core/file_picker/file_picker_dialog.dart';
import 'package:karbeat/core/file_picker/file_preview.dart';
import 'package:karbeat/core/file_picker/file_type_filter.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:path/path.dart' as p;

/// Files by path; a null size marks a folder.
class _FakeService extends FileBrowserService {
  _FakeService(this.nodes);

  final Map<String, int?> nodes;

  @override
  String get home => '/home/ada';

  @override
  Future<List<FilePlace>> places() async => [
    (kind: FilePlaceKind.home, path: home),
    (kind: FilePlaceKind.music, path: '/home/ada/Music'),
  ];

  @override
  Future<Result<List<FileEntry>>> list(String folder) async {
    if (!nodes.containsKey(folder)) return Result.error(Exception('missing'));
    return Result.ok([
      for (final MapEntry(key: path, value: size) in nodes.entries)
        if (p.dirname(path) == folder && path != folder)
          (
            path: path,
            name: p.basename(path),
            isFolder: size == null,
            size: size ?? 0,
            modified: DateTime(2026, 1, 2, 3, 4),
          ),
    ]);
  }

  @override
  Future<FileSystemEntityType> typeOf(String path) async {
    if (!nodes.containsKey(path)) return FileSystemEntityType.notFound;
    return nodes[path] == null
        ? FileSystemEntityType.directory
        : FileSystemEntityType.file;
  }

  @override
  Future<Result<String>> createFolder(String parent, String name) async {
    final path = p.join(parent, name);
    nodes[path] = null;
    return Result.ok(path);
  }
}

const _wav = FileTypeFilter(label: 'WAV', extensions: ['wav']);
const _flac = FileTypeFilter(label: 'FLAC', extensions: ['flac']);

void main() {
  FilePickerChoice? choice;
  late bool closed;

  /// Files played, and 'stop' for each time playback was stopped.
  late List<String> playback;

  Future<void> open(
    WidgetTester tester, {
    required FilePickerMode mode,
    List<FileTypeFilter> filters = const [_wav, _flac],
    String suggestedName = '',
    String? startFolder = '/home/ada/Music',
    Size size = const Size(1000, 700),
    bool allowsMultiple = false,
  }) async {
    tester.view.physicalSize = size;
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    choice = null;
    closed = false;
    playback = [];
    final service = _FakeService({
      '/': null,
      '/home': null,
      '/home/ada': null,
      '/home/ada/Music': null,
      '/home/ada/Music/drums': null,
      '/home/ada/Music/drums/kick.wav': 2048,
      '/home/ada/Music/song.wav': 1024,
      '/home/ada/Music/song.flac': 512,
      '/home/ada/Music/.hidden.wav': 1,
      '/home/ada/Music/cover.png': 1,
    });
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          fileBrowserServiceProvider.overrideWithValue(service),
          audioFilePreviewServiceProvider.overrideWithValue(
            AudioFilePreviewService(
              playFile: (path) async => playback.add(path),
              stopAll: () async => playback.add('stop'),
            ),
          ),
        ],
        child: MaterialApp(
          home: Builder(
            builder: (context) => TextButton(
              onPressed: () async {
                choice = await showDialog<FilePickerChoice>(
                  context: context,
                  builder: (_) => FilePickerDialog(
                    mode: mode,
                    title: 'Pick',
                    confirmLabel: 'Confirm',
                    filters: mode == FilePickerMode.folder ? const [] : filters,
                    suggestedName: suggestedName,
                    startFolder: startFolder,
                    allowsMultiple: allowsMultiple,
                  ),
                );
                closed = true;
              },
              child: const Text('Start'),
            ),
          ),
        ),
      ),
    );
    await tester.tap(find.text('Start'));
    await tester.pumpAndSettle();
  }

  Future<void> doubleClick(WidgetTester tester, String name) async {
    // The preview repeats the name of a selected file after the list.
    await tester.tap(find.text(name).first);
    await tester.pump(const Duration(milliseconds: 50));
    await tester.tap(find.text(name).first);
    await tester.pumpAndSettle();
  }

  testWidgets('only offers files of the chosen type', (tester) async {
    await open(tester, mode: FilePickerMode.open);

    expect(find.text('drums'), findsOneWidget);
    expect(find.text('song.wav'), findsOneWidget);
    expect(find.text('song.flac'), findsNothing);
    expect(find.text('.hidden.wav'), findsNothing);

    await tester.tap(find.byTooltip(tr('common-file-hidden-show')));
    await tester.pumpAndSettle();
    expect(find.text('.hidden.wav'), findsOneWidget);
  });

  testWidgets('double clicks walk into folders and choose a file', (
    tester,
  ) async {
    await open(tester, mode: FilePickerMode.open);
    await doubleClick(tester, 'drums');
    expect(closed, isFalse);
    await doubleClick(tester, 'kick.wav');
    expect(choice?.paths, ['/home/ada/Music/drums/kick.wav']);
    expect(choice?.folder, '/home/ada/Music/drums');
  });

  testWidgets('Ctrl and Shift clicks choose several files', (tester) async {
    await open(
      tester,
      mode: FilePickerMode.open,
      filters: const [
        FileTypeFilter(label: 'Audio', extensions: ['wav', 'flac']),
      ],
      allowsMultiple: true,
    );
    final flac = find.text('song.flac').first;

    await tester.tap(find.text('song.wav').first);
    await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
    await tester.tap(flac);
    await tester.pumpAndSettle();
    expect(find.text('2 files selected'), findsOneWidget);
    await tester.tap(flac);
    await tester.pumpAndSettle();
    expect(find.text('2 files selected'), findsNothing);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);

    await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
    await tester.tap(flac);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Confirm'));
    await tester.pumpAndSettle();

    expect(choice?.paths, [
      '/home/ada/Music/song.flac',
      '/home/ada/Music/song.wav',
    ]);
  });

  testWidgets('the list is usable from the keyboard', (tester) async {
    await open(tester, mode: FilePickerMode.open);
    await tester.sendKeyEvent(LogicalKeyboardKey.arrowDown);
    await tester.sendKeyEvent(LogicalKeyboardKey.enter);
    await tester.pumpAndSettle();
    expect(find.text('kick.wav'), findsOneWidget);

    await tester.sendKeyEvent(LogicalKeyboardKey.backspace);
    await tester.pumpAndSettle();
    expect(find.text('song.wav'), findsOneWidget);

    await tester.sendKeyEvent(LogicalKeyboardKey.escape);
    await tester.pumpAndSettle();
    expect((closed, choice), (true, null));
  });

  testWidgets('a missing start folder falls back to the home folder', (
    tester,
  ) async {
    await open(tester, mode: FilePickerMode.open, startFolder: '/gone');
    expect(find.widgetWithText(TextField, '/home/ada'), findsOneWidget);
  });

  testWidgets('a typed path that does not exist is refused', (tester) async {
    await open(tester, mode: FilePickerMode.open);
    await tester.enterText(
      find.byKey(const ValueKey('file-picker-path')),
      '/gone',
    );
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pumpAndSettle();
    expect(
      find.text(tr('common-file-missing', {'path': '/gone'})),
      findsOneWidget,
    );
    expect(find.text('song.wav'), findsOneWidget);
  });

  testWidgets('saving adds the extension', (tester) async {
    await open(
      tester,
      mode: FilePickerMode.save,
      filters: const [_wav],
      suggestedName: 'mix.wav',
    );
    await tester.enterText(
      find.byKey(const ValueKey('file-picker-name')),
      'final',
    );
    await tester.pump();
    await tester.tap(find.text('Confirm'));
    await tester.pumpAndSettle();
    expect(choice?.paths.single, '/home/ada/Music/final.wav');
  });

  testWidgets('replacing a file is confirmed under its final name', (
    tester,
  ) async {
    await open(
      tester,
      mode: FilePickerMode.save,
      filters: const [_wav],
      suggestedName: 'song',
    );
    await tester.tap(find.text('Confirm'));
    await tester.pumpAndSettle();
    expect(find.text(tr('common-file-exists-title')), findsOneWidget);

    await tester.tap(find.text(tr('common-cancel')).last);
    await tester.pumpAndSettle();
    expect(closed, isFalse);

    await tester.tap(find.text('Confirm'));
    await tester.pumpAndSettle();
    await tester.tap(find.text(tr('common-file-replace')));
    await tester.pumpAndSettle();
    expect(choice?.paths.single, '/home/ada/Music/song.wav');
  });

  testWidgets('a new folder is opened and can be chosen', (tester) async {
    await open(tester, mode: FilePickerMode.folder);
    expect(find.text('song.wav'), findsNothing);

    await tester.tap(find.byTooltip(tr('common-file-new-folder')));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField).last, 'Takes');
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Confirm'));
    await tester.pumpAndSettle();
    expect(choice?.paths, ['/home/ada/Music/Takes']);
    expect(choice?.folder, '/home/ada/Music/Takes');
  });

  testWidgets('a selected audio file plays until the picker closes', (
    tester,
  ) async {
    await open(tester, mode: FilePickerMode.open);
    expect(find.text(tr('common-file-preview-hint')), findsOneWidget);

    await tester.tap(find.text('song.wav'));
    await tester.pump(const Duration(milliseconds: 100));
    expect(playback, isEmpty);
    await tester.pump(const Duration(milliseconds: 300));
    expect(playback, ['/home/ada/Music/song.wav']);

    await tester.tap(find.byTooltip(tr('common-file-preview-stop')));
    await tester.tap(find.byTooltip(tr('common-file-preview-play')));
    await tester.pump();
    expect(playback.skip(1), ['stop', '/home/ada/Music/song.wav']);

    await tester.tap(find.text('Confirm'));
    await tester.pumpAndSettle();
    expect(playback.last, 'stop');
    expect(choice?.paths.single, '/home/ada/Music/song.wav');
  });

  testWidgets('a double click opens a file without playing it', (tester) async {
    await open(tester, mode: FilePickerMode.open);
    await doubleClick(tester, 'song.wav');
    await tester.pump(const Duration(seconds: 1));
    expect(playback, isNot(contains('/home/ada/Music/song.wav')));
  });

  testWidgets('a selected image is shown', (tester) async {
    const images = [
      FileTypeFilter(label: 'Images', extensions: ['png']),
    ];
    await open(tester, mode: FilePickerMode.open, filters: images);
    expect(find.byType(Image), findsNothing);
    await tester.tap(find.text('cover.png'));
    await tester.pump();
    expect(find.byType(Image), findsOneWidget);
  });

  testWidgets('files without a preview get no preview pane', (tester) async {
    const projects = [
      FileTypeFilter(label: 'Projects', extensions: ['dgdaw']),
    ];
    await open(tester, mode: FilePickerMode.open, filters: projects);
    expect(find.byType(FilePreview), findsNothing);
  });

  for (final size in const [Size(560, 380), Size(820, 500)]) {
    testWidgets('the preview fits a window of $size', (tester) async {
      await open(tester, mode: FilePickerMode.open, size: size);
      await tester.tap(find.text('drums'));
      await tester.sendKeyEvent(LogicalKeyboardKey.arrowDown);
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 400));
      expect(find.byType(FilePreview), findsOneWidget);
      expect(playback, ['/home/ada/Music/song.wav']);
      expect(tester.takeException(), isNull);
    });
  }

  test('a file that loads slowly never plays over a later one', () async {
    final log = <String>[];
    final slow = Completer<void>();
    final service = AudioFilePreviewService(
      playFile: (path) async {
        if (path == 'slow') await slow.future;
        log.add(path);
      },
      stopAll: () async => log.add('stop'),
    );
    final first = service.play('slow');
    await pumpEventQueue();
    final skipped = service.play('skipped');
    final last = service.play('last');
    slow.complete();
    await Future.wait([first, skipped, last]);
    expect(log, ['slow', 'stop', 'last']);
  });

  testWidgets('fits a small window', (tester) async {
    await open(
      tester,
      mode: FilePickerMode.save,
      filters: const [_wav],
      size: const Size(560, 380),
    );
    expect(tester.takeException(), isNull);
  });
}
