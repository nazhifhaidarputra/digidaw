/// Audio decoding, resampling, caching, and waveform construction.
pub mod audio_loader;
/// Session directories, and measuring and clearing the app cache.
pub mod cache;
/// Mixer channel template files.
pub mod channel_template;
/// Versioned project payloads and their migrations.
pub mod format;
/// Safe ownership wrapper for memory-mapped audio data.
pub mod memmap;
/// Loader for Loaded Midi File
pub mod midi;
/// Standard MIDI file writer.
pub mod midi_export;
/// Preset files of built-in plugins.
pub mod preset;
/// Project archive loading, migration, and extraction.
pub mod project_loader;

use std::{env::var_os, path::PathBuf};

/// Returns the per-user application cache directory on disk, e.g. `~/.cache/digidaw` on Linux.
///
/// Large session files live here rather than in the temporary directory, which is often
/// RAM-backed tmpfs on Linux.
pub fn app_cache_dir() -> Option<PathBuf> {
    let base = if cfg!(target_os = "windows") {
        var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        var_os("HOME").map(|home| PathBuf::from(home).join("Library/Caches"))
    } else {
        var_os("XDG_CACHE_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .or_else(|| var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
    }?;
    Some(base.join("digidaw"))
}
