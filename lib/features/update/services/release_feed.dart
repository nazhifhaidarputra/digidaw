import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/update/models/app_release.dart';
import 'package:karbeat/features/update/models/release_version.dart';

/// The GitHub repository the app's releases are published in.
const releaseRepository = 'nazhifhaidarputra/digidaw';

/// Client name sent to GitHub, which refuses requests without one.
const updateUserAgent = 'DigiDAW-updater';

/// A failed update step, with a message for the user.
class UpdateException implements Exception {
  const UpdateException(this.message);

  final String message;

  @override
  String toString() => message;
}

/// Lists the published releases of the app.
abstract interface class ReleaseFeed {
  Future<Result<IList<AppRelease>>> fetch();
}

/// Reads the releases from the GitHub API.
///
/// Every `0.x` version is published as a prerelease, which GitHub's "latest
/// release" leaves out, so the whole list is read and ordered by version.
class GitHubReleaseFeed implements ReleaseFeed {
  GitHubReleaseFeed({HttpClient Function()? client})
    : _client = client ?? HttpClient.new;

  static final releasesUrl = Uri.https(
    'api.github.com',
    '/repos/$releaseRepository/releases',
    {'per_page': '30'},
  );

  /// Largest response read; the list is far smaller.
  static const maxResponseBytes = 8 * 1024 * 1024;

  static const timeout = Duration(seconds: 20);

  final HttpClient Function() _client;

  @override
  Future<Result<IList<AppRelease>>> fetch() async {
    final client = _client()..connectionTimeout = timeout;
    final body = await attemptAsync(() async {
      final request = await client.getUrl(releasesUrl).timeout(timeout);
      request.headers
        ..set(HttpHeaders.acceptHeader, 'application/vnd.github+json')
        ..set(HttpHeaders.userAgentHeader, updateUserAgent)
        ..set('X-GitHub-Api-Version', '2022-11-28');
      final response = await request.close().timeout(timeout);
      if (response.statusCode != HttpStatus.ok) {
        await response.drain<void>();
        throw UpdateException(
          tr('app-update-error-status', {'status': response.statusCode}),
        );
      }
      final bytes = BytesBuilder(copy: false);
      await for (final chunk in response.timeout(timeout)) {
        bytes.add(chunk);
        if (bytes.length > maxResponseBytes) {
          throw UpdateException(tr('app-update-error-response'));
        }
      }
      return utf8.decode(bytes.takeBytes());
    });
    client.close(force: true);
    return body.andThen(parseReleases);
  }
}

/// Parses a GitHub releases list. Drafts, and releases whose tag is not a
/// version, are left out.
Result<IList<AppRelease>> parseReleases(String json) {
  final decoded = attempt<Object?>(() => jsonDecode(json));
  if (decoded case Error<Object?>()) {
    return Result.error(UpdateException(tr('app-update-error-response')));
  }
  final list = decoded.ok();
  if (list is! List<Object?>) {
    return Result.error(UpdateException(tr('app-update-error-response')));
  }
  final releases = <AppRelease>[];
  for (final entry in list) {
    final release = _parseRelease(entry);
    if (release != null) releases.add(release);
  }
  return Result.ok(releases.lock);
}

AppRelease? _parseRelease(Object? entry) {
  if (entry is! Map<String, Object?>) return null;
  if (entry['draft'] == true) return null;
  final tag = entry['tag_name'];
  if (tag is! String) return null;
  final version = ReleaseVersion.tryParse(tag);
  final pageUrl = entry['html_url'];
  final page = Uri.tryParse(
    pageUrl is String
        ? pageUrl
        : 'https://github.com/$releaseRepository/releases/tag/$tag',
  );
  if (version == null || page == null) return null;
  final assets = <ReleaseAsset>[];
  if (entry['assets'] case final List<Object?> list) {
    for (final asset in list) {
      if (asset case {
        'name': final String name,
        'browser_download_url': final String url,
        'size': final int size,
      }) {
        final downloadUrl = Uri.tryParse(url);
        if (downloadUrl != null && downloadUrl.isScheme('https')) {
          assets.add(
            ReleaseAsset(name: name, downloadUrl: downloadUrl, size: size),
          );
        }
      }
    }
  }
  return AppRelease(
    tag: tag,
    version: version,
    page: page,
    assets: assets.lock,
  );
}

/// The newest of [releases] if it is newer than [current].
AppRelease? newerRelease(
  Iterable<AppRelease> releases,
  ReleaseVersion current,
) {
  AppRelease? newest;
  for (final release in releases) {
    if (newest == null || release.version > newest.version) {
      newest = release;
    }
  }
  if (newest == null || !(newest.version > current)) return null;
  return newest;
}
