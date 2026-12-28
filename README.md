<p align="center">
  <img src="assets/icon/app_icon_foreground.png" alt="DigiDAW application icon" width="160" height="160">
</p>

# DigiDAW

DigiDAW (formerly "Karbeat") is a clean, simple, and minimal Digital Audio Workstation (DAW). It pairs a Flutter frontend with a Rust audio engine, so the interface stays flexible while the real-time audio path stays predictable.

The project is desktop-first today: **Linux x64 and Windows x64 are released**. Android can be built from source, but is not released yet. macOS and iOS are not supported yet. Mobile is the long-term target, and the UI will be reworked for touch before mobile releases.

## Features

- **Audio engine**: A real-time Rust engine built on [CPAL](https://github.com/RustAudio/cpal), with pre-allocated buffers, lock-free telemetry, and a dedicated DSP path.
- **Arrangement and editing**: Audio and MIDI clips, patterns, ghost clips, and copy, cut, paste, slice, resize, move, and batch editing. The Time Rift tool drags empty room open at any point, moving everything after it on every track. Automation regions can be named, copied, saved as templates, and dissolved, and a Clips panel lists every clip and region in the project. Undo and redo are backed by the engine's action history.
- **Piano roll**: MIDI note drawing and editing, note copy/paste, sustain pedal, pitch bend and CC lanes, and an on-screen MIDI keyboard with velocity, sustain, pitch and mod wheels, and a knob for any controller.
- **Mixer**: Tracks, buses, master bus, routing, metering, sidechain routing, and automation lanes for mixer channels and plugin parameters. Every effect slot has an automatable wet/dry Mix, a master scope shows the output as a waveform or a spectrum, and a meter shows its loudness (LUFS) and peak.
- **Built-in instruments and effects**: The Karbeatzer V2 and My Retro synthesizers and a Sampler, plus Parametric EQ, Delay, Schroeder Reverb, Pitch Shifter, Sidechain Compressor, and Stereo Shaper effects.
- **Plugin hosting**: VST3 and CLAP on Linux and Windows, and LV2 on Linux.
- **Time stretching and pitch shifting**: Signalsmith Stretch for real-time playback and Rubber Band for offline renders.
- **Tempo tools**: Tempo, beat, and downbeat detection with multi-band spectral flux and autocorrelation, a manual tempo for sources the detector gets wrong, and fit-to-tempo for audio sources.
- **Recording and input**: Audio input recording and monitoring, and MIDI recording from the on-screen keyboard and, on Linux and Windows, hardware controllers, both with count-in and punch in/out. Auxiliary input handling.
- **Projects and export**: `.dgdaw` project files, MIDI file import and export, and WAV, MP3, FLAC, and OGG export with metadata.
- **Audio and device setup**: Host and device selection through CPAL, including ASIO, WASAPI, JACK, ALSA, and CoreAudio where available.
- **Reliability**: Auto-save, crash recovery, local crash reports, diagnostic logging, and a startup recovery prompt.
- **Customization**: Light, dark, and Catppuccin themes, a choice of bundled or system fonts, and configurable keyboard shortcuts for editing, transport, view switching, and the snap, follow, and stretch toggles.
- **Sample browsing**: A browser panel for dragging and dropping audio samples into the arrangement.
- **Languages**: English, Indonesian, Japanese, French, Spanish, Portuguese, Dutch, Korean, Simplified Chinese, Italian, and German, chosen in Settings → General.

## Installation

Released builds are published on the [GitHub releases page](https://github.com/nazhifhaidarputra/digidaw/releases). The current release targets **Linux x64 and Windows x64**.

See [INSTALLATION.md](INSTALLATION.md) for installation, uninstallation, prerequisites, and building from source.

On Linux with JACK or PipeWire, also read [Sound stops when switching between JACK and ALSA](#linux-sound-stops-when-switching-between-jack-and-alsa).

For development on Linux, the short version is:

```sh
flutter pub get
flutter run -d linux
```

Building a release bundle is handled by `./scripts/builder/build_linux.sh`. Windows and Android build scripts live in `scripts/builder/` as well.

### Linux: sound stops when switching between JACK and ALSA

On PipeWire, the sound card can go silent for every program when DigiDAW opens its audio while another program, such as Spotify, makes PipeWire change the card's sample rate. It can happen with both JACK and ALSA, but only if PipeWire is set to allow more than one rate.

**If it happens:** pause every other program that plays sound for about 10 seconds. The card resets, and DigiDAW reconnects on its own.

**To prevent it**, keep the card at one rate:

1. List the allowed rates. If only one is shown, there is nothing to change.

   ```sh
   pw-metadata -n settings | grep allowed-rates
   ```

2. Find the file that sets them:

   ```sh
   grep -rn "allowed-rates" ~/.config/pipewire /etc/pipewire
   ```

3. In that file, leave only 48000 in the list, then log out and back in:

   ```
   default.clock.allowed-rates = [ 48000 ]
   ```

Audio at other rates, such as 44.1 kHz music, is then resampled to 48 kHz. To try the setting first, this applies it until PipeWire restarts:

```sh
pw-metadata -n settings 0 clock.allowed-rates '[ 48000 ]'
```

### Building with a limited number of jobs

By default every build tool uses all CPU cores, which can freeze a slow machine or run it out of memory while the Rust engine compiles. To cap the build at `N` parallel jobs, choose `N` and pass it to each tool. Below, `N=4` is only an example; any positive whole number works.

The Rust engine is compiled by Cargo, which `flutter run` and `flutter build` start through cargokit. Cargo reads its limit from `CARGO_BUILD_JOBS`.

On Linux:

```sh
N=4

flutter pub get

# Debug run
CARGO_BUILD_JOBS=$N flutter run -d linux

# Release build, written to build/linux/x64/release/bundle/
CARGO_BUILD_JOBS=$N flutter build linux --release

# Release bundle with the build script; it also caps Ninja
./scripts/builder/build_linux.sh --jobs $N
```

Ninja builds the small C++ runner during `flutter run` and `flutter build`, and Flutter does not pass a job limit to it. The Rust engine is the heavy part, so `CARGO_BUILD_JOBS` is the limit that matters.

On Windows, in PowerShell, `CMAKE_BUILD_PARALLEL_LEVEL` also caps MSBuild:

```powershell
$N = 4

flutter pub get

$env:CARGO_BUILD_JOBS = $N
$env:CMAKE_BUILD_PARALLEL_LEVEL = $N

flutter run -d windows
flutter build windows --release

# Installer and zip with the build script; it also caps vcpkg
.\scripts\builder\build_windows.ps1 -Jobs $N
```

For Android, `./scripts/builder/build_android.sh --jobs $N` takes the same option.

Tests and Rust checks take the limit as a flag:

```sh
flutter test --concurrency=$N test/path/to/some_test.dart
cargo check -j $N -p karbeat-core          # run inside rust/
cargo test -j $N -p karbeat-core <filter>  # run inside rust/
```

To keep a limit for every command in a shell session, export it once: `export CARGO_BUILD_JOBS=$N`.

## Roadmap

### Implemented

- [x] Ser/De project file (`.dgdaw` format)
- [x] Export audio to WAV, MP3, FLAC, and OGG
- [x] Audio waveform sequencing, patterns, and ghost clips
- [x] Working real-time transport controller
- [x] Automation for mixer channels, buses, and plugin parameters
- [x] Clip-level manipulation (copy, cut, paste, slice, resize, move, and batch operations) for both audio and MIDI clips
- [x] Piano roll MIDI note drawing and editing
- [x] Built-in synthesizers (Karbeatzer V2 and My Retro)
- [x] Parametric EQ, delay, Schroeder reverb, pitch shifter, and sidechain compressor
- [x] Mixer routing and bus automation lanes
- [x] Real-time pitch shifting and time stretching (Signalsmith Stretch), with offline renders via Rubber Band
- [x] Action history (undo/redo)
- [x] Audio host and device selector (ASIO, WASAPI, JACK, ALSA, and CoreAudio through CPAL)
- [x] Automation for generator parameters
- [x] Browser panel for drag-and-drop audio samples
- [x] Input channel for recording and monitoring
- [x] Auxiliary input handler
- [x] Settings and configuration for users
- [x] Logging for end users
- [x] VST3 host (Linux and Windows)
- [x] CLAP host (Linux and Windows)
- [x] LV2 host (Linux)
- [x] Tempo detection and fit-to-tempo
- [x] Auto-save
- [x] Crash reporting and crash recovery
- [x] Theme customization and configurable keyboard shortcuts
- [x] Audio sampler: plays one audio file across the keyboard, with realtime pitch shifting
- [x] MIDI file (`.mid`) import onto sampler tracks
- [x] MIDI file (`.mid`) export of the MIDI tracks
- [x] Count-in and punch in/out for recording
- [x] MIDI recording from the on-screen keyboard and hardware controllers
- [x] Automation regions and a Clips panel
- [x] Time Rift tool for opening empty room across the whole arrangement
- [x] Stereo Shaper effect and a wet/dry Mix on every effect slot
- [x] Master output waveform and spectrum scope
- [x] LUFS and peak meter of the final mix
- [x] Tempo (BPM) automation in the UI

### Planned

- [ ] Wavetable synthesizer (early work in progress)
- [ ] Sample-based synthesizer for real instruments
- [ ] More audio effects (room and hall reverb, distortion, compressor, multiband compressor, flanger, phaser, chorus)
- [ ] AU host support (macOS)
- [ ] macOS version
- [ ] iOS version
- [ ] UI refactor for better UX and responsiveness on mobile
- [ ] Comprehensive user and developer documentation (WIP)

## Tech Stack

- **Frontend**: [Flutter](https://flutter.dev/) and Dart, with Riverpod and Freezed
- **Audio Engine**: [Rust](https://www.rust-lang.org/)
- **Audio Host**: [CPAL (Cross-Platform Audio Library)](https://github.com/RustAudio/cpal)
- **Bridge**: [Flutter Rust Bridge](https://fzyzcjy.github.io/flutter_rust_bridge/)
- **Plugin hosting**: VST3, CLAP, and LV2

## 👥 Contributors

A huge thanks to the developers who made this project possible:

| <a href="https://github.com/nazhifhaidarputra"><img src="https://github.com/nazhifhaidarputra.png?size=160" width="80px;" alt=""/></a><br /><sub><b>[nazhifhaidarputra](https://github.com/nazhifhaidarputra)</b></sub> |
| :----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------: |
|                                                                                    **Creator of Digidaw**                                                                                    |

_(Want to contribute? Check out our developer notes below!)_

## 📚 References & Documentation

- [INSTALLATION.md](INSTALLATION.md): installation, uninstallation, and building from source
- [CONTRIBUTING.md](CONTRIBUTING.md): project structure, conventions, audio-thread rules, and validation commands
- [GitHub Issues](https://github.com/nazhifhaidarputra/digidaw/issues): report bugs and request features
- [Crash Error Code Guide](docs/CODE_ERROR_GUIDE.md): what each crash report code means
- [Audio Plugin Manifest Info](assets/manifests/audio-plugins/PLUGIN_MANIFEST_INFO.md): how first-party plugin manifests are written
- [Translating DigiDAW](rust/karbeat-l10n/README.md): how to translate the app, add messages, and add a language

Comprehensive user and developer documentation is still being drafted.

## 👨‍💻 Note for Developers

Thank you for your interest in DigiDAW! Here are a few things to keep in mind:

- **Current Focus**: **Linux** is the primary development platform. Linux and Windows are released; Android builds from source, but needs more testing before it is released.
- **Future Platforms**: macOS and iOS support will follow after the desktop core and mobile UI are ready. The UI needs a dedicated touch-first pass before mobile releases.
- **Plugin Host Support**: VST3 and CLAP are hosted on Windows and Linux, and LV2 on Linux. AU support is planned for macOS. Android plugin hosting is still being explored.
- **Plugin Development**: First-party plugins live in `rust/karbeat-plugins` and implement the `AudioPlugin` trait from the Karbeat Plugin API. Their manifests live in `assets/manifests/audio-plugins/`, and the generated Flutter bindings come from those manifests.
- **Internal naming**: The project is DigiDAW, but packages, crates, and imports still use the internal name `karbeat`.

Read [CONTRIBUTING.md](CONTRIBUTING.md) before changing the Rust engine, the Flutter state layer, or the FFI boundary.

---

## Licensing

This project uses a split-licensing model to support both open-source collaboration and proprietary plugin development:

- **Framework & API Crates** (`karbeat-plugin-api`, `karbeat-plugin-types`, `karbeat-macros`, `karbeat-utils`, `karbeat-host`, `karbeat-host-api`): Licensed under **Apache-2.0 OR MIT**. You can freely use these to build closed-source or proprietary audio plugins.
- **Audio streaming** (`karat-audio`): Licensed under **MIT**. You can use it in any application.
- **DSP and analysis crates** (`karbeat-dsp`, `karbeat-rb`, `karbeat-signalsmith`, `karbeat-analysis`): Licensed under **GPLv3**. If you use these in an audio plugin implementation, you should also open-source your plugin.
- **Plugin format executors** (`karbeat-vst3`, `karbeat-clap`, `karbeat-lv2`): Licensed under **GPLv3**.
- **Core Application** (`karbeat-core`, `karbeat-core-api`, `karbeat-audio`, `karbeat-flutter-ffi`, Flutter UI) and **First-Party Plugins** (`karbeat-plugins`): Licensed under **GPLv3 with a Linking Exception**. This allows you to dynamically link and run closed-source, proprietary plugins inside the DigiDAW audio engine. See [LICENSE-EXCEPTION.txt](LICENSE-EXCEPTION.txt).

See [LICENSE.txt](LICENSE.txt) for the full license text.

## Regarding the Future of the Project

The project was renamed from Karbeat to DigiDAW. The internal name `karbeat` remains in package names, crate names, and imports, so you will still see it throughout the codebase.

Today the desktop application is built with Flutter and Rust, with Linux x64 and Windows x64 as the released platforms. Android support is buildable from source, and macOS/iOS support plus a touch-first mobile interface remain on the roadmap. The desktop app keeps broad plugin-format support as a priority, which is why VST3, CLAP, and LV2 hosting landed before mobile releases.

## Supporting this Project

To support this project, you can donate to my Ko-Fi [here](https://ko-fi.com/haidarwibowo)
