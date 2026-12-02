/// How this copy of the app was packaged.
///
/// Each package writes its marker, one of the names in [fromMarker], to a
/// `distribution` file next to the executable. Flatpak and Snap are also
/// recognised from their sandbox environment.
enum AppDistribution {
  debian,
  rpm,
  appImage,
  archive,
  flatpak,
  snap,
  windowsInstaller,
  windowsPortable,
  chocolatey,
  scoop,
  winget,

  /// No package: built from the source tree.
  source;

  /// The distribution a marker names, or null for a marker this version does
  /// not know.
  static AppDistribution? fromMarker(String marker) =>
      switch (marker.trim().toLowerCase()) {
        'deb' => debian,
        'rpm' => rpm,
        'appimage' => appImage,
        'archive' => archive,
        'flatpak' => flatpak,
        'snap' => snap,
        'windows-installer' => windowsInstaller,
        'windows-zip' => windowsPortable,
        'choco' || 'chocolatey' => chocolatey,
        'scoop' => scoop,
        'winget' => winget,
        'source' => source,
        _ => null,
      };
}

/// The distribution of this copy, with the marker it was read from; [kind] is
/// null when a newer package wrote a marker this version does not know.
typedef AppDistributionInfo = ({AppDistribution? kind, String marker});
