//! Presets of built-in plugins, each stored as a `.ddpreset` file.
//!
//! A preset is a zip archive with the state of the plugin and the audio it plays, so it sounds
//! the same in every project. The name of the file is the name of the preset, and every plugin
//! has its own folder.

use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    fs::{File, create_dir_all, read_dir, remove_file},
    io::{BufReader, ErrorKind, Read, Write, copy},
    path::{Path, PathBuf},
};

use anyhow::Context;
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

/// File extension of a preset.
pub const PRESET_EXTENSION: &str = "ddpreset";

/// Layout written by this build.
const PRESET_VERSION: u32 = 1;

/// Archive entry with the [`PresetDocument`].
const DOCUMENT_ENTRY: &str = "preset.json";

/// Longest name of a preset, in bytes. File systems allow 255 for the whole file name.
const LONGEST_NAME: usize = 120;

/// Characters that Windows or Linux does not allow in file names.
const FORBIDDEN_CHARACTERS: &str = "/\\:*?\"<>|";

/// Names that Windows keeps for devices, whatever the extension.
const DEVICE_NAMES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

// =====================================
// Names and folders
// =====================================

/// Name of a preset that every supported system can store as a file name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetName(String);

impl PresetName {
    /// Accepts `name` without the spaces around it.
    pub fn new(name: &str) -> anyhow::Result<Self> {
        let name = name.trim();

        anyhow::ensure!(!name.is_empty(), "Give the preset a name");
        anyhow::ensure!(
            name.len() <= LONGEST_NAME,
            "The name of the preset is too long"
        );
        anyhow::ensure!(
            !name
                .chars()
                .any(|it| it.is_control() || FORBIDDEN_CHARACTERS.contains(it)),
            "The name of a preset cannot contain any of {FORBIDDEN_CHARACTERS}"
        );
        anyhow::ensure!(
            !name.starts_with('.') && !name.ends_with('.'),
            "The name of a preset cannot start or end with a dot"
        );
        let stem = name.split('.').next().unwrap_or(name);
        anyhow::ensure!(
            !DEVICE_NAMES
                .iter()
                .any(|device| stem.eq_ignore_ascii_case(device)),
            "{name} is a name that Windows keeps for itself"
        );
        Ok(Self(name.to_owned()))
    }

    /// The name as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for PresetName {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(&self.0)
    }
}

/// The saved presets of one plugin.
#[derive(Clone, Debug)]
pub struct PresetFolder {
    path: PathBuf,
}

impl PresetFolder {
    /// The folder of the plugin with the registry identifier `plugin`, inside the folder of all
    /// presets. It does not have to exist yet.
    pub fn new(presets: &Path, plugin: &str) -> Self {
        Self {
            path: presets.join(plugin),
        }
    }

    /// File of the preset called `name`, whether or not it exists.
    pub fn file(&self, name: &PresetName) -> PathBuf {
        // `with_extension` would replace whatever follows a dot in the name.
        self.path.join(format!("{name}.{PRESET_EXTENSION}"))
    }

    /// Whether there is a preset called `name`.
    pub fn contains(&self, name: &PresetName) -> bool {
        self.file(name).is_file()
    }

    /// Names of the presets in alphabetical order.
    pub fn names(&self) -> anyhow::Result<Vec<String>> {
        let entries = match read_dir(&self.path) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(error)
                    .with_context(|| format!("Failed to read {}", self.path.display()));
            }
        };

        let mut names: Vec<String> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| is_preset(path))
            .filter_map(|path| Some(path.file_stem()?.to_str()?.to_owned()))
            .filter(|name| PresetName::new(name).is_ok_and(|valid| valid.as_str() == name))
            .collect();
        names.sort_by_cached_key(|name| name.to_lowercase());
        Ok(names)
    }

    /// Deletes the preset called `name`.
    pub fn delete(&self, name: &PresetName) -> anyhow::Result<()> {
        remove_file(self.file(name)).with_context(|| format!("Failed to delete the preset {name}"))
    }
}

fn is_preset(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(PRESET_EXTENSION))
}

// =====================================
// Files
// =====================================

/// Audio that goes into a preset.
#[derive(Clone, Debug)]
pub enum PresetAudio {
    /// The audio file as it is.
    File(PathBuf),
    /// The contents of a WAV file.
    Wav(Vec<u8>),
}

/// An audio source to save with a preset.
#[derive(Clone, Debug)]
pub struct NewPresetSource {
    /// Handle the state of the plugin has for the source.
    pub handle: u64,
    /// Name the source has in the project.
    pub name: String,
    /// The audio itself.
    pub audio: PresetAudio,
}

/// An audio source in a preset file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresetSource {
    /// Handle the state of the plugin has for the source.
    pub handle: u64,
    /// Name the source had in the project.
    pub name: String,
    /// Archive entry with the audio.
    entry: String,
}

impl PresetSource {
    /// Name for a file with the audio. It has no folders, whatever the archive says.
    pub fn file_name(&self) -> &str {
        Path::new(&self.entry)
            .file_name()
            .and_then(|name| name.to_str())
            // The number before the name only keeps the entries apart.
            .and_then(|name| name.split_once('_'))
            .map(|(_, name)| name)
            .filter(|name| !name.is_empty())
            .unwrap_or("audio.wav")
    }
}

#[derive(Serialize, Deserialize)]
struct PresetDocument {
    version: u32,

    /// Registry identifier of the plugin.
    plugin: String,

    #[serde(with = "karbeat_utils::base64_bytes")]
    state: Vec<u8>,

    #[serde(default)]
    sources: Vec<PresetSource>,
}

/// Writes a preset of the plugin with the registry identifier `plugin`. A file that is already
/// there is replaced at once, and stays as it is when writing fails.
pub fn save_preset(
    path: &Path,
    plugin: &str,
    state: Vec<u8>,
    sources: Vec<NewPresetSource>,
) -> anyhow::Result<()> {
    let folder = path.parent().context("The preset has no folder")?;
    create_dir_all(folder).with_context(|| format!("Failed to create {}", folder.display()))?;
    let mut temporary = NamedTempFile::new_in(folder)?;

    let mut archive = ZipWriter::new(temporary.as_file_mut());
    let packed = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    // Audio barely gets smaller, and it can be large.
    let stored = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .large_file(true);

    let mut saved = Vec::with_capacity(sources.len());
    for (index, source) in sources.into_iter().enumerate() {
        let entry = format!("audio/{index}_{}", entry_name(&source));
        archive.start_file(&entry, stored)?;
        match &source.audio {
            PresetAudio::File(path) => {
                let file = File::open(path)
                    .with_context(|| format!("Failed to open {}", path.display()))?;
                copy(&mut BufReader::new(file), &mut archive)?;
            }
            PresetAudio::Wav(bytes) => archive.write_all(bytes)?,
        }
        saved.push(PresetSource {
            handle: source.handle,
            name: source.name,
            entry,
        });
    }

    let document = PresetDocument {
        version: PRESET_VERSION,
        plugin: plugin.to_owned(),
        state,
        sources: saved,
    };
    archive.start_file(DOCUMENT_ENTRY, packed)?;
    archive.write_all(&serde_json::to_vec(&document)?)?;
    archive.finish()?.sync_all()?;

    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

fn entry_name(source: &NewPresetSource) -> String {
    match &source.audio {
        PresetAudio::File(path) => path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("audio")
            .to_owned(),
        PresetAudio::Wav(_) => "audio.wav".to_owned(),
    }
}

/// An opened preset file.
pub struct PresetFile {
    document: PresetDocument,
    archive: ZipArchive<BufReader<File>>,
}

impl PresetFile {
    /// Opens a preset of the plugin with the registry identifier `plugin`.
    ///
    /// The version is checked first, so a file from a newer build gets a clear error rather than
    /// whatever its changed layout fails to decode with.
    pub fn open(path: &Path, plugin: &str) -> anyhow::Result<Self> {
        #[derive(Deserialize)]
        struct Header {
            version: u32,
        }

        let file =
            File::open(path).with_context(|| format!("Failed to open {}", path.display()))?;
        let mut archive =
            ZipArchive::new(BufReader::new(file)).context("This file is not a preset")?;
        let bytes =
            read_entry(&mut archive, DOCUMENT_ENTRY).context("This file is not a preset")?;

        let header: Header = serde_json::from_slice(&bytes).context("This file is not a preset")?;
        anyhow::ensure!(
            header.version <= PRESET_VERSION,
            "This preset uses format version {}, which is newer than this version of DigiDAW \
             supports ({PRESET_VERSION}). Update DigiDAW to open it.",
            header.version
        );
        let document: PresetDocument =
            serde_json::from_slice(&bytes).context("Failed to read the preset")?;
        anyhow::ensure!(
            document.plugin == plugin,
            "This preset belongs to another plugin ({})",
            document.plugin
        );
        Ok(Self { document, archive })
    }

    /// State of the plugin. Its handles are those of [`Self::sources`].
    pub fn state(&self) -> &[u8] {
        &self.document.state
    }

    /// The audio the plugin plays.
    pub fn sources(&self) -> &[PresetSource] {
        &self.document.sources
    }

    /// The audio file of `source`.
    pub fn read_source(&mut self, source: &PresetSource) -> anyhow::Result<Vec<u8>> {
        read_entry(&mut self.archive, &source.entry)
            .with_context(|| format!("The preset has no audio for {}", source.name))
    }
}

fn read_entry(archive: &mut ZipArchive<BufReader<File>>, name: &str) -> anyhow::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    archive.by_name(name)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "preset tests fail immediately when fixture I/O breaks"
)]
mod tests {
    use std::fs::{read, write};

    use tempfile::tempdir;

    use super::*;

    fn name(name: &str) -> PresetName {
        PresetName::new(name).unwrap()
    }

    #[test]
    fn a_preset_keeps_its_state_and_its_audio() {
        let directory = tempdir().unwrap();
        let recording = directory.path().join("Kick.flac");
        write(&recording, b"flac").unwrap();
        let folder = PresetFolder::new(&directory.path().join("presets"), "synth_test");
        let path = folder.file(&name("Big Room v1.5"));
        let source = |handle, audio| NewPresetSource {
            handle,
            name: format!("Source {handle}"),
            audio,
        };
        save_preset(
            &path,
            "synth_test",
            vec![1, 2, 250],
            vec![
                source(7, PresetAudio::File(recording)),
                source(u64::MAX, PresetAudio::Wav(b"wav".to_vec())),
            ],
        )
        .unwrap();

        assert_eq!(folder.names().unwrap(), ["Big Room v1.5"]);
        let mut preset = PresetFile::open(&path, "synth_test").unwrap();
        assert_eq!(preset.state(), [1, 2, 250]);
        let sources = preset.sources().to_vec();
        assert_eq!((sources[0].handle, sources[1].handle), (7, u64::MAX));
        assert_eq!(sources[0].file_name(), "Kick.flac");
        assert_eq!(preset.read_source(&sources[0]).unwrap(), b"flac");
        assert_eq!(preset.read_source(&sources[1]).unwrap(), b"wav");
    }

    #[test]
    fn a_failed_save_keeps_the_previous_preset() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("Keep.ddpreset");
        write(&path, b"previous").unwrap();
        let missing = NewPresetSource {
            handle: 1,
            name: "Gone".into(),
            audio: PresetAudio::File(directory.path().join("gone.wav")),
        };

        assert!(save_preset(&path, "synth_test", Vec::new(), vec![missing]).is_err());
        assert_eq!(read(&path).unwrap(), b"previous");
        assert_eq!(read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn foreign_and_newer_files_are_rejected_with_a_clear_error() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("A.ddpreset");
        let error = |path: &Path| {
            let result = PresetFile::open(path, "synth_test");
            format!("{:#}", result.err().unwrap())
        };

        write(&path, b"not a zip").unwrap();
        assert!(error(&path).contains("not a preset"));

        save_preset(&path, "effect_other", Vec::new(), Vec::new()).unwrap();
        assert!(error(&path).contains("another plugin (effect_other)"));

        let mut archive = ZipWriter::new(File::create(&path).unwrap());
        archive
            .start_file(DOCUMENT_ENTRY, SimpleFileOptions::default())
            .unwrap();
        archive.write_all(br#"{"version":99}"#).unwrap();
        archive.finish().unwrap();
        assert!(error(&path).contains("format version 99"));
    }

    #[test]
    fn names_that_are_no_file_names_are_rejected() {
        assert_eq!(name("  Warm Keys ").as_str(), "Warm Keys");
        assert_eq!(name("Ünï 音 (2)").as_str(), "Ünï 音 (2)");
        let long = "a".repeat(LONGEST_NAME + 1);
        for broken in [
            "",
            "  ",
            "a/b",
            "..",
            "..\\up",
            ".hidden",
            "end.",
            "what?",
            "nul",
            "COM1.bass",
            "line\nbreak",
            &long,
        ] {
            assert!(PresetName::new(broken).is_err(), "{broken}");
        }
    }

    #[test]
    fn only_presets_are_listed_and_they_can_be_deleted() {
        let directory = tempdir().unwrap();
        let folder = PresetFolder::new(directory.path(), "synth_test");
        assert!(folder.names().unwrap().is_empty());

        for preset in ["beta", "Alpha", "gamma"] {
            save_preset(&folder.file(&name(preset)), "synth_test", vec![], vec![]).unwrap();
        }
        write(directory.path().join("synth_test/notes.txt"), b"").unwrap();
        assert_eq!(folder.names().unwrap(), ["Alpha", "beta", "gamma"]);

        folder.delete(&name("beta")).unwrap();
        assert!(!folder.contains(&name("beta")));
        assert!(folder.delete(&name("beta")).is_err());
        assert_eq!(folder.names().unwrap(), ["Alpha", "gamma"]);
    }
}
