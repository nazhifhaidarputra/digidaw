#!/usr/bin/env bash
set -e

usage() {
    cat <<EOF
Usage: $0 [-j N | --jobs N]

  -j, --jobs N   Run at most N parallel build jobs in Cargo. Without it, Cargo uses every CPU
                 core.
  -h, --help     Show this help and exit.
EOF
}

unset JOBS
while [ $# -gt 0 ]; do
    case "$1" in
        -j|--jobs)
            if [ $# -lt 2 ]; then
                echo "Missing value for $1." >&2
                usage >&2
                exit 1
            fi
            JOBS="$2"
            shift 2
            ;;
        --jobs=*) JOBS="${1#--jobs=}"; shift ;;
        -j*) JOBS="${1#-j}"; shift ;;
        -h|--help) usage; exit 0 ;;
        *)
            echo "Unknown argument: $1" >&2
            usage >&2
            exit 1
            ;;
    esac
done

# `-j` sets the limit for cargo install, and CARGO_BUILD_JOBS for the cargo build that cargokit
# runs inside `flutter build`.
JOBS_ARGS=()
if [ -n "${JOBS+set}" ]; then
    case "$JOBS" in
        ""|*[!0-9]*|0*)
            echo -e "\033[1;31m==> ERROR: --jobs needs a positive whole number, not '$JOBS'.\033[0m" >&2
            exit 1
            ;;
    esac
    JOBS_ARGS=(-j "$JOBS")
    echo -e "\033[1;36m==> [Linux Build] Building with at most $JOBS parallel jobs.\033[0m"
fi

echo -e "\033[1;36m==> [Linux Build] Checking required audio backends...\033[0m"
# Check for JACK or Pipewire
HAS_JACK=false
HAS_PIPEWIRE=false
if command -v jackd >/dev/null 2>&1; then
    echo -e "Found JACK: $(jackd -V | head -n 1)"
    HAS_JACK=true
fi
if command -v pipewire >/dev/null 2>&1; then
    echo -e "Found PipeWire: $(pipewire --version | head -n 1)"
    HAS_PIPEWIRE=true
fi

if [ "$HAS_JACK" = false ] && [ "$HAS_PIPEWIRE" = false ]; then
    echo -e "\033[1;31m==> ERROR: Neither JACK nor PipeWire was found on this system.\033[0m"
    echo -e "Please install either JACK or PipeWire to build and run this DAW."
    exit 1
fi

echo -e "\033[1;36m==> [Linux Build] Checking system dependencies...\033[0m"

# Distro-agnostic dependency installation
DEPS_INSTALLED=false
if command -v apt-get >/dev/null 2>&1; then
    echo -e "\033[1;33m==> Detected Debian/Ubuntu. Installing packages via apt...\033[0m"
    sudo apt-get update
    sudo apt-get install -y clang cmake ninja-build pkg-config libgtk-3-dev libasound2-dev libjack-jackd2-dev liblilv-dev
    DEPS_INSTALLED=true
elif command -v dnf >/dev/null 2>&1; then
    echo -e "\033[1;33m==> Detected Fedora/RHEL. Installing packages via dnf...\033[0m"
    sudo dnf install -y clang cmake ninja-build pkgconf-pkg-config gtk3-devel alsa-lib-devel jack-audio-connection-kit-devel lilv-devel
    DEPS_INSTALLED=true
elif command -v pacman >/dev/null 2>&1; then
    echo -e "\033[1;33m==> Detected Arch Linux. Installing packages via pacman...\033[0m"
    sudo pacman -Sy --noconfirm clang cmake ninja pkgconf gtk3 alsa-lib jack2 lilv
    DEPS_INSTALLED=true
elif command -v zypper >/dev/null 2>&1; then
    echo -e "\033[1;33m==> Detected openSUSE. Installing packages via zypper...\033[0m"
    sudo zypper install -y clang cmake ninja pkg-config gtk3-devel alsa-devel jack-devel liblilv-0-devel
    DEPS_INSTALLED=true
else
    echo -e "\033[1;33m==> No supported package manager found (apt/dnf/pacman/zypper).\033[0m"
    echo -e "Please manually ensure the following are installed: clang, cmake, ninja, pkg-config, and the GTK3, ALSA, JACK, and lilv development libraries."
fi

if [ "$DEPS_INSTALLED" = false ]; then
    echo -e "\033[1;33m==> WARNING: Automatic dependency installation was skipped.\033[0m"
fi

# Ensure required CLI tools exist
command -v flutter >/dev/null 2>&1 || { echo "Flutter is not installed. Aborting."; exit 1; }
command -v cargo >/dev/null 2>&1 || { echo "Rust/Cargo is not installed. Aborting."; exit 1; }

# Install FRB codegen if missing
if ! command -v flutter_rust_bridge_codegen >/dev/null 2>&1; then
    echo -e "\033[1;33m==> Installing flutter_rust_bridge_codegen...\033[0m"
    # Keep in step with the flutter_rust_bridge runtime pinned in pubspec.yaml and karbeat-flutter-ffi.
    cargo install flutter_rust_bridge_codegen --version 2.12.0 --locked "${JOBS_ARGS[@]}"
fi

echo -e "\033[1;36m==> [Linux Build] Running Flutter Rust Bridge Codegen...\033[0m"
flutter_rust_bridge_codegen generate

echo -e "\033[1;36m==> [Linux Build] Fetching Flutter dependencies...\033[0m"
flutter pub get

echo -e "\033[1;36m==> [Linux Build] Compiling Flutter Linux Release...\033[0m"
if [ -n "$JOBS" ]; then
    export CARGO_BUILD_JOBS="$JOBS"
fi
flutter build linux --release

BUILD_DIR="build/linux/x64/release/bundle"

# Writes the archive, .deb, .rpm and AppImage to dist/.
"$(dirname "$0")/package_linux.sh" "$BUILD_DIR"
