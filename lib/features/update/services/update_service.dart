import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:crypto/crypto.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/update/models/app_release.dart';
import 'package:karbeat/features/update/services/release_feed.dart';
import 'package:karbeat/features/update/services/update_package.dart';

/// Reports download progress: bytes received and the total, if known.
typedef DownloadProgress = void Function(int received, int? total);

/// Lets a running download be stopped.
class DownloadCancellation {
  bool _cancelled = false;
  HttpClient? _client;

  bool get isCancelled => _cancelled;

  void cancel() {
    _cancelled = true;
    _client?.close(force: true);
  }
}

/// Downloads, verifies and installs a release package.
class UpdateService {
  UpdateService({HttpClient Function()? client})
    : _client = client ?? HttpClient.new;

  static const timeout = Duration(seconds: 30);

  /// Largest checksum file read; a real one is under 200 bytes.
  static const maxChecksumBytes = 64 * 1024;

  final HttpClient Function() _client;

  /// Downloads [asset] into [folder] and checks it against the SHA-256
  /// digest in [checksum]. A file that does not match is deleted.
  Future<Result<File>> download(
    ReleaseAsset asset,
    ReleaseAsset checksum,
    Directory folder, {
    DownloadProgress? onProgress,
    DownloadCancellation? cancellation,
  }) async {
    final client = _client()..connectionTimeout = timeout;
    cancellation?._client = client;
    final target = File('${folder.path}${Platform.pathSeparator}${asset.name}');
    final partial = File('${target.path}.part');
    final result = await attemptAsync(() async {
      final digestText = utf8.decode(
        await _fetch(client, checksum.downloadUrl, maxBytes: maxChecksumBytes),
      );
      final expected = parseChecksum(digestText, asset.name);
      if (expected == null) {
        throw UpdateException(
          tr('app-update-error-no-checksum', {'file': asset.name}),
        );
      }
      await folder.create(recursive: true);
      await _save(
        client,
        asset,
        partial,
        onProgress: onProgress,
        cancellation: cancellation,
      );
      final actual = await sha256.bind(partial.openRead()).first;
      if (actual.toString() != expected) {
        throw UpdateException(tr('app-update-error-checksum'));
      }
      if (await target.exists()) await target.delete();
      return partial.rename(target.path);
    });
    client.close(force: true);
    if (result.isErr() && await partial.exists()) {
      await attemptAsync(() => partial.delete());
    }
    if (result.isErr() && (cancellation?.isCancelled ?? false)) {
      return Result.error(UpdateException(tr('app-update-error-cancelled')));
    }
    return result;
  }

  /// Runs the install steps of [plan] in order, stopping at the first that
  /// fails.
  Future<Result<void>> install(InstallPlan plan) async {
    for (final command in plan.install) {
      final run = await attemptAsync(
        () => Process.run(command.executable, command.arguments),
      );
      switch (run) {
        case Ok(:final value) when value.exitCode == 0:
          continue;
        case Ok(:final value):
          return Result.error(
            UpdateException(
              tr('app-update-error-install', {'code': value.exitCode}),
            ),
          );
        case Error(:final error):
          return Result.error(error);
      }
    }
    return const Ok(null);
  }

  /// Starts the restart step of [plan], which outlives this process.
  Future<Result<void>> startRestart(InstallPlan plan) {
    return attemptAsync(() async {
      await Process.start(
        plan.restart.executable,
        plan.restart.arguments,
        mode: ProcessStartMode.detached,
      );
    });
  }

  Future<List<int>> _fetch(
    HttpClient client,
    Uri url, {
    required int maxBytes,
  }) async {
    final response = await _get(client, url);
    final bytes = BytesBuilder(copy: false);
    await for (final chunk in response.timeout(timeout)) {
      bytes.add(chunk);
      if (bytes.length > maxBytes) {
        throw UpdateException(tr('app-update-error-response'));
      }
    }
    return bytes.takeBytes();
  }

  Future<void> _save(
    HttpClient client,
    ReleaseAsset asset,
    File file, {
    DownloadProgress? onProgress,
    DownloadCancellation? cancellation,
  }) async {
    final response = await _get(client, asset.downloadUrl);
    final total = response.contentLength >= 0
        ? response.contentLength
        : asset.size;
    final sink = file.openWrite();
    var received = 0;
    try {
      await for (final chunk in response.timeout(timeout)) {
        if (cancellation?.isCancelled ?? false) {
          throw UpdateException(tr('app-update-error-cancelled'));
        }
        sink.add(chunk);
        received += chunk.length;
        onProgress?.call(received, total > 0 ? total : null);
      }
    } finally {
      await sink.close();
    }
    if (total > 0 && received != total) {
      throw UpdateException(tr('app-update-error-download-size'));
    }
  }

  Future<HttpClientResponse> _get(HttpClient client, Uri url) async {
    final request = await client.getUrl(url).timeout(timeout);
    request.headers.set(HttpHeaders.userAgentHeader, updateUserAgent);
    final response = await request.close().timeout(timeout);
    if (response.statusCode != HttpStatus.ok) {
      await response.drain<void>();
      throw UpdateException(
        tr('app-update-error-status', {'status': response.statusCode}),
      );
    }
    return response;
  }
}
