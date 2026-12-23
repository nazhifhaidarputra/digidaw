import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/setting/models/app_distribution.dart';
import 'package:karbeat/features/update/services/update_package.dart';

const _digest =
    '9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08';

InstallTarget _target({
  String executable = '/opt/digidaw/karbeat',
  String? appImage,
  String package = '/tmp/update/package',
}) => (
  processId: 4242,
  executable: executable,
  appImage: appImage,
  package: package,
);

/// The script a PowerShell command runs.
String _powerShellScript(UpdateCommand command) {
  expect(command.executable, 'powershell.exe');
  final bytes = base64.decode(command.arguments.last);
  final units = [
    for (var index = 0; index < bytes.length; index += 2)
      bytes[index] | bytes[index + 1] << 8,
  ];
  return String.fromCharCodes(units);
}

Future<ProcessResult> _run(UpdateCommand command) =>
    Process.run(command.executable, command.arguments);

/// Id of a process that has already exited.
Future<int> _exitedProcessId() async {
  final process = await Process.start('true', const []);
  await process.exitCode;
  return process.pid;
}

void main() {
  group('release assets', () {
    test('each self-updating package finds its own asset', () {
      const names = {
        AppDistribution.debian: 'digidaw_0.11.0-1_amd64.deb',
        AppDistribution.rpm: 'digidaw-0.11.0-1.x86_64.rpm',
        AppDistribution.appImage: 'DigiDAW-0.11.0-x86_64.AppImage',
        AppDistribution.archive: 'digidaw-0.11.0-linux-x64.tar.gz',
        AppDistribution.windowsInstaller:
            'digidaw-0.11.0-windows-x64-setup.exe',
        AppDistribution.windowsPortable: 'digidaw-0.11.0-windows-x64.zip',
      };
      for (final MapEntry(key: distribution, value: name) in names.entries) {
        expect(canSelfUpdate(distribution), isTrue);
        for (final other in names.entries) {
          expect(
            isUpdateAsset(distribution, other.value),
            other.key == distribution,
            reason: '$distribution and ${other.value}',
          );
        }
        expect(isUpdateAsset(distribution, '$name.sha256'), isFalse);
      }
    });

    test('packages updated another way have no asset', () {
      for (final distribution in [
        AppDistribution.flatpak,
        AppDistribution.snap,
        AppDistribution.chocolatey,
        AppDistribution.scoop,
        AppDistribution.winget,
        AppDistribution.source,
        null,
      ]) {
        expect(canSelfUpdate(distribution), isFalse);
        expect(
          isUpdateAsset(distribution, 'digidaw-0.11.0-linux-x64.tar.gz'),
          isFalse,
        );
        expect(planInstall(distribution, _target()), isNull);
      }
    });
  });

  group('checksums', () {
    test('reads the digest sha256sum writes, in lower case', () {
      expect(parseChecksum('$_digest  file.deb\n', 'file.deb'), _digest);
      expect(parseChecksum('$_digest *file.deb', 'file.deb'), _digest);
      expect(
        parseChecksum('${_digest.toUpperCase()}  file.deb', 'file.deb'),
        _digest,
      );
      expect(parseChecksum(_digest, 'file.deb'), _digest);
    });

    test('picks the line of the file from a list', () {
      const other =
          'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';
      expect(
        parseChecksum('$other  other.rpm\n$_digest  file.deb\n', 'file.deb'),
        _digest,
      );
    });

    test('rejects text without a digest for the file', () {
      expect(parseChecksum('', 'file.deb'), isNull);
      expect(parseChecksum('not a digest  file.deb', 'file.deb'), isNull);
      expect(parseChecksum('${_digest}0  file.deb', 'file.deb'), isNull);
      expect(parseChecksum('$_digest  other.deb', 'file.deb'), isNull);
    });
  });

  group('plans', () {
    test('a .deb is installed as root, then the app starts again', () {
      final plan = planInstall(AppDistribution.debian, _target())!;

      final install = plan.install.single;
      expect(install.executable, 'pkexec');
      expect(install.arguments.first, '/bin/sh');
      expect(install.arguments[2], contains('apt-get install -y "\$1"'));
      expect(install.arguments.last, '/tmp/update/package');
      expect(plan.restart.executable, '/bin/sh');
      expect(plan.restart.arguments.sublist(3), [
        '4242',
        '/opt/digidaw/karbeat',
        '',
        '',
        '',
      ]);
    });

    test('an .rpm goes through the package manager as root', () {
      final plan = planInstall(AppDistribution.rpm, _target())!;

      final install = plan.install.single;
      expect(install.executable, 'pkexec');
      expect(install.arguments[2], contains('dnf install -y "\$1"'));
      expect(install.arguments[2], contains('zypper'));
      expect(install.arguments.last, '/tmp/update/package');
    });

    test('an AppImage needs the path of its image', () {
      expect(planInstall(AppDistribution.appImage, _target()), isNull);

      final plan = planInstall(
        AppDistribution.appImage,
        _target(appImage: '/home/me/Apps/DigiDAW.AppImage'),
      )!;
      expect(plan.install.single.arguments.sublist(3), [
        '/tmp/update/package',
        '/home/me/Apps/DigiDAW.AppImage',
      ]);
      // The image, not the executable inside its mount, is started again.
      expect(plan.restart.arguments[4], '/home/me/Apps/DigiDAW.AppImage');
    });

    test('an archive is staged next to its folder and swapped in later', () {
      final plan = planInstall(
        AppDistribution.archive,
        _target(executable: '/home/me/.local/share/digidaw/karbeat'),
      )!;

      expect(plan.install.single.arguments.sublist(3), [
        '/tmp/update/package',
        '/home/me/.local/share/.digidaw-install.new',
        'karbeat',
      ]);
      expect(plan.restart.arguments.sublist(3), [
        '4242',
        '/home/me/.local/share/digidaw/karbeat',
        '/home/me/.local/share/.digidaw-install.new',
        '/home/me/.local/share/digidaw',
        '/home/me/.local/share/.digidaw-install.old',
      ]);
    });

    test('the Windows installer runs elevated after the app exits', () {
      final plan = planInstall(
        AppDistribution.windowsInstaller,
        _target(
          executable: r'C:\Program Files\DigiDAW\karbeat.exe',
          package: r'C:\Temp\digidaw-0.11.0-windows-x64-setup.exe',
        ),
      )!;

      expect(plan.install, isEmpty);
      final script = _powerShellScript(plan.restart);
      expect(script, contains('Wait-Process -Id 4242'));
      expect(
        script,
        contains(
          r"Start-Process -FilePath 'C:\Temp\digidaw-0.11.0-windows-x64-setup.exe'",
        ),
      );
      expect(script, contains("'/VERYSILENT'"));
      expect(script, contains('-Verb RunAs -Wait'));
      expect(
        script,
        endsWith(
          "Start-Process -FilePath 'C:\\Program Files\\DigiDAW\\karbeat.exe'\n",
        ),
      );
    });

    test('the Windows zip is extracted first and copied in after exit', () {
      final plan = planInstall(
        AppDistribution.windowsPortable,
        _target(
          executable: r"D:\Tools\Bob's DigiDAW\karbeat.exe",
          package: r'C:\Temp\digidaw.zip',
        ),
      )!;

      final extract = _powerShellScript(plan.install.single);
      expect(extract, contains(r"-LiteralPath 'C:\Temp\digidaw.zip'"));
      expect(
        extract,
        contains(r"-DestinationPath 'C:\Temp\digidaw.zip.contents'"),
      );
      expect(extract, contains("'karbeat.exe'"));
      final restart = _powerShellScript(plan.restart);
      // A quote in a path is doubled inside the PowerShell literal.
      expect(restart, contains(r"-Destination 'D:\Tools\Bob''s DigiDAW'"));
      expect(
        restart,
        contains(
          r"Start-Process -FilePath 'D:\Tools\Bob''s DigiDAW\karbeat.exe'",
        ),
      );
    });
  });

  group('Linux scripts', () {
    late Directory root;

    setUp(() async {
      root = await Directory.systemTemp.createTemp('digidaw-update-test');
    });

    tearDown(() async {
      await root.delete(recursive: true);
    });

    /// A program that records that it was started.
    Future<String> launcher() async {
      final file = File('${root.path}/launch.sh');
      await file.writeAsString(
        '#!/bin/sh\necho started > "${root.path}/started"\n',
      );
      await Process.run('chmod', ['+x', file.path]);
      return file.path;
    }

    test('the AppImage is replaced and started again', () async {
      final image = File('${root.path}/DigiDAW.AppImage');
      await image.writeAsString('old');
      final package = File('${root.path}/download.AppImage');
      await package.writeAsString('new');
      final plan = planInstall(
        AppDistribution.appImage,
        _target(appImage: image.path, package: package.path),
      )!;

      final installed = await _run(plan.install.single);

      expect(installed.exitCode, 0, reason: '${installed.stderr}');
      expect(await image.readAsString(), 'new');
      expect((await image.stat()).mode & 0x40, isNonZero);
      expect(File('${image.path}.update').existsSync(), isFalse);
    });

    test('the archive swaps the app folder once the app has exited', () async {
      final folder = Directory('${root.path}/digidaw')..createSync();
      File('${folder.path}/karbeat').writeAsStringSync('old');
      File('${folder.path}/stale.so').writeAsStringSync('old');
      final contents = Directory('${root.path}/contents')..createSync();
      for (final name in ['karbeat', 'install.sh', 'uninstall.sh']) {
        File('${contents.path}/$name').writeAsStringSync('new');
      }
      await Process.run('chmod', ['+x', '${contents.path}/karbeat']);
      final archive = '${root.path}/digidaw-0.11.0-linux-x64.tar.gz';
      await Process.run('tar', ['-czf', archive, '-C', contents.path, '.']);
      final plan = planInstall(
        AppDistribution.archive,
        _target(executable: '${folder.path}/karbeat', package: archive),
      )!;

      final installed = await _run(plan.install.single);
      expect(installed.exitCode, 0, reason: '${installed.stderr}');
      // Nothing changes under the running app.
      expect(File('${folder.path}/karbeat').readAsStringSync(), 'old');
      expect(
        Directory('${root.path}/.digidaw-install.new').existsSync(),
        isTrue,
      );

      final start = await launcher();
      final arguments = [...plan.restart.arguments];
      arguments[3] = '${await _exitedProcessId()}';
      arguments[4] = start;
      final restarted = await Process.run(plan.restart.executable, arguments);

      expect(restarted.exitCode, 0, reason: '${restarted.stderr}');
      expect(File('${folder.path}/karbeat').readAsStringSync(), 'new');
      expect(File('${folder.path}/uninstall.sh').existsSync(), isTrue);
      expect(File('${folder.path}/install.sh').existsSync(), isFalse);
      expect(File('${folder.path}/stale.so').existsSync(), isFalse);
      expect(
        Directory('${root.path}/.digidaw-install.new').existsSync(),
        isFalse,
      );
      expect(
        Directory('${root.path}/.digidaw-install.old').existsSync(),
        isFalse,
      );
      expect(File('${root.path}/started').existsSync(), isTrue);
    });

    test('an archive without the executable fails before exit', () async {
      final contents = Directory('${root.path}/contents')..createSync();
      File('${contents.path}/readme').writeAsStringSync('x');
      final archive = '${root.path}/broken.tar.gz';
      await Process.run('tar', ['-czf', archive, '-C', contents.path, '.']);
      final plan = planInstall(
        AppDistribution.archive,
        _target(executable: '${root.path}/digidaw/karbeat', package: archive),
      )!;

      final installed = await _run(plan.install.single);

      expect(installed.exitCode, isNot(0));
    });

    test('the restart waits for the app to exit', () async {
      final running = await Process.start('sleep', ['0.6']);
      final start = await launcher();
      final plan = planInstall(AppDistribution.debian, _target())!;
      final arguments = [...plan.restart.arguments];
      arguments[3] = '${running.pid}';
      arguments[4] = start;

      final restart = Process.run(plan.restart.executable, arguments);
      await Future<void>.delayed(const Duration(milliseconds: 200));
      expect(File('${root.path}/started').existsSync(), isFalse);

      await running.exitCode;
      expect((await restart).exitCode, 0);
      expect(File('${root.path}/started').existsSync(), isTrue);
    });
  }, skip: Platform.isLinux ? false : 'Runs the Linux shell scripts');
}
