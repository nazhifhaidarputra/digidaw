//! The user's preferences, stored in `settings.toml`.

use std::{
    collections::BTreeMap,
    ops::RangeInclusive,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Deserializer, Serialize, de::Error as DeError};
use toml::Value;

use crate::{SettingsError, file::SettingsFile, lenient};

/// Every preference, one section per settings page.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Undo history, auto save and default folders.
    #[serde(deserialize_with = "lenient::section")]
    pub general: GeneralSettings,
    /// Audio devices, engine timing and the metronome sound.
    #[serde(deserialize_with = "lenient::section")]
    pub audio: AudioPreferences,
    /// Theme, colors, background and font.
    #[serde(deserialize_with = "appearance_section")]
    pub appearance: AppearanceSettings,
    /// The workspace as it was last left.
    #[serde(deserialize_with = "lenient::section")]
    pub workspace: WorkspaceSettings,
    /// What the log viewer keeps.
    #[serde(deserialize_with = "lenient::section")]
    pub logs: LogSettings,
    /// Keyboard shortcuts changed from their defaults.
    #[serde(deserialize_with = "lenient::section")]
    pub shortcuts: ShortcutSettings,
    /// Where and how hosted plugins are scanned.
    #[serde(deserialize_with = "lenient::section")]
    pub plugin_scan: PluginScanSettings,
    /// Folders the file dialogs open in.
    #[serde(deserialize_with = "lenient::section")]
    pub file_dialogs: FileDialogSettings,
}

impl SettingsFile for Preferences {
    const FILE_NAME: &'static str = "settings.toml";

    fn normalize(&mut self) {
        self.appearance.normalize();
        self.workspace.normalize();
        self.logs.normalize();
    }
}

impl Preferences {
    /// Checks the values that changed from `previous`, which may have been accepted before
    /// whatever they point at disappeared.
    pub(crate) fn validate_changes(&self, previous: &Self) -> Result<(), SettingsError> {
        self.general.validate_changes(&previous.general)
    }
}

/// Undo history, auto save and default folders.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralSettings {
    /// Undo entries kept; 0 disables undo.
    pub history_limit: u32,
    /// Whether a recovery copy is written periodically.
    pub auto_save_enabled: bool,
    /// Seconds between recovery copies.
    pub auto_save_interval_seconds: u32,
    /// Folder the project save and open dialogs start in; `None` lets the dialog choose.
    pub default_project_folder: Option<PathBuf>,
    /// Folder exports go to unless another one is chosen; `None` asks every time.
    pub default_export_folder: Option<PathBuf>,
    /// Whether the project menu lists recently opened projects.
    pub show_recent_projects: bool,
    /// BCP 47 code of the user interface language; `None` follows the system language.
    pub language: Option<String>,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            history_limit: 100,
            auto_save_enabled: true,
            auto_save_interval_seconds: 300,
            default_project_folder: None,
            default_export_folder: None,
            show_recent_projects: true,
            language: None,
        }
    }
}

impl GeneralSettings {
    fn validate_changes(&self, previous: &Self) -> Result<(), SettingsError> {
        let folders = [
            (
                &self.default_project_folder,
                &previous.default_project_folder,
            ),
            (&self.default_export_folder, &previous.default_export_folder),
        ];
        for (folder, before) in folders {
            if let Some(folder) = folder
                && Some(folder) != before.as_ref()
                && !is_existing_folder(folder)
            {
                return Err(SettingsError::NotAFolder(folder.clone()));
            }
        }
        Ok(())
    }
}

fn is_existing_folder(path: &Path) -> bool {
    path.is_absolute() && path.is_dir()
}

/// Audio devices, engine timing and the metronome sound.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioPreferences {
    /// Audio host (e.g. ALSA, WASAPI); `None` uses the system default.
    pub output_host: Option<String>,
    /// Output device id; `None` uses the host's default device.
    pub output_device: Option<String>,
    /// Whether device input is opened.
    pub input_enabled: bool,
    /// Input device id; `None` uses the system default input.
    pub input_device: Option<String>,
    /// Names of the MIDI controllers turned off; every other one plays.
    pub disabled_midi_controllers: Vec<String>,
    /// Engine sample rate in Hz.
    pub sample_rate: u32,
    /// Frames rendered per engine block.
    pub block_size: u32,
    /// Audio file the custom metronome clicks were rendered from; `None` uses the built-in
    /// click. The clicks themselves are stored as separate files, so this file may be gone.
    pub metronome_sound: Option<PathBuf>,
}

impl Default for AudioPreferences {
    fn default() -> Self {
        Self {
            output_host: None,
            output_device: None,
            input_enabled: false,
            input_device: None,
            disabled_midi_controllers: Vec::new(),
            sample_rate: 48_000,
            block_size: 1024,
            metronome_sound: None,
        }
    }
}

/// Light or dark theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    /// Follows the operating system.
    System,
    /// Light theme.
    Light,
    /// Dark theme.
    #[default]
    Dark,
}

/// Accent color used when no color theme file is chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[expect(missing_docs, reason = "each variant is the color it names")]
pub enum ColorPalette {
    #[default]
    Purple,
    Blue,
    Teal,
    Orange,
    Red,
    Green,
    Pink,
    Cyan,
    Indigo,
    Amber,
    Lime,
    Magenta,
    Graphite,
}

/// How the background image fills the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundFit {
    /// Fills the window, cropping the image.
    #[default]
    Cover,
    /// Shows the whole image, leaving bars.
    Contain,
    /// Stretches the image to the window.
    Fill,
}

/// The part of the background image that is shown, in fractions of the image's size.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[expect(missing_docs, reason = "each field is the edge or extent it names")]
pub struct BackgroundCrop {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl BackgroundCrop {
    /// Shows the whole image.
    pub const FULL: Self = Self {
        left: 0.0,
        top: 0.0,
        width: 1.0,
        height: 1.0,
    };
    /// Smallest width and height, so a crop always shows something.
    pub const MIN_EXTENT: f64 = 0.05;
    /// Slack for edges that rounding puts just outside the image.
    const TOLERANCE: f64 = 1e-6;

    fn is_valid(self) -> bool {
        let extent = (Self::MIN_EXTENT - Self::TOLERANCE)..=(1.0 + Self::TOLERANCE);
        let edge = -Self::TOLERANCE..=(1.0 + Self::TOLERANCE);
        extent.contains(&self.width)
            && extent.contains(&self.height)
            && edge.contains(&self.left)
            && edge.contains(&self.top)
            && edge.contains(&(self.left + self.width))
            && edge.contains(&(self.top + self.height))
    }
}

impl Default for BackgroundCrop {
    fn default() -> Self {
        Self::FULL
    }
}

/// Where the app's colors come from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorThemeChoice {
    /// The color theme bundled with the app.
    #[default]
    Default,
    /// Colors derived from the accent palette.
    AccentPalette,
    /// A color theme, named by an asset or a file path.
    Source(String),
}

/// Which font the interface uses.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontChoice {
    /// The app's default bundled font.
    #[default]
    Default,
    /// The desktop's own interface font.
    System,
    /// Another font bundled with the app, by family name.
    Bundled(String),
    /// A TTF or OTF file the user loaded.
    File(PathBuf),
}

/// Theme, colors, background and font.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    /// Light or dark theme.
    pub theme_mode: ThemeMode,
    /// Accent palette.
    pub color_palette: ColorPalette,
    /// Background image file; `None` shows no image.
    pub background_image: Option<PathBuf>,
    /// How the background image fills the window.
    pub background_fit: BackgroundFit,
    /// Part of the background image that is shown.
    pub background_crop: BackgroundCrop,
    /// Opacity of the background image over the theme's surface color, within
    /// [`Self::OPACITY_RANGE`].
    pub background_opacity: f64,
    /// Interface font.
    pub font: FontChoice,
    /// Where the colors come from.
    pub color_theme: ColorThemeChoice,
    /// Color theme files the user loaded, offered in the theme list.
    pub custom_color_theme_paths: Vec<PathBuf>,
}

impl AppearanceSettings {
    /// Allowed opacities of the background image.
    pub const OPACITY_RANGE: RangeInclusive<f64> = 0.0..=1.0;
    /// Opacity of the background image when none is stored.
    pub const DEFAULT_OPACITY: f64 = 0.65;

    fn normalize(&mut self) {
        if !Self::OPACITY_RANGE.contains(&self.background_opacity) {
            self.background_opacity = Self::DEFAULT_OPACITY;
        }
        if !self.background_crop.is_valid() {
            self.background_crop = BackgroundCrop::FULL;
        }
    }
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::default(),
            color_palette: ColorPalette::default(),
            background_image: None,
            background_fit: BackgroundFit::default(),
            background_crop: BackgroundCrop::FULL,
            background_opacity: Self::DEFAULT_OPACITY,
            font: FontChoice::default(),
            color_theme: ColorThemeChoice::default(),
            custom_color_theme_paths: Vec::new(),
        }
    }
}

/// Reads the appearance section. Older versions stored `background_overlay`, the opacity of a dark
/// layer over the image, which becomes the opacity of the image itself.
fn appearance_section<'de, D>(deserializer: D) -> Result<AppearanceSettings, D::Error>
where
    D: Deserializer<'de>,
{
    let mut section = Value::deserialize(deserializer)?;

    if let Some(table) = section.as_table_mut()
        && let Some(overlay) = table
            .remove("background_overlay")
            .as_ref()
            .and_then(Value::as_float)
    {
        table
            .entry("background_opacity")
            .or_insert(Value::Float(1.0 - overlay));
    }

    lenient::section(section).map_err(DeError::custom)
}

/// The workspace as it was last left: the height of its top bar and the toggles of its control
/// panel. The on-screen MIDI keyboard always starts hidden, so its toggle is not kept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkspaceSettings {
    /// Height of the top bar in logical pixels, within [`Self::TOP_BAR_RANGE`].
    pub top_bar_height: f64,
    /// Whether edits snap to the grid.
    pub snap_to_grid: bool,
    /// Whether the views scroll to follow the playhead.
    pub follow_playhead: bool,
    /// Toggles the engine plays and records by.
    #[serde(deserialize_with = "lenient::section")]
    pub transport: TransportToggles,
}

impl WorkspaceSettings {
    /// Allowed heights of the top bar.
    pub const TOP_BAR_RANGE: RangeInclusive<f64> = 30.0..=160.0;

    fn normalize(&mut self) {
        if !Self::TOP_BAR_RANGE.contains(&self.top_bar_height) {
            self.top_bar_height = *Self::TOP_BAR_RANGE.start();
        }
        self.transport.normalize();
    }
}

impl Default for WorkspaceSettings {
    fn default() -> Self {
        Self {
            top_bar_height: *Self::TOP_BAR_RANGE.start(),
            snap_to_grid: false,
            follow_playhead: false,
            transport: TransportToggles::default(),
        }
    }
}

/// Toggles of the control panel the engine plays and records by.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TransportToggles {
    /// Whether the song loops.
    pub looping: bool,
    /// Whether the metronome clicks.
    pub metronome: bool,
    /// Whether takes record only inside the punch region.
    pub punching: bool,
    /// Bars counted in before playback that records, at most [`Self::MAX_COUNT_IN_BARS`].
    pub count_in_bars: u8,
}

impl TransportToggles {
    /// Longest count-in.
    pub const MAX_COUNT_IN_BARS: u8 = 4;

    fn normalize(&mut self) {
        if self.count_in_bars > Self::MAX_COUNT_IN_BARS {
            self.count_in_bars = 0;
        }
    }
}

/// Least severe log level the log viewer keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[expect(missing_docs, reason = "each variant is the level it names")]
pub enum LogLevel {
    Trace,
    Debug,
    #[default]
    Info,
    Warning,
    Error,
    Fatal,
}

/// What the log viewer keeps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LogSettings {
    /// Least severe level kept.
    pub minimum_level: LogLevel,
    /// Entries kept, within [`Self::ENTRIES_RANGE`].
    pub maximum_entries: u32,
}

impl LogSettings {
    /// Allowed numbers of kept entries.
    pub const ENTRIES_RANGE: RangeInclusive<u32> = 50..=2000;
    /// Entries kept when none is stored.
    pub const DEFAULT_ENTRIES: u32 = 250;

    fn normalize(&mut self) {
        if !Self::ENTRIES_RANGE.contains(&self.maximum_entries) {
            self.maximum_entries = Self::DEFAULT_ENTRIES;
        }
    }
}

impl Default for LogSettings {
    fn default() -> Self {
        Self {
            minimum_level: LogLevel::default(),
            maximum_entries: Self::DEFAULT_ENTRIES,
        }
    }
}

/// A key with its modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutChord {
    /// Flutter logical key id.
    pub key: i64,
    /// Control held.
    pub control: bool,
    /// Shift held.
    pub shift: bool,
    /// Alt held.
    pub alt: bool,
    /// Meta (Super, Command) held.
    pub meta: bool,
}

/// Keyboard shortcuts changed from their defaults.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShortcutSettings {
    /// Chord bound to each changed action, by action id.
    #[serde(deserialize_with = "lenient::map")]
    pub overrides: BTreeMap<String, ShortcutChord>,
}

/// Folders the file dialogs open in.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileDialogSettings {
    /// Folder last used for each kind of file, by kind id.
    #[serde(deserialize_with = "lenient::map")]
    pub folders: BTreeMap<String, PathBuf>,
}

/// Where and how hosted plugins are scanned.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginScanSettings {
    /// Folders searched recursively for plugins.
    pub directories: Vec<PathBuf>,
    /// Seconds one plugin may take to be scanned.
    pub timeout_seconds: u64,
}

impl Default for PluginScanSettings {
    fn default() -> Self {
        Self {
            directories: Vec::new(),
            timeout_seconds: 30,
        }
    }
}
