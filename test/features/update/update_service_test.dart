import 'dart:convert';
import 'dart:io';

import 'package:crypto/crypto.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/update/models/app_release.dart';
import 'package:karbeat/features/update/services/update_package.dart';
import 'package:karbeat/features/update/services/update_service.dart';

const _name = 'digidaw-0.11.0-linux-x64.tar.gz';

void main() {
  late HttpServer server;
  late Directory folder;
  late List<int> body;
  late Map<String, String> checksums;
  final service = UpdateService();

  setUp(() async {
    folder = await Directory.systemTemp.createTemp('digidaw-download-test');
    body = List.generate(256 * 1024, (index) => index % 251);
    checksums = {'good': '${sha256.convert(body)}  $_name\n'};
    server = await HttpServer.bind(InternetAddress.loopbackIPv4, 0);
    server.listen((request) async {
      final response = request.response;
      final path = request.uri.path;
      if (path == '/package') {
        response.contentLength = body.length;
        // Several writes, so the download sees several chunks.
        for (var start = 0; start < body.length; start += 16 * 1024) {
          response.add(body.sublist(start, start + 16 * 1024));
          await response.flush();
          await Future<void>.delayed(const Duration(milliseconds: 2));
        }
      } else if (path == '/chunked') {
        response.add(body);
      } else if (path.startsWith('/sum/')) {
        final sum = checksums[path.substring(5)];
        if (sum == null) {
          response.statusCode = HttpStatus.notFound;
        } else {
          response.write(sum);
        }
      } else {
        response.statusCode = HttpStatus.notFound;
      }
      await response.close();
    });
  });

  tearDown(() async {
    await server.close(force: true);
    await folder.delete(recursive: true);
  });

  ReleaseAsset asset(String path, {int? size}) => ReleaseAsset(
    name: path.startsWith('/sum') ? '$_name.sha256' : _name,
    downloadUrl: Uri.parse('http://127.0.0.1:${server.port}$path'),
    size: size ?? body.length,
  );

  List<String> leftovers() =>
      folder.listSync().map((entry) => entry.uri.pathSegments.last).toList();

  test('downloads and verifies the package, reporting progress', () async {
    final progress = <(int, int?)>[];

    final file = await service.download(
      asset('/package'),
      asset('/sum/good'),
      folder,
      onProgress: (received, total) => progress.add((received, total)),
    );

    expect(file.isOk(), isTrue, reason: '$file');
    expect(file.ok().readAsBytesSync(), body);
    expect(leftovers(), [_name]);
    expect(progress.length, greaterThan(1));
    expect(progress.last, (body.length, body.length));
  });

  test('uses the listed size when the server sends none', () async {
    final file = await service.download(
      asset('/chunked'),
      asset('/sum/good'),
      folder,
    );

    expect(file.isOk(), isTrue, reason: '$file');
  });

  test('a file whose digest does not match is deleted', () async {
    checksums['bad'] = '${sha256.convert(utf8.encode('other'))}  $_name';

    final file = await service.download(
      asset('/package'),
      asset('/sum/bad'),
      folder,
    );

    expect(
      file.err().toString(),
      "The downloaded file is damaged: its checksum doesn't match.",
    );
    expect(leftovers(), isEmpty);
  });

  test('a checksum for another file is refused before downloading', () async {
    checksums['other'] = '${sha256.convert(body)}  someone-else.tar.gz';
    var downloaded = false;

    final file = await service.download(
      asset('/package'),
      asset('/sum/other'),
      folder,
      onProgress: (_, _) => downloaded = true,
    );

    expect(file.err().toString(), 'This release has no checksum for $_name.');
    expect(downloaded, isFalse);
  });

  test('a download shorter than the listed size fails', () async {
    final file = await service.download(
      asset('/chunked', size: body.length + 1),
      asset('/sum/good'),
      folder,
    );

    expect(
      file.err().toString(),
      'The download stopped before the whole file arrived.',
    );
    expect(leftovers(), isEmpty);
  });

  test('a missing file reports the server status', () async {
    final file = await service.download(
      asset('/missing'),
      asset('/sum/good'),
      folder,
    );

    expect(
      file.err().toString(),
      'The update server replied with status 404.',
    );
  });

  test('a cancelled download stops and leaves nothing behind', () async {
    final cancellation = DownloadCancellation();

    final file = await service.download(
      asset('/package'),
      asset('/sum/good'),
      folder,
      cancellation: cancellation,
      onProgress: (_, _) => cancellation.cancel(),
    );

    expect(cancellation.isCancelled, isTrue);
    expect(file.err().toString(), 'The download was cancelled.');
    expect(leftovers(), isEmpty);
  });

  test(
    'install runs each step and stops at the first that fails',
    () async {
      final marker = '${folder.path}/ran';
      final plan = InstallPlan(
        install: [
          (executable: '/bin/sh', arguments: ['-c', 'exit 0']),
          (executable: '/bin/sh', arguments: ['-c', 'exit 3']),
          (executable: '/bin/sh', arguments: ['-c', 'touch "$marker"']),
        ],
        restart: (executable: 'true', arguments: const []),
      );

      final installed = await service.install(plan);

      expect(
        installed.err().toString(),
        'The installer stopped with exit code 3.',
      );
      expect(File(marker).existsSync(), isFalse);
      expect(
        (await service.install(
          InstallPlan(install: const [], restart: plan.restart),
        )).isOk(),
        isTrue,
      );
    },
    skip: Platform.isWindows ? 'Uses /bin/sh' : false,
  );
}
