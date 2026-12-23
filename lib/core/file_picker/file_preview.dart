import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/file_picker/file_type_filter.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/src/rust/api/audio.dart' as audio_api;
import 'package:path/path.dart' as p;

enum FilePreviewKind { image, audio }

const _imageExtensions = {'jpg', 'jpeg', 'png', 'webp', 'bmp', 'gif'};

/// How a file with [extension] (without a dot) is previewed; null when it
/// cannot be.
FilePreviewKind? filePreviewKindOfExtension(String extension) {
  final lower = extension.toLowerCase();
  if (_imageExtensions.contains(lower)) return FilePreviewKind.image;
  if (FileTypeFilter.audioExtensions.contains(lower)) {
    return FilePreviewKind.audio;
  }
  return null;
}

/// How the file at [path] is previewed; null when it cannot be.
FilePreviewKind? filePreviewKindOf(String path) {
  final extension = p.extension(path);
  return extension.isEmpty
      ? null
      : filePreviewKindOfExtension(extension.substring(1));
}

/// Plays audio files through the engine, one at a time.
class AudioFilePreviewService {
  AudioFilePreviewService({required this.playFile, required this.stopAll});

  final Future<void> Function(String path) playFile;
  final Future<void> Function() stopAll;

  int _request = 0;
  Future<void> _loading = Future.value();

  /// Plays the file at [path] in place of the current one.
  ///
  /// A file plays once it is decoded, which takes longer for longer files.
  /// Loading them in turn keeps an earlier file from starting over a later
  /// one, and a file that is no longer wanted from starting at all.
  Future<Result<void>> play(String path) async {
    final request = ++_request;
    final previous = _loading;
    final done = Completer<void>();
    _loading = done.future;
    try {
      await previous;
      if (request != _request) return Result.ok(null);
      final result = await attemptAsync(() => playFile(path));
      if (request != _request) await _stopAll();
      return result;
    } finally {
      done.complete();
    }
  }

  Future<void> stop() {
    _request++;
    return _stopAll();
  }

  Future<void> _stopAll() async {
    final result = await attemptAsync(stopAll);
    if (result case Error(:final error)) {
      AppLogger.warn('Could not stop the file preview: $error');
    }
  }
}

final audioFilePreviewServiceProvider = Provider<AudioFilePreviewService>((
  ref,
) {
  return AudioFilePreviewService(
    playFile: (path) => audio_api.playFilePreview(
      ctx: ref.read(projectProvider.notifier).dawContext,
      filePath: path,
    ),
    stopAll: () => audio_api.stopAllPreviews(
      ctx: ref.read(projectProvider.notifier).dawContext,
    ),
  );
});

/// Shows the image at [path], or plays the audio file there. Says what it is
/// for when [path] is null or cannot be previewed.
class FilePreview extends StatelessWidget {
  const FilePreview({super.key, required this.path});

  final String? path;

  @override
  Widget build(BuildContext context) {
    final path = this.path;
    final Widget content = switch (path == null
        ? null
        : filePreviewKindOf(path)) {
      FilePreviewKind.image => _ImagePreview(path: path!),
      // Keyed, so another file starts over with its own playback.
      FilePreviewKind.audio => _AudioPreview(key: ValueKey(path), path: path!),
      null => _PreviewMessage(tr('common-file-preview-hint')),
    };
    return ColoredBox(
      color: Theme.of(context).colorScheme.surfaceContainerLow,
      child: Padding(padding: const EdgeInsets.all(12), child: content),
    );
  }
}

class _PreviewMessage extends StatelessWidget {
  const _PreviewMessage(this.message);

  final String message;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Text(
        message,
        textAlign: TextAlign.center,
        style: TextStyle(
          color: Theme.of(context).colorScheme.onSurfaceVariant,
          fontSize: 12,
        ),
      ),
    );
  }
}

class _ImagePreview extends StatelessWidget {
  const _ImagePreview({required this.path});

  final String path;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final ratio = MediaQuery.devicePixelRatioOf(context);
        return Center(
          child: Image(
            // Decoded at the size it is shown, so large photos stay cheap.
            image: ResizeImage(
              FileImage(File(path)),
              width: (constraints.maxWidth * ratio).ceil(),
              height: (constraints.maxHeight * ratio).ceil(),
              policy: ResizeImagePolicy.fit,
            ),
            fit: BoxFit.contain,
            semanticLabel: p.basename(path),
            errorBuilder: (_, _, _) =>
                _PreviewMessage(tr('common-file-preview-failed')),
          ),
        );
      },
    );
  }
}

class _AudioPreview extends ConsumerStatefulWidget {
  const _AudioPreview({super.key, required this.path});

  final String path;

  @override
  ConsumerState<_AudioPreview> createState() => _AudioPreviewState();
}

class _AudioPreviewState extends ConsumerState<_AudioPreview> {
  /// Keeps a double click, or arrow keys passing over files, silent.
  static const _startDelay = Duration(milliseconds: 300);

  // Read up front, since `ref` is gone when the preview is disposed.
  late final AudioFilePreviewService _service;
  late final Timer _start;
  bool _isLoading = false;
  bool _failed = false;

  @override
  void initState() {
    super.initState();
    _service = ref.read(audioFilePreviewServiceProvider);
    _start = Timer(_startDelay, _autoPlay);
  }

  @override
  void dispose() {
    _start.cancel();
    unawaited(_service.stop());
    super.dispose();
  }

  void _autoPlay() {
    // A picker that is closing stays on screen until its animation ends.
    if (ModalRoute.isCurrentOf(context) ?? true) unawaited(_play());
  }

  Future<void> _play() async {
    _start.cancel();
    setState(() {
      _isLoading = true;
      _failed = false;
    });
    final result = await _service.play(widget.path);
    if (!mounted) return;
    setState(() {
      _isLoading = false;
      _failed = result.isErr();
    });
    if (result case Error(:final error)) {
      AppLogger.warn('Could not preview an audio file: $error');
    }
  }

  void _stop() {
    _start.cancel();
    unawaited(_service.stop());
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Center(
      child: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(
              p.basename(widget.path),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(color: colors.onSurface, fontSize: 12),
            ),
            Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                IconButton(
                  tooltip: tr('common-file-preview-play'),
                  onPressed: _isLoading ? null : _play,
                  color: colors.primary,
                  icon: _isLoading
                      ? const SizedBox.square(
                          dimension: 20,
                          child: CircularProgressIndicator(strokeWidth: 2),
                        )
                      : const Icon(Icons.play_arrow),
                ),
                IconButton(
                  tooltip: tr('common-file-preview-stop'),
                  onPressed: _stop,
                  icon: const Icon(Icons.stop),
                ),
              ],
            ),
            Text(
              _failed
                  ? tr('common-file-preview-failed')
                  : tr('common-file-preview-limit'),
              textAlign: TextAlign.center,
              style: TextStyle(
                color: _failed ? colors.error : colors.onSurfaceVariant,
                fontSize: 11,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
