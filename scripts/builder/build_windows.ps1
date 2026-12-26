# Builds the Windows release and packages it into dist\:
#
#   digidaw-<version>-windows-x64-setup.exe   installer into Program Files\DigiDAW
#   digidaw-<version>-windows-x64.zip         the same bundle, to run without installing
#
# each with a .sha256 next to it. The bundle carries the Visual C++ runtime DLLs, so it runs on a
# Windows without the Visual C++ Redistributable. The installer needs Inno Setup 6; without it only
# the zip is built, unless -RequireInstaller is given (as the release workflow does).
#
# -Jobs N runs at most N parallel build jobs in vcpkg, Cargo and MSBuild. Without it, each tool
# uses every CPU core.
param(
    [switch]$RequireInstaller,
    [ValidateRange(1, [int]::MaxValue)]
    [int]$Jobs
)

$ErrorActionPreference = "Stop"

# The paths below (rust\, build\, dist\) are relative to the repository root.
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
Set-Location $RepoRoot

# Each tool takes the limit its own way: VCPKG_MAX_CONCURRENCY for vcpkg, --jobs for cargo install,
# CARGO_BUILD_JOBS for the cargo build that cargokit runs inside `flutter build`, and
# CMAKE_BUILD_PARALLEL_LEVEL for the `cmake --build` (MSBuild) that `flutter build` runs.
$JobsArgs = @()
if ($Jobs) {
    $JobsArgs = @("--jobs", $Jobs)
    Write-Host "==> [Windows Build] Building with at most $Jobs parallel jobs." -ForegroundColor Cyan
}

# Windows PowerShell does not stop on a failing native command, so check each exit code.
function Assert-LastExitCode([string]$Step) {
    if ($LASTEXITCODE -ne 0) {
        Write-Host "ERROR: $Step failed with exit code $LASTEXITCODE." -ForegroundColor Red
        exit $LASTEXITCODE
    }
}

Write-Host "==> [Windows Build] Checking dependencies..." -ForegroundColor Cyan

# Ensure required CLI tools exist
if (-not (Get-Command flutter -ErrorAction SilentlyContinue)) {
    Write-Error "Flutter is not installed or not in PATH. Aborting."
}
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "Rust/Cargo is not installed or not in PATH. Aborting."
}
if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) {
    Write-Error "rustup is required to verify the Windows MSVC target. Install rustup and add it to PATH."
}

$vswherePath = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
$hasMsvc = [bool](Get-Command cl.exe -ErrorAction SilentlyContinue)
if (-not $hasMsvc -and (Test-Path -LiteralPath $vswherePath)) {
    $visualStudioPath = & $vswherePath -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    $hasMsvc = -not [string]::IsNullOrWhiteSpace($visualStudioPath)
}
if (-not $hasMsvc) {
    Write-Error "MSVC x64 build tools are required. Install Visual Studio Build Tools with 'Desktop development with C++'."
}

if (-not (Get-Command clang.exe -ErrorAction SilentlyContinue)) {
    Write-Error "LLVM/Clang is required by CPAL's ASIO bindings. Install LLVM and add clang.exe to PATH."
}

$libclangCandidates = @()
if ($env:LIBCLANG_PATH) {
    $libclangCandidates += (Join-Path $env:LIBCLANG_PATH "libclang.dll")
}
$clangCommand = Get-Command clang.exe -ErrorAction SilentlyContinue
if ($clangCommand) {
    $libclangCandidates += (Join-Path (Split-Path -Parent $clangCommand.Source) "libclang.dll")
    $libclangCandidates += (Join-Path (Split-Path -Parent (Split-Path -Parent $clangCommand.Source)) "bin\libclang.dll")
}
if (-not ($libclangCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1)) {
    Write-Error "libclang.dll was not found. Set LIBCLANG_PATH to the LLVM bin directory before building ASIO support."
}

$installedRustTargets = rustup target list --installed
if ($LASTEXITCODE -ne 0 -or $installedRustTargets -notcontains "x86_64-pc-windows-msvc") {
    Write-Error "Rust target x86_64-pc-windows-msvc is required. Run: rustup target add x86_64-pc-windows-msvc"
}

# Rubber Band comes from vcpkg (see rust/vcpkg.json)
$VCPKG_ROOT = $env:VCPKG_ROOT
if (-not $VCPKG_ROOT) {
    # Try to find it in common locations if not set in env
    $vcpkgCommand = Get-Command vcpkg.exe -ErrorAction SilentlyContinue
    if (Test-Path "$env:USERPROFILE\vcpkg\vcpkg.exe") {
        $VCPKG_ROOT = "$env:USERPROFILE\vcpkg"
    } elseif (Test-Path "C:\vcpkg\vcpkg.exe") {
        $VCPKG_ROOT = "C:\vcpkg"
    } elseif ($vcpkgCommand) {
        $VCPKG_ROOT = Split-Path -Parent $vcpkgCommand.Source
    }
}
if (-not ($VCPKG_ROOT -and (Test-Path "$VCPKG_ROOT\vcpkg.exe"))) {
    Write-Error "vcpkg is required to build Rubber Band. Install vcpkg and set VCPKG_ROOT."
}

# karbeat-rb/build.rs links and generates bindings from rust\vcpkg_installed\x64-windows, so
# install the manifest in rust\vcpkg.json there (not into vcpkg's classic-mode tree).
Write-Host "==> [Windows Build] Installing rubberband with vcpkg ($VCPKG_ROOT)..." -ForegroundColor Cyan
if ($Jobs) {
    $env:VCPKG_MAX_CONCURRENCY = $Jobs
}
$RustDir = Join-Path $RepoRoot "rust"
& "$VCPKG_ROOT\vcpkg.exe" install --triplet x64-windows "--x-manifest-root=$RustDir" "--x-install-root=$RustDir\vcpkg_installed"
Assert-LastExitCode "vcpkg install"

# Install FRB codegen if missing. Keep it on the same version as the flutter_rust_bridge crate.
$FrbVersion = "2.12.0"
if (-not (Get-Command flutter_rust_bridge_codegen -ErrorAction SilentlyContinue)) {
    Write-Host "==> Installing flutter_rust_bridge_codegen $FrbVersion..." -ForegroundColor Yellow
    cargo install flutter_rust_bridge_codegen --version $FrbVersion --locked @JobsArgs
    Assert-LastExitCode "cargo install flutter_rust_bridge_codegen"
}

# asio-sys (CPAL's ASIO backend) downloads the ASIO SDK into %TEMP%\asio_sdk, or uses
# CPAL_ASIO_DIR, and puts only its host, common and host\pc folders on the include path. Current
# SDKs include their headers from the SDK root (`#include "host/pc/asiolist.h"`), so add the root
# for both cl.exe (through CL) and asio-sys's bindgen run. asio-sys is built by the codegen's
# cargo-expand and again by `flutter build`, so these stay set for both.
$AsioSdkDir = if ($env:CPAL_ASIO_DIR) { $env:CPAL_ASIO_DIR } else { Join-Path ([IO.Path]::GetTempPath()) "asio_sdk" }
$env:CL = (@($env:CL, "/I`"$AsioSdkDir`"") | Where-Object { $_ }) -join " "
# bindgen parses the SDK as C++ with the libclang from LIBCLANG_PATH, and a newer MSVC STL than that
# Clang stops on a static_assert ("STL1000: Unexpected compiler version"). bindgen only reads the
# headers and nothing is compiled with that Clang, so the STL's own escape hatch is safe here.
$env:BINDGEN_EXTRA_CLANG_ARGS = (@(
    $env:BINDGEN_EXTRA_CLANG_ARGS,
    "`"-I$AsioSdkDir`"",
    "-D_ALLOW_COMPILER_AND_STL_VERSION_MISMATCH"
) | Where-Object { $_ }) -join " "

Write-Host "==> [Windows Build] Running Flutter Rust Bridge Codegen..." -ForegroundColor Cyan
# The codegen runs cargo-expand, whose rustc wrapper sets RUSTC_BOOTSTRAP only when it sees
# -Zunpretty=expanded among its arguments. The bridge crate's rustc command line is longer than
# Windows allows, so cargo passes it in an @argfile, the wrapper misses the flag, and stable
# rustc rejects -Z. Setting RUSTC_BOOTSTRAP here makes cargo-expand skip the wrapper. It is
# cleared afterwards so the release build runs on plain stable.
$env:RUSTC_BOOTSTRAP = "1"
flutter_rust_bridge_codegen generate
Remove-Item Env:RUSTC_BOOTSTRAP
Assert-LastExitCode "flutter_rust_bridge_codegen generate"

Write-Host "==> [Windows Build] Fetching Flutter dependencies..." -ForegroundColor Cyan
flutter pub get
Assert-LastExitCode "flutter pub get"

Write-Host "==> [Windows Build] Compiling Flutter Windows Release..." -ForegroundColor Cyan
if ($Jobs) {
    $env:CARGO_BUILD_JOBS = $Jobs
    $env:CMAKE_BUILD_PARALLEL_LEVEL = $Jobs
}
flutter build windows --release
Assert-LastExitCode "flutter build windows"

$BuildDir = Join-Path $RepoRoot "build\windows\x64\runner\Release"
$DistDir = Join-Path $RepoRoot "dist"
if (-not (Test-Path $DistDir)) {
    New-Item -ItemType Directory -Path $DistDir | Out-Null
}

# A build folder from before the executable was renamed still holds the old one, which would be
# packaged with the new one.
Remove-Item -LiteralPath (Join-Path $BuildDir "karbeat.exe") -Force -ErrorAction SilentlyContinue

# The vcpkg DLLs (rubberband and its dependencies) are installed next to the exe by
# windows/runner/CMakeLists.txt. The Visual C++ runtime is added here, app-locally, from the
# redistributable folder of the Visual Studio that built the app, so the versions match.
Write-Host "==> [Windows Build] Bundling the Visual C++ runtime..." -ForegroundColor Cyan
$RedistRoot = $env:VCToolsRedistDir
if (-not $RedistRoot -and (Test-Path -LiteralPath $vswherePath)) {
    $visualStudioPath = & $vswherePath -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    $msvcRedist = Join-Path $visualStudioPath "VC\Redist\MSVC"
    if (Test-Path -LiteralPath $msvcRedist) {
        $RedistRoot = Get-ChildItem -LiteralPath $msvcRedist -Directory |
            Where-Object { $_.Name -match '^\d+(\.\d+)+$' } |
            Sort-Object { [version]$_.Name } -Descending |
            Select-Object -First 1 -ExpandProperty FullName
    }
}
$CrtDir = if ($RedistRoot) {
    Get-ChildItem -LiteralPath (Join-Path $RedistRoot "x64") -Directory -Filter "Microsoft.VC*.CRT" -ErrorAction SilentlyContinue |
        Sort-Object Name -Descending |
        Select-Object -First 1 -ExpandProperty FullName
}
if (-not $CrtDir) {
    Write-Error "The Visual C++ runtime redistributable (x64\Microsoft.VC*.CRT) was not found. Install the MSVC build tools with Visual Studio."
}
Copy-Item -Path (Join-Path $CrtDir "*.dll") -Destination $BuildDir -Force
Write-Host "    Copied the runtime from $CrtDir"

$Version = (Select-String -Path (Join-Path $RepoRoot "pubspec.yaml") -Pattern '^version:\s*([^\s+]+)').Matches[0].Groups[1].Value
if (-not $Version) {
    Write-Error "Could not read the version from pubspec.yaml."
}

# Writes a checksum in the format `sha256sum -c` reads, without a BOM or CRLF.
function Write-Checksum([string]$File) {
    $hash = (Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash.ToLower()
    $name = Split-Path -Leaf $File
    [IO.File]::WriteAllText("$File.sha256", "$hash  $name`n")
}

Get-ChildItem -LiteralPath $DistDir -Filter "digidaw-*-windows-x64*" | Remove-Item -Force

# The app reads its package from a `distribution` file next to digidaw.exe (Settings > Info).
# Each package gets its own, so the build folder itself carries none.
function New-DistributionMarker([string]$Marker) {
    $Dir = Join-Path $DistDir ".distribution-$Marker"
    New-Item -ItemType Directory -Force -Path $Dir | Out-Null
    $File = Join-Path $Dir "distribution"
    [IO.File]::WriteAllText($File, "$Marker`n")
    return $File
}

Write-Host "==> [Windows Build] Archiving Release Bundle..." -ForegroundColor Cyan
$Archive = Join-Path $DistDir "digidaw-$Version-windows-x64.zip"
$ZipMarker = New-DistributionMarker "windows-zip"
Compress-Archive -Path "$BuildDir\*", $ZipMarker -DestinationPath $Archive -Force
Remove-Item -Recurse -Force (Split-Path -Parent $ZipMarker)
Write-Checksum $Archive

Write-Host "==> [Windows Build] Building the installer..." -ForegroundColor Cyan
$Iscc = (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
if (-not $Iscc) {
    $Iscc = @(
        (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
        (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe")
    ) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
}
if ($Iscc) {
    $InstallerMarker = New-DistributionMarker "windows-installer"
    & $Iscc "/DAppVersion=$Version" "/DBundleDir=$BuildDir" "/DOutputDir=$DistDir" "/DDistributionFile=$InstallerMarker" (Join-Path $RepoRoot "scripts\installer\digidaw.iss")
    # A cmdlet leaves $LASTEXITCODE as ISCC set it.
    Remove-Item -Recurse -Force (Split-Path -Parent $InstallerMarker)
    Assert-LastExitCode "Inno Setup"
    $Installer = Join-Path $DistDir "digidaw-$Version-windows-x64-setup.exe"
    Write-Checksum $Installer
    Write-Host "==> SUCCESS: Built $Installer" -ForegroundColor Green
} elseif ($RequireInstaller) {
    Write-Error "Inno Setup 6 (ISCC.exe) is required to build the installer."
} else {
    Write-Host "WARNING: Inno Setup 6 was not found, so no installer was built. Install it from https://jrsoftware.org/isdl.php." -ForegroundColor Yellow
}

Write-Host "==> SUCCESS: Built $Archive" -ForegroundColor Green
