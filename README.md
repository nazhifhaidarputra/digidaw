<p align="center">
  <img src="assets/icon/app_icon_foreground.png" alt="DigiDAW application icon" width="160" height="160">
</p>

# DigiDAW

DigiDAW (formerly "Karbeat") is a minimal Digital Audio Workstation (DAW) with a Flutter interface and a real-time audio engine written in Rust.

It is released for **Linux x64 and Windows x64**. Android can be built from source, but is not released yet. macOS and iOS are not supported yet. The long-term target is mobile, and the UI will be reworked for touch before then.

## Features

- **Audio engine**: A real-time Rust engine built on [CPAL](https://github.com/RustAudio/cpal), with pre-allocated buffers, lock-free telemetry, and a dedicated DSP path.
- **Arrangement and editing**: Audio and MIDI clips, patterns, ghost clips, and copy, cut, paste, slice, resize, move, and batch editing. The Time Rift tool drags empty room open at any point, moving everything after it on every track. Automation regions can be named, copied, saved as templates, and dissolved, and a Clips panel lists every clip and region in the project. Undo and redo are backed by the engine's action history.
- **Piano roll**: MIDI note drawing and editing, note copy/paste, sustain pedal, pitch bend and CC lanes, and an on-screen MIDI keyboard with velocity, sustain, pitch and mod wheels, and a knob for any controller.
- **Mixer**: Tracks, buses, master bus, routing, metering, sidechain routing, and automation lanes for mixer channels and plugin parameters. Every effect slot has an automatable wet/dry Mix, a master scope shows the output as a waveform or a spectrum, and a meter shows its loudness (LUFS) and peak.
- **Built-in instruments and effects**: The Karbeatzer V2, My Retro, and Wavi (wavetable) synthesizers, a Sampler, and Drum Pads, plus Parametric EQ, Mid/Side EQ, Compressor, Multiband Compressor, OTT Compressor, Sidechain Compressor, Limiter, Noise Gate, Delay, Room, Hall, and Schroeder Reverbs, Pitch Shifter, Stereo Shaper, Chorus, Flanger, Phaser, Distortion, and Wave Shaper effects. Their settings can be saved as presets and loaded in any project, together with the samples they play.
- **Plugin hosting**: VST3 and CLAP on Linux and Windows, and LV2 on Linux.
- **Time stretching and pitch shifting**: Signalsmith Stretch for real-time playback and offline renders.
- **Tempo tools**: Tempo, beat, and downbeat detection with multi-band spectral flux and autocorrelation, a manual tempo for sources the detector gets wrong, and fit-to-tempo for audio sources.
- **Recording and input**: Audio input recording and monitoring, and MIDI recording from the on-screen keyboard and, on Linux and Windows, hardware controllers, both with count-in and punch in/out. Auxiliary input handling.
- **Projects and export**: `.dgdaw` project files, MIDI file import and export, and WAV, MP3, FLAC, and OGG export with metadata.
- **Audio and device setup**: Host and device selection through CPAL, including ASIO, WASAPI, JACK, ALSA, and CoreAudio where available.
- **Reliability**: Auto-save, crash recovery, local crash reports, diagnostic logging, and a startup recovery prompt.
- **Customization**: Light, dark, and Catppuccin themes, a choice of bundled or system fonts, and configurable keyboard shortcuts for editing, transport, view switching, and the snap, follow, and stretch toggles.
- **Sample browsing**: A browser panel for dragging and dropping audio samples into the arrangement.
- **Languages**: English, Indonesian, Japanese, French, Spanish, Portuguese, Dutch, Korean, Simplified Chinese, Italian, and German, chosen in Settings → General.

## Installation

Download DigiDAW for Linux x64 or Windows x64 from the [GitHub releases page](https://github.com/nazhifhaidarputra/digidaw/releases).

See [INSTALLATION.md](INSTALLATION.md) for installation, uninstallation, prerequisites, and building from source.

On Linux with JACK or PipeWire, also read [Sound stops when switching between JACK and ALSA](#linux-sound-stops-when-switching-between-jack-and-alsa).

For development on Linux, the short version is:

```sh
flutter pub get
flutter run -d linux
```

To build a release bundle, run `./scripts/builder/build_linux.sh`. The Windows and Android scripts are in `scripts/builder/` too.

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

By default every build tool uses all CPU cores, which can freeze a slow machine or run it out of memory while the Rust engine compiles. To cap the build at `N` parallel jobs, pass it to each tool. The examples use `N=4`, but any positive whole number works.

The Rust engine is compiled by Cargo, which `flutter run` and `flutter build` start through cargokit. Cargo reads its limit from `CARGO_BUILD_JOBS`.

On Linux:

```sh
N=4

flutter pub get

# Debug run
CARGO_BUILD_JOBS=$N flutter run -d linux

# Release build, written to build/linux/x64/release/bundle/
CARGO_BUILD_JOBS=$N flutter build linux --release

# Release bundle with the build script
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

# Installer and zip with the build script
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

On Linux, you can also keep the limits in a `.env` file, which git ignores. Copy `.env.example` to `.env`, set your values, and start commands through `with_env.sh`:

```sh
./scripts/with_env.sh flutter run -d linux
./scripts/with_env.sh ./scripts/builder/build_linux.sh
```

`flutter test` has no variable for its limit, so it still needs `--concurrency`.

## Roadmap

### Implemented

- [x] Ser/De project file (`.dgdaw` format)
- [x] Export audio to WAV, MP3, FLAC, and OGG
- [x] Audio waveform sequencing, patterns, and ghost clips
- [x] Working real-time transport controller
- [x] Automation for mixer channels, buses, and plugin parameters
- [x] Clip-level manipulation (copy, cut, paste, slice, resize, move, and batch operations) for both audio and MIDI clips
- [x] Piano roll MIDI note drawing and editing
- [x] Built-in synthesizers (Karbeatzer V2, My Retro, and the Wavi wavetable synth)
- [x] Parametric and mid/side EQs, delay, room, hall, and Schroeder reverbs, pitch shifter, and compressors (standard, multiband with up to 6 bands, and sidechain)
- [x] Chorus, flanger, phaser, distortion (nine types), and a wave shaper with a drawn curve
- [x] Mixer routing and bus automation lanes
- [x] Pitch shifting and time stretching with Signalsmith Stretch, in real time and in offline renders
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
- [x] Drum pads: sixteen samples on one track
- [x] Presets of built-in plugins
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

- [ ] Sample-based synthesizer for real instruments
- [ ] AU host support (macOS)
- [ ] macOS version
- [ ] iOS version
- [ ] UI refactor for better UX and responsiveness on mobile
- [ ] User and developer documentation (WIP)

## Tech Stack

- **Frontend**: [Flutter](https://flutter.dev/) and Dart, with Riverpod and Freezed
- **Audio Engine**: [Rust](https://www.rust-lang.org/)
- **Audio Host**: [CPAL (Cross-Platform Audio Library)](https://github.com/RustAudio/cpal)
- **Bridge**: [Flutter Rust Bridge](https://fzyzcjy.github.io/flutter_rust_bridge/)
- **Plugin hosting**: VST3, CLAP, and LV2

## Contributors

Thanks to the developers who made this project possible:

| <a href="https://github.com/nazhifhaidarputra"><img src="https://github.com/nazhifhaidarputra.png?size=160" width="80px;" alt=""/></a><br /><sub><b>[nazhifhaidarputra](https://github.com/nazhifhaidarputra)</b></sub> |
| :----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------: |
|                                                                                    **Creator of Digidaw**                                                                                    |

Want to contribute? See the developer notes below.

## Documentation

- [INSTALLATION.md](INSTALLATION.md): installation, uninstallation, and building from source
- [CONTRIBUTING.md](CONTRIBUTING.md): project structure, conventions, audio-thread rules, and validation commands
- [GitHub Issues](https://github.com/nazhifhaidarputra/digidaw/issues): report bugs and request features
- [Crash Error Code Guide](docs/CODE_ERROR_GUIDE.md): what each crash report code means
- [Audio Plugin Manifest Info](assets/manifests/audio-plugins/PLUGIN_MANIFEST_INFO.md): how first-party plugin manifests are written
- [Translating DigiDAW](rust/karbeat-l10n/README.md): how to translate the app, add messages, and add a language

Full user and developer documentation is still being written.

## Notes for developers

- Linux is the main development platform. Android needs more testing before it is released.
- macOS and iOS support will follow once the desktop core and the mobile UI are ready.
- AU hosting is planned for macOS. Plugin hosting on Android is still being explored.
- First-party plugins live in `rust/karbeat-plugins` and implement the `AudioPlugin` trait from the Karbeat Plugin API. Their manifests live in `assets/manifests/audio-plugins/`, and the generated Flutter bindings come from those manifests.
- Packages, crates, and imports still use the project's old name, `karbeat`.

Read [CONTRIBUTING.md](CONTRIBUTING.md) before changing the Rust engine, the Flutter state layer, or the FFI boundary.

---

## Licensing

The parts of this project have different licenses, so that it stays open source while you can still write proprietary plugins for it:

- **Plugin API and shared crates** (`karbeat-plugin-api`, `karbeat-plugin-types`, `karbeat-macros`, `karbeat-utils`): Licensed under **Apache-2.0 OR MIT**.
- **Audio streaming** (`karat-audio`), **DSP building blocks** (`karbeat-dsp`), and the **Signalsmith Stretch wrapper** (`karbeat-stretcher`): Licensed under **MIT**.
- **The rest of DigiDAW's own code**: Licensed under **GPLv3 with a plugin exception**. This covers:
  - the application (`karbeat-core`, `karbeat-core-api`, `karbeat-audio`, `karbeat-analysis`, `karbeat-settings`, `karbeat-l10n`, `karbeat-flutter-ffi`, and the Flutter UI)
  - plugin hosting (`karbeat-host`, `karbeat-host-api`, `karbeat-vst3`, `karbeat-clap`, `karbeat-lv2`)
  - the first-party plugins (`karbeat-plugins`)
  - the development MCP server (`karbeat-mcp`)

The exception lets DigiDAW load and run plugins under any license, including proprietary ones. DigiDAW's own code stays under GPLv3. See [LICENSE-EXCEPTION.txt](LICENSE-EXCEPTION.txt).

See [LICENSE.txt](LICENSE.txt) for the full license text.

## The future of the project

macOS, iOS, and a touch interface for mobile are on the roadmap. Supporting many plugin formats on the desktop is a priority, which is why VST3, CLAP, and LV2 hosting came before the mobile releases.

## Supporting this project

If you want to support this project, you can donate on [my Ko-fi](https://ko-fi.com/haidarwibowo).
