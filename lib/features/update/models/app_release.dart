import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:karbeat/features/update/models/release_version.dart';

part 'app_release.freezed.dart';

/// A file attached to a release.
@freezed
abstract class ReleaseAsset with _$ReleaseAsset {
  const factory ReleaseAsset({
    required String name,
    required Uri downloadUrl,

    /// Size in bytes, as the release lists it.
    required int size,
  }) = _ReleaseAsset;
}

/// A published release of the app.
@freezed
abstract class AppRelease with _$AppRelease {
  const AppRelease._();

  const factory AppRelease({
    /// The release's tag, such as `v0.11.0`.
    required String tag,
    required ReleaseVersion version,

    /// The release's web page.
    required Uri page,
    @Default(IListConst([])) IList<ReleaseAsset> assets,
  }) = _AppRelease;

  /// The asset called [name], if the release has one.
  ReleaseAsset? asset(String name) {
    for (final asset in assets) {
      if (asset.name == name) return asset;
    }
    return null;
  }
}
