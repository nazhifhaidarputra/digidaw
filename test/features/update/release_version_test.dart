import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/update/models/release_version.dart';

ReleaseVersion _v(String text) => ReleaseVersion.tryParse(text)!;

void main() {
  test('parses versions with or without a leading v', () {
    expect(_v('0.10.1'), _v('v0.10.1'));
    expect(_v('1.2.3').toString(), '1.2.3');
    expect(_v('v1.0.0-beta.2').toString(), '1.0.0-beta.2');
    expect(_v('1.0.0-rc.1+build.7').toString(), '1.0.0-rc.1');
    expect(_v(' 2.0.0 ').major, 2);
  });

  test('rejects text that is not a semantic version', () {
    for (final text in [
      '',
      'latest',
      '1.0',
      '1.0.0.0',
      '01.0.0',
      '1.0.0-',
      'v',
      'version-1.0.0',
    ]) {
      expect(ReleaseVersion.tryParse(text), isNull, reason: text);
    }
  });

  test('orders by major, minor, then patch, numerically', () {
    expect(_v('0.10.0') > _v('0.9.9'), isTrue);
    expect(_v('1.0.0') > _v('0.99.99'), isTrue);
    expect(_v('0.10.2') > _v('0.10.1'), isTrue);
    expect(_v('0.10.1') > _v('0.10.1'), isFalse);
    expect(_v('0.10.1').compareTo(_v('v0.10.1')), 0);
  });

  test('a final release outranks its prereleases', () {
    expect(_v('1.0.0') > _v('1.0.0-rc.1'), isTrue);
    expect(_v('1.0.0-rc.1') > _v('1.0.0'), isFalse);
    expect(_v('1.0.0-rc.1') > _v('0.9.0'), isTrue);
  });

  test('orders prereleases by the Semantic Versioning rules', () {
    // The example order from the specification.
    final ordered = [
      '1.0.0-alpha',
      '1.0.0-alpha.1',
      '1.0.0-alpha.beta',
      '1.0.0-beta',
      '1.0.0-beta.2',
      '1.0.0-beta.11',
      '1.0.0-rc.1',
      '1.0.0',
    ].map(_v).toList();
    final shuffled = [...ordered.reversed]..sort();
    expect(shuffled, ordered);
  });
}
