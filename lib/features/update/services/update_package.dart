import 'dart:convert';

import 'package:karbeat/features/setting/models/app_distribution.dart';

/// A program and its arguments.
typedef UpdateCommand = ({String executable, List<String> arguments});

/// How a downloaded package is installed and the app restarted.
class InstallPlan {
  const InstallPlan({required this.install, required this.restart});

  /// Run in order while the app is still open; each must exit with 0.
  final List<UpdateCommand> install;

  /// Started detached just before the app quits: it waits for the app to
  /// exit, finishes the install and starts the new version.
  final UpdateCommand restart;
}

/// What an install plan works on.
typedef InstallTarget = ({
  /// Id of this process, which the restart waits to end.
  int processId,

  /// Path of the running executable.
  String executable,

  /// Path of the AppImage this copy runs from, if any.
  String? appImage,

  /// Path of the downloaded, verified package.
  String package,
});

/// Whether a copy installed as [distribution] can update itself.
bool canSelfUpdate(AppDistribution? distribution) =>
    _assetSuffix(distribution) != null;

/// Whether [name] is the release asset that updates a copy installed as
/// [distribution].
bool isUpdateAsset(AppDistribution? distribution, String name) {
  final suffix = _assetSuffix(distribution);
  return suffix != null && name.endsWith(suffix);
}

/// The end of the name of the release asset for [distribution], as the
/// release workflow names its packages; null for packages that are updated
/// another way.
String? _assetSuffix(AppDistribution? distribution) => switch (distribution) {
  AppDistribution.debian => '_amd64.deb',
  AppDistribution.rpm => '.x86_64.rpm',
  AppDistribution.appImage => '-x86_64.AppImage',
  AppDistribution.archive => '-linux-x64.tar.gz',
  AppDistribution.windowsInstaller => '-windows-x64-setup.exe',
  AppDistribution.windowsPortable => '-windows-x64.zip',
  AppDistribution.flatpak ||
  AppDistribution.snap ||
  AppDistribution.chocolatey ||
  AppDistribution.scoop ||
  AppDistribution.winget ||
  AppDistribution.source ||
  null => null,
};

final _sha256 = RegExp(r'^[0-9a-fA-F]{64}$');

/// The SHA-256 digest a `.sha256` file gives for [fileName], in lower case,
/// or null when the file does not hold one for it.
///
/// The file is in the format `sha256sum` writes: the digest, then
/// optionally the file name, with a `*` before it in binary mode.
String? parseChecksum(String text, String fileName) {
  for (final line in const LineSplitter().convert(text)) {
    final fields = line.trim().split(RegExp(r'\s+'));
    if (fields.isEmpty || !_sha256.hasMatch(fields.first)) continue;
    if (fields.length > 1) {
      final name = fields.sublist(1).join(' ');
      if (name != fileName && name != '*$fileName') continue;
    }
    return fields.first.toLowerCase();
  }
  return null;
}

/// How to install the package in [target] for a copy installed as
/// [distribution], or null when that copy cannot update itself.
InstallPlan? planInstall(AppDistribution? distribution, InstallTarget target) {
  switch (distribution) {
    case AppDistribution.debian:
      return InstallPlan(
        install: [_asRoot(_aptInstall, target.package)],
        restart: _linuxRestart(target),
      );
    case AppDistribution.rpm:
      return InstallPlan(
        install: [_asRoot(_rpmInstall, target.package)],
        restart: _linuxRestart(target),
      );
    case AppDistribution.appImage:
      final appImage = target.appImage;
      if (appImage == null) return null;
      return InstallPlan(
        install: [
          _shell(_replaceFile, [target.package, appImage]),
        ],
        restart: _linuxRestart(target, start: appImage),
      );
    case AppDistribution.archive:
      final (folder, name) = _split(target.executable, '/');
      final (parent, base) = _split(folder, '/');
      final staging = '$parent/.$base-install.new';
      return InstallPlan(
        install: [
          _shell(_extractArchive, [target.package, staging, name]),
        ],
        restart: _linuxRestart(
          target,
          staging: staging,
          folder: folder,
          old: '$parent/.$base-install.old',
        ),
      );
    case AppDistribution.windowsInstaller:
      return InstallPlan(
        install: const [],
        restart: _powerShell('''
Wait-Process -Id ${target.processId} -ErrorAction SilentlyContinue
Start-Process -FilePath ${_quote(target.package)} -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-' -Verb RunAs -Wait -ErrorAction SilentlyContinue
Start-Process -FilePath ${_quote(target.executable)}
'''),
      );
    case AppDistribution.windowsPortable:
      final (folder, name) = _split(target.executable, r'\');
      final staging = '${target.package}.contents';
      return InstallPlan(
        install: [
          _powerShell('''
\$ErrorActionPreference = 'Stop'
Remove-Item -LiteralPath ${_quote(staging)} -Recurse -Force -ErrorAction SilentlyContinue
Expand-Archive -LiteralPath ${_quote(target.package)} -DestinationPath ${_quote(staging)} -Force
if (-not (Test-Path -LiteralPath (Join-Path ${_quote(staging)} ${_quote(name)}))) { exit 1 }
'''),
        ],
        restart: _powerShell('''
Wait-Process -Id ${target.processId} -ErrorAction SilentlyContinue
try {
  Copy-Item -Path (Join-Path ${_quote(staging)} '*') -Destination ${_quote(folder)} -Recurse -Force
} finally {
  Remove-Item -LiteralPath ${_quote(staging)} -Recurse -Force -ErrorAction SilentlyContinue
}
Start-Process -FilePath ${_quote(target.executable)}
'''),
      );
    case AppDistribution.flatpak ||
        AppDistribution.snap ||
        AppDistribution.chocolatey ||
        AppDistribution.scoop ||
        AppDistribution.winget ||
        AppDistribution.source ||
        null:
      return null;
  }
}

/// Installs the `.deb` in `$1` with its dependencies.
const _aptInstall = r'''
if command -v apt-get >/dev/null 2>&1; then
  exec apt-get install -y "$1"
fi
exec dpkg -i "$1"
''';

/// Installs the `.rpm` in `$1` with the distribution's package manager.
const _rpmInstall = r'''
if command -v dnf >/dev/null 2>&1; then
  exec dnf install -y "$1"
elif command -v zypper >/dev/null 2>&1; then
  exec zypper --non-interactive install --allow-unsigned-rpm "$1"
fi
exec rpm -U --replacepkgs "$1"
''';

/// Puts the file `$1` in place of `$2`, executable. The rename keeps the
/// running image's file open until the app exits.
const _replaceFile =
    r'install -m 755 "$1" "$2.update" && mv -f "$2.update" "$2"';

/// Extracts the archive `$1` into the empty folder `$2`, which must then
/// hold the executable `$3`.
const _extractArchive =
    r'rm -rf "$2" && mkdir -p "$2" && tar -xzf "$1" -C "$2" && test -x "$2/$3"';

/// Waits for process `$1` to exit; then, when `$3` names a folder, swaps it
/// in for `$4`, keeping the old one at `$5` until the swap succeeded, and
/// starts `$2`. The old app keeps its files until it has exited.
const _restartScript = r'''
while kill -0 "$1" 2>/dev/null; do sleep 0.2; done
if [ -n "$3" ] && [ -d "$3" ]; then
  rm -rf "$5"
  if mv "$4" "$5"; then
    if mv "$3" "$4"; then
      rm -f "$4/install.sh"
      rm -rf "$5"
    else
      mv "$5" "$4"
    fi
  fi
fi
exec "$2"
''';

UpdateCommand _shell(String script, List<String> arguments) =>
    (executable: '/bin/sh', arguments: ['-c', script, 'sh', ...arguments]);

/// [script] run as root, after the desktop asks for the password.
UpdateCommand _asRoot(String script, String package) =>
    (executable: 'pkexec', arguments: ['/bin/sh', '-c', script, 'sh', package]);

UpdateCommand _linuxRestart(
  InstallTarget target, {
  String? start,
  String staging = '',
  String folder = '',
  String old = '',
}) => _shell(_restartScript, [
  '${target.processId}',
  start ?? target.executable,
  staging,
  folder,
  old,
]);

UpdateCommand _powerShell(String script) => (
  executable: 'powershell.exe',
  arguments: [
    '-NoProfile',
    '-NonInteractive',
    '-ExecutionPolicy',
    'Bypass',
    '-WindowStyle',
    'Hidden',
    '-EncodedCommand',
    _encodePowerShell(script),
  ],
);

/// PowerShell's `-EncodedCommand` form: Base64 of the UTF-16LE text, which
/// needs no quoting on the command line.
String _encodePowerShell(String script) {
  final bytes = <int>[];
  for (final unit in script.codeUnits) {
    bytes
      ..add(unit & 0xFF)
      ..add(unit >> 8);
  }
  return base64.encode(bytes);
}

/// [text] as a PowerShell literal string.
String _quote(String text) => "'${text.replaceAll("'", "''")}'";

/// The folder and the name of [path].
(String, String) _split(String path, String separator) {
  final index = path.lastIndexOf(separator);
  if (index <= 0) return (separator, path.substring(index + 1));
  return (path.substring(0, index), path.substring(index + 1));
}
