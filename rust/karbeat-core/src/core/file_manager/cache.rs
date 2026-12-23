//! Session directories inside the app cache, and measuring and clearing that cache.

use std::{
    fs::{DirEntry, File, OpenOptions, create_dir_all, read_dir, remove_dir_all, remove_file},
    io::{ErrorKind, Result as IoResult},
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use anyhow::Context;
use tempfile::{Builder, TempDir};

use crate::core::file_manager::app_cache_dir;

/// Folder of the audio files extracted from loaded projects.
pub const SESSIONS_FOLDER: &str = "sessions";
/// Folder of the memory-mapped decoded audio.
pub const DECODED_AUDIO_FOLDER: &str = "decoded-audio";
/// Folder of the bounced audio files.
pub const BOUNCES_FOLDER: &str = "bounces";

/// Folders [`clear_cache`] empties. The others stay: saved projects link to the covers, and the
/// plugin list is read from the scan results.
const CLEARABLE_FOLDERS: [&str; 3] = [SESSIONS_FOLDER, DECODED_AUDIO_FOLDER, BOUNCES_FOLDER];

/// File inside a session directory that its owner keeps locked.
const LOCK_FILE: &str = ".lock";

/// Age below which an unlocked entry counts as in use: its owner may not have locked it yet.
const SETTLE_TIME: Duration = Duration::from_mins(1);

/// A directory of temporary files that [`clear_cache`] leaves alone while this value lives, in
/// this process or another one. The directory is deleted on drop.
///
/// The system releases the lock when the process ends, even after a crash.
#[derive(Debug)]
pub struct SessionDir {
    // Declared first so it closes before the directory is deleted, which Windows needs.
    _lock: File,
    directory: TempDir,
}

impl SessionDir {
    /// Creates a locked directory in `folder` of the app cache, or in the system temporary
    /// directory when the cache is unavailable.
    ///
    /// The cache is preferred because the temporary directory is often RAM-backed tmpfs on Linux.
    pub fn create(folder: &str) -> anyhow::Result<Self> {
        if let Some(parent) = app_cache_dir().map(|cache| cache.join(folder)) {
            match create_dir_all(&parent).and_then(|()| Self::create_in(&parent)) {
                Ok(session) => return Ok(session),
                Err(error) => tracing::warn!(
                    "Session cache unavailable in {}, using the temporary directory: {error}",
                    parent.display()
                ),
            }
        }
        Self::lock(Self::builder().tempdir()?)
            .context("Failed to create temporary session cache directory")
    }

    fn create_in(parent: &Path) -> IoResult<Self> {
        Self::lock(Self::builder().tempdir_in(parent)?)
    }

    fn builder() -> Builder<'static, 'static> {
        let mut builder = Builder::new();
        builder.prefix("session_");
        builder
    }

    fn lock(directory: TempDir) -> IoResult<Self> {
        let lock = File::create(directory.path().join(LOCK_FILE))?;
        // Some network file systems have no locks; the directory still works without one.
        if let Err(error) = lock.lock() {
            tracing::warn!("Could not lock {}: {error}", directory.path().display());
        }
        Ok(Self {
            _lock: lock,
            directory,
        })
    }

    /// Path of the directory.
    pub fn path(&self) -> &Path {
        self.directory.path()
    }
}

/// Disk space the app cache takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheUsage {
    /// Size of every cached file.
    pub total_bytes: u64,
    /// The part [`clear_cache`] would free.
    pub clearable_bytes: u64,
}

/// Measures the app cache. Without a cache directory it is empty.
pub fn cache_usage() -> anyhow::Result<CacheUsage> {
    app_cache_dir().map_or_else(|| Ok(CacheUsage::default()), |cache| usage_in(&cache))
}

/// Deletes the cached files nothing uses any more and returns what is left.
///
/// Files that cannot be deleted are logged and stay counted in the result.
pub fn clear_cache() -> anyhow::Result<CacheUsage> {
    let Some(cache) = app_cache_dir() else {
        return Ok(CacheUsage::default());
    };
    clear_in(&cache, SystemTime::now())?;
    usage_in(&cache)
}

fn usage_in(cache: &Path) -> anyhow::Result<CacheUsage> {
    let clearable = unused_entries(cache, SystemTime::now())?;
    Ok(CacheUsage {
        total_bytes: size_of_tree(cache),
        clearable_bytes: clearable.iter().map(|path| size_of_tree(path)).sum(),
    })
}

fn clear_in(cache: &Path, now: SystemTime) -> anyhow::Result<()> {
    for path in unused_entries(cache, now)? {
        // A link is removed itself; what it points at is not ours.
        let removed = if path.is_dir() && !path.is_symlink() {
            remove_dir_all(&path)
        } else {
            remove_file(&path)
        };
        if let Err(error) = removed
            && error.kind() != ErrorKind::NotFound
        {
            tracing::warn!("Could not clear {}: {error}", path.display());
        }
    }
    Ok(())
}

/// The entries of the clearable folders that no running app uses.
fn unused_entries(cache: &Path, now: SystemTime) -> anyhow::Result<Vec<PathBuf>> {
    let mut unused = Vec::new();
    for folder in CLEARABLE_FOLDERS {
        let folder = cache.join(folder);
        let entries = match read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(error).with_context(|| format!("Failed to read {}", folder.display()));
            }
        };
        unused.extend(
            entries
                .flatten()
                .filter(|entry| !is_in_use(entry, now))
                .map(|entry| entry.path()),
        );
    }
    Ok(unused)
}

fn is_in_use(entry: &DirEntry, now: SystemTime) -> bool {
    match OpenOptions::new()
        .write(true)
        .open(entry.path().join(LOCK_FILE))
    {
        // Closing the file releases the lock again.
        Ok(lock) => lock.try_lock().is_err(),
        // No lock: a file, a directory left by an older version, or one being created.
        Err(_) => entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .is_ok_and(|modified| {
                now.duration_since(modified)
                    .map_or(true, |age| age < SETTLE_TIME)
            }),
    }
}

/// Total size of the files under `path`, without following links. Entries that disappear or
/// cannot be read count as empty.
fn size_of_tree(path: &Path) -> u64 {
    let Ok(metadata) = path.symlink_metadata() else {
        return 0;
    };
    if !metadata.is_dir() {
        return metadata.len();
    }
    read_dir(path).map_or(0, |entries| {
        entries
            .flatten()
            .map(|entry| size_of_tree(&entry.path()))
            .sum()
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "cache tests fail immediately when temporary files cannot be used"
)]
mod tests {
    use std::fs::write;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    use tempfile::tempdir;

    use super::*;

    fn later() -> SystemTime {
        SystemTime::now() + SETTLE_TIME * 2
    }

    #[test]
    fn clearing_keeps_live_sessions_covers_and_plugins() {
        let cache = tempdir().unwrap();
        let sessions = cache.path().join(SESSIONS_FOLDER);
        let leftover = sessions.join("session_old");
        create_dir_all(leftover.join("1")).unwrap();
        write(leftover.join("1/take.wav"), [0; 100]).unwrap();
        // The lock file of a crashed run is no longer locked.
        let crashed = sessions.join("session_crashed");
        create_dir_all(&crashed).unwrap();
        write(crashed.join(LOCK_FILE), []).unwrap();
        for (folder, name) in [
            (BOUNCES_FOLDER, "bounce-1.wav"),
            ("covers", "a.jpg"),
            ("plugins", "vst3-v1.json"),
        ] {
            create_dir_all(cache.path().join(folder)).unwrap();
            write(cache.path().join(folder).join(name), [0; 10]).unwrap();
        }
        let live = SessionDir::create_in(&sessions).unwrap();
        write(live.path().join("take.wav"), [0; 7]).unwrap();
        assert_eq!(size_of_tree(cache.path()), 137);

        clear_in(cache.path(), later()).unwrap();

        assert!(!leftover.exists());
        assert!(!crashed.exists());
        assert!(!cache.path().join("bounces/bounce-1.wav").exists());
        assert!(live.path().join("take.wav").is_file());
        assert!(cache.path().join("covers/a.jpg").is_file());
        assert!(cache.path().join("plugins/vst3-v1.json").is_file());
        assert_eq!(
            usage_in(cache.path()).unwrap(),
            CacheUsage {
                total_bytes: 27,
                clearable_bytes: 0,
            }
        );
    }

    #[test]
    fn a_new_entry_without_a_lock_is_left_alone() {
        let cache = tempdir().unwrap();
        let fresh = cache.path().join(SESSIONS_FOLDER).join("session_new");
        create_dir_all(&fresh).unwrap();

        clear_in(cache.path(), SystemTime::now()).unwrap();
        assert!(fresh.exists());

        clear_in(cache.path(), later()).unwrap();
        assert!(!fresh.exists());
    }

    #[test]
    fn a_dropped_session_deletes_its_directory() {
        let parent = tempdir().unwrap();
        let session = SessionDir::create_in(parent.path()).unwrap();
        let path = session.path().to_path_buf();
        assert!(path.is_dir());
        drop(session);
        assert!(!path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn clearing_does_not_follow_links() {
        let cache = tempdir().unwrap();
        let outside = tempdir().unwrap();
        write(outside.path().join("mine.jpg"), [0; 5]).unwrap();
        let session = cache.path().join(SESSIONS_FOLDER).join("session_old");
        create_dir_all(&session).unwrap();
        symlink(outside.path(), session.join("cover")).unwrap();

        clear_in(cache.path(), later()).unwrap();

        assert!(!session.exists());
        assert!(outside.path().join("mine.jpg").is_file());
    }
}
