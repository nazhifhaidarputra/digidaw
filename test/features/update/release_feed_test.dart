import 'dart:convert';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/update/models/app_release.dart';
import 'package:karbeat/features/update/models/release_version.dart';
import 'package:karbeat/features/update/services/release_feed.dart';

Map<String, Object?> _release(
  String tag, {
  bool draft = false,
  bool prerelease = true,
  List<Object?>? assets,
}) => {
  'tag_name': tag,
  'draft': draft,
  'prerelease': prerelease,
  'html_url': 'https://github.com/$releaseRepository/releases/tag/$tag',
  'assets':
      assets ??
      [
        {
          'name': 'digidaw-${tag.substring(1)}-linux-x64.tar.gz',
          'browser_download_url': 'https://example.com/$tag.tar.gz',
          'size': 100,
        },
      ],
};

IList<String> _releases(List<Object?> json) =>
    parseReleases(jsonEncode(json)).ok().map((r) => r.tag).toList().lock;

ReleaseVersion _v(String text) => ReleaseVersion.tryParse(text)!;

void main() {
  test('parses releases with their assets and pages', () {
    final releases = parseReleases(jsonEncode([_release('v0.11.0')])).ok();

    expect(releases, hasLength(1));
    final release = releases.single;
    expect(release.tag, 'v0.11.0');
    expect(release.version, _v('0.11.0'));
    expect(
      release.page,
      Uri.parse('https://github.com/$releaseRepository/releases/tag/v0.11.0'),
    );
    expect(release.assets.single.name, 'digidaw-0.11.0-linux-x64.tar.gz');
    expect(release.assets.single.size, 100);
    expect(release.asset('digidaw-0.11.0-linux-x64.tar.gz'), isNotNull);
    expect(release.asset('missing'), isNull);
  });

  test('leaves out drafts and tags that are not versions', () {
    expect(
      _releases([
        _release('v0.12.0', draft: true),
        _release('nightly'),
        {'tag_name': 3},
        'not a release',
        _release('v0.11.0'),
      ]),
      ['v0.11.0'],
    );
  });

  test('keeps prereleases, as every 0.x version is one', () {
    expect(_releases([_release('v0.11.0', prerelease: true)]), ['v0.11.0']);
  });

  test('leaves out malformed and insecure assets', () {
    final release = parseReleases(
      jsonEncode([
        _release(
          'v0.11.0',
          assets: [
            {'name': 'a', 'browser_download_url': 'http://x/a', 'size': 1},
            {'name': 'b', 'browser_download_url': 'https://x/b'},
            {'name': 'c', 'browser_download_url': 'https://x/c', 'size': '1'},
            'd',
            {'name': 'e', 'browser_download_url': 'https://x/e', 'size': 5},
          ],
        ),
      ]),
    ).ok().single;

    expect(release.assets.map((asset) => asset.name), ['e']);
  });

  test('falls back to the tag page when the release has no page', () {
    final json = _release('v0.11.0')..remove('html_url');
    final release = parseReleases(jsonEncode([json])).ok().single;

    expect(release.page.path, '/$releaseRepository/releases/tag/v0.11.0');
  });

  test('rejects a response that is not a release list', () {
    expect(parseReleases('{oops').isErr(), isTrue);
    expect(parseReleases('{"message": "Not Found"}').isErr(), isTrue);
    expect(parseReleases('[]').ok(), isEmpty);
  });

  group('newerRelease', () {
    AppRelease release(String tag) =>
        AppRelease(tag: tag, version: _v(tag), page: Uri());

    test('picks the highest version, whatever the list order', () {
      final releases = [
        release('v0.10.2'),
        release('v0.12.0'),
        release('v0.11.5'),
      ];

      expect(newerRelease(releases, _v('0.10.1'))?.tag, 'v0.12.0');
    });

    test('finds nothing when this copy is current or newer', () {
      final releases = [release('v0.10.1'), release('v0.9.0')];

      expect(newerRelease(releases, _v('0.10.1')), isNull);
      expect(newerRelease(releases, _v('0.11.0')), isNull);
      expect(newerRelease(const [], _v('0.10.1')), isNull);
    });

    test('offers the final release over a prerelease of it', () {
      expect(
        newerRelease([release('v1.0.0')], _v('1.0.0-rc.1'))?.tag,
        'v1.0.0',
      );
      expect(newerRelease([release('v1.0.0-rc.2')], _v('1.0.0')), isNull);
    });
  });
}
