import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:freezed_annotation/freezed_annotation.dart';

part 'release_version.freezed.dart';

/// A semantic version, such as `0.10.1` or `1.0.0-beta.2`, ordered by the
/// Semantic Versioning precedence rules. Build metadata after `+` is ignored.
@freezed
abstract class ReleaseVersion
    with _$ReleaseVersion
    implements Comparable<ReleaseVersion> {
  const ReleaseVersion._();

  const factory ReleaseVersion({
    required int major,
    required int minor,
    required int patch,

    /// Dot-separated prerelease identifiers; empty for a final release.
    @Default(IListConst([])) IList<String> prerelease,
  }) = _ReleaseVersion;

  static final _pattern = RegExp(
    r'^v?(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)'
    r'(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?'
    r'(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$',
  );

  /// The version [text] names, with or without a leading `v`, or null when
  /// it is not a semantic version.
  static ReleaseVersion? tryParse(String text) {
    final match = _pattern.firstMatch(text.trim());
    if (match == null) return null;
    final major = int.tryParse(match.group(1) ?? '');
    final minor = int.tryParse(match.group(2) ?? '');
    final patch = int.tryParse(match.group(3) ?? '');
    if (major == null || minor == null || patch == null) return null;
    final prerelease = match.group(4);
    return ReleaseVersion(
      major: major,
      minor: minor,
      patch: patch,
      prerelease: prerelease == null
          ? const IListConst([])
          : prerelease.split('.').lock,
    );
  }

  bool get isPrerelease => prerelease.isNotEmpty;

  bool operator >(ReleaseVersion other) => compareTo(other) > 0;

  @override
  int compareTo(ReleaseVersion other) {
    final core = major != other.major
        ? major.compareTo(other.major)
        : minor != other.minor
        ? minor.compareTo(other.minor)
        : patch.compareTo(other.patch);
    if (core != 0) return core;
    // A final release outranks its prereleases.
    if (prerelease.isEmpty && other.prerelease.isEmpty) return 0;
    if (prerelease.isEmpty) return 1;
    if (other.prerelease.isEmpty) return -1;
    final shared = prerelease.length < other.prerelease.length
        ? prerelease.length
        : other.prerelease.length;
    for (var index = 0; index < shared; index++) {
      final order = _compareIdentifier(
        prerelease[index],
        other.prerelease[index],
      );
      if (order != 0) return order;
    }
    return prerelease.length.compareTo(other.prerelease.length);
  }

  /// Numeric identifiers compare as numbers and rank below text ones.
  static int _compareIdentifier(String a, String b) {
    final numberA = int.tryParse(a);
    final numberB = int.tryParse(b);
    return switch ((numberA, numberB)) {
      (final x?, final y?) => x.compareTo(y),
      (_?, null) => -1,
      (null, _?) => 1,
      (null, null) => a.compareTo(b),
    };
  }

  @override
  String toString() =>
      '$major.$minor.$patch${isPrerelease ? '-${prerelease.join('.')}' : ''}';
}
