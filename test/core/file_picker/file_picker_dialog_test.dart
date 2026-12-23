import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/core/file_picker/file_browser_service.dart';
import 'package:karbeat/core/file_picker/file_picker_dialog.dart';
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

  Future<void> open(
    WidgetTester tester, {
    required FilePickerMode mode,
    List<FileTypeFilter> filters = const [_wav, _flac],
    String suggestedName = '',
    String? startFolder = '/home/ada/Music',
    Size size = const Size(1000, 700),
  }) async {
    tester.view.physicalSize = size;
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    choice = null;
    closed = false;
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
    });
    await tester.pumpWidget(
      ProviderScope(
        overrides: [fileBrowserServiceProvider.overrideWithValue(service)],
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
    await tester.tap(find.text(name));
    await tester.pump(const Duration(milliseconds: 50));
    await tester.tap(find.text(name));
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
    expect(choice, (
      path: '/home/ada/Music/drums/kick.wav',
      folder: '/home/ada/Music/drums',
    ));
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
    expect(choice?.path, '/home/ada/Music/final.wav');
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
    expect(choice?.path, '/home/ada/Music/song.wav');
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
    expect(choice, (
      path: '/home/ada/Music/Takes',
      folder: '/home/ada/Music/Takes',
    ));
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
