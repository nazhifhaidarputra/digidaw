//! Presets of built-in plugins: the ones a plugin brings with it, and the ones the user saves.
//!
//! Saving and loading have three steps, as projects do. Only the first and the last one need the
//! project; the one between them reads, writes, and decodes files.

use std::{
    collections::HashMap,
    fs::{create_dir_all, read, write},
    io::Cursor,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context, anyhow, ensure};
use hound::{SampleFormat, WavSpec, WavWriter};
use karbeat_audio::{
    builtin_plugin::restore_builtin_plugin, context::DawContext, event::PluginTarget,
};
use karbeat_core::core::{
    file_manager::{
        audio_loader::load_audio_file,
        preset::{NewPresetSource, PresetAudio, PresetFile, PresetFolder, PresetName, save_preset},
    },
    history::actions::{PluginSettings, PluginStateChanged},
    project::{AudioSourceId, AudioWaveform, PluginInstance, generator::GeneratorInstanceType},
};
use karbeat_plugin_api::{traits::AudioPlugin, types::PresetInfo};
use karbeat_plugin_types::Linear;
use karbeat_plugins::registry::PluginFactory;
use tempfile::Builder;

use super::{external_plugin_api::plugin_instance, project_api::capture_live_state};

/// Folder inside the session directory for the audio of loaded presets.
const PRESET_AUDIO_FOLDER: &str = "presets";

// =====================================
// Settings of a plugin
// =====================================

/// A built-in plugin as the project saves it.
pub(crate) fn builtin_instance(
    ctx: &DawContext,
    target: PluginTarget,
) -> anyhow::Result<&PluginInstance> {
    let plugin = plugin_instance(ctx, target).context("Plugin not found")?;
    ensure!(
        plugin.external.is_none(),
        "{} is not a built-in plugin",
        plugin.name
    );
    Ok(plugin)
}

/// Brings the settings in the project up to what the plugin is set to right now.
pub(crate) fn capture_settings(ctx: &mut DawContext, target: PluginTarget) {
    if let Err(error) = capture_live_state(ctx, &[target], &[]) {
        tracing::warn!("Using the saved settings of a plugin, not its live ones: {error:#}");
    }
}

/// Replaces the settings of a built-in plugin as one undoable step named `label`, and installs a
/// plugin that plays them. Its sounding notes stop.
pub(crate) fn replace_settings(
    ctx: &mut DawContext,
    target: PluginTarget,
    label: &'static str,
    after: PluginSettings,
) -> anyhow::Result<()> {
    let before = PluginSettings::from(builtin_instance(ctx, target)?);
    if before == after {
        return Ok(());
    }

    let change = PluginStateChanged::new(target, label, before, after);
    let sync = change.apply(ctx.app_state.unrecorded())?;
    ctx.apply_engine_sync(sync);
    ctx.push_history(change);
    Ok(())
}

/// What makes the plugin, and the identifier it is registered with.
fn registered(
    ctx: &DawContext,
    plugin: &PluginInstance,
) -> anyhow::Result<(PluginFactory, String)> {
    let registry = &ctx.plugin_registry;
    let (factory, _) = registry
        .create_plugin_by_id(plugin.registry_id)
        .with_context(|| format!("{} is not available", plugin.name))?;
    let id = registry
        .id_string(plugin.registry_id)
        .with_context(|| format!("{} is not available", plugin.name))?;
    Ok((factory, id.to_owned()))
}

/// The saved presets of a plugin. `presets` is the folder with those of every plugin.
fn folder_of(
    ctx: &DawContext,
    target: PluginTarget,
    presets: &Path,
) -> anyhow::Result<PresetFolder> {
    let (_, id) = registered(ctx, builtin_instance(ctx, target)?)?;
    Ok(PresetFolder::new(presets, &id))
}

// =====================================
// Listing and deleting
// =====================================

/// The presets a plugin can be set to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginPresets {
    /// Presets the plugin brings with it.
    pub factory: Vec<PresetInfo>,
    /// Names of the presets the user saved, in alphabetical order.
    pub saved: Vec<String>,
    /// Name of the one the plugin was last set to. It may no longer exist.
    pub current: Option<String>,
}

/// Lists the presets of a built-in plugin.
pub fn plugin_presets(
    ctx: &DawContext,
    target: PluginTarget,
    presets: &Path,
) -> anyhow::Result<PluginPresets> {
    let instance = builtin_instance(ctx, target)?;
    let (factory, _) = registered(ctx, instance)?;
    let infos = factory().factory_preset_infos();

    let current = instance.preset.clone().or_else(|| {
        // Projects from before presets could be saved have the name only in the plugin.
        let index = restore_builtin_plugin(factory, instance).current_preset_index()?;
        infos.get(index).map(|preset| preset.name.clone())
    });
    Ok(PluginPresets {
        factory: infos,
        saved: folder_of(ctx, target, presets)?.names()?,
        current,
    })
}

/// Deletes the saved preset called `name`. Plugins that are set to it keep their settings.
pub fn delete_preset(
    ctx: &DawContext,
    target: PluginTarget,
    presets: &Path,
    name: &str,
) -> anyhow::Result<()> {
    folder_of(ctx, target, presets)?.delete(&PresetName::new(name)?)
}

// =====================================
// Presets of the plugin
// =====================================

/// Sets a built-in plugin to preset `index` of those it brings with it.
pub fn load_factory_preset(
    ctx: &mut DawContext,
    target: PluginTarget,
    index: usize,
) -> anyhow::Result<()> {
    let (factory, _) = registered(ctx, builtin_instance(ctx, target)?)?;
    let mut plugin = factory();
    let name = plugin
        .factory_preset_infos()
        .into_iter()
        .nth(index)
        .map(|preset| preset.name)
        .ok_or_else(|| anyhow!("{} has no preset {index}", plugin.name()))?;
    plugin.load_preset(index);

    capture_settings(ctx, target);
    replace_settings(
        ctx,
        target,
        "Load Preset",
        PluginSettings {
            state: plugin.get_state(),
            preset: Some(name),
        },
    )
}

/// Sets a built-in plugin to what it is when it is added.
pub fn load_default_settings(ctx: &mut DawContext, target: PluginTarget) -> anyhow::Result<()> {
    let (factory, _) = registered(ctx, builtin_instance(ctx, target)?)?;

    capture_settings(ctx, target);
    replace_settings(
        ctx,
        target,
        "Load Default Settings",
        PluginSettings {
            state: factory().get_state(),
            preset: None,
        },
    )
}

// =====================================
// Saving
// =====================================

/// Settings on their way to a preset file. Write it with [`execute_save_preset`].
pub struct PendingPresetSave {
    target: PluginTarget,
    plugin: String,
    name: PresetName,
    path: PathBuf,
    state: Vec<u8>,
    sources: Vec<(AudioSourceId, Arc<AudioWaveform>)>,
}

/// A written preset. Name the plugin after it with [`commit_save_preset`].
pub struct CompletedPresetSave {
    target: PluginTarget,
    name: PresetName,
}

/// Collects the live settings of a built-in plugin for a preset called `name`. A preset that is
/// already called that is an error, unless `replace` is set.
pub fn begin_save_preset(
    ctx: &mut DawContext,
    target: PluginTarget,
    presets: &Path,
    name: &str,
    replace: bool,
) -> anyhow::Result<PendingPresetSave> {
    let name = PresetName::new(name)?;
    let folder = folder_of(ctx, target, presets)?;
    ensure!(
        replace || !folder.contains(&name),
        "There is already a preset called {name}"
    );

    capture_settings(ctx, target);
    let instance = builtin_instance(ctx, target)?;
    let (factory, plugin) = registered(ctx, instance)?;
    let mut settings = restore_builtin_plugin(factory, instance);
    let handles = handles_of(settings.as_mut());
    let sources = handles
        .into_iter()
        .map(|handle| {
            let id = AudioSourceId::from_u64(handle);
            let waveform = ctx.app_state.asset_library.source_map.get(id);
            waveform
                .filter(|waveform| waveform.active_samples().is_some())
                .map(|waveform| (id, Arc::clone(waveform)))
                .context(
                    "The plugin uses audio that could not be loaded. Choose other audio, then save \
                     the preset again.",
                )
        })
        .collect::<anyhow::Result<_>>()?;

    Ok(PendingPresetSave {
        target,
        plugin,
        path: folder.file(&name),
        name,
        state: settings.get_state(),
        sources,
    })
}

/// Handles of the audio a plugin plays, each once.
fn handles_of(plugin: &mut dyn AudioPlugin) -> Vec<u64> {
    let mut handles = Vec::new();

    plugin.map_sources(&mut |handle| {
        if !handles.contains(&handle) {
            handles.push(handle);
        }
        Some(handle)
    });
    handles
}

/// Writes the preset file. Holds no project lock.
pub fn execute_save_preset(pending: PendingPresetSave) -> anyhow::Result<CompletedPresetSave> {
    let sources = pending
        .sources
        .iter()
        .map(|(id, waveform)| {
            Ok(NewPresetSource {
                handle: id.to_u64(),
                name: waveform.name.clone(),
                audio: audio_of(waveform)
                    .with_context(|| format!("Failed to save the audio of {}", waveform.name))?,
            })
        })
        .collect::<anyhow::Result<_>>()?;
    save_preset(&pending.path, &pending.plugin, pending.state, sources)?;

    Ok(CompletedPresetSave {
        target: pending.target,
        name: pending.name,
    })
}

/// The audio that plugins hear of `waveform`: its file, or a new one when it was edited.
fn audio_of(waveform: &AudioWaveform) -> anyhow::Result<PresetAudio> {
    if !is_edited(waveform) && waveform.file_path.is_file() {
        return Ok(PresetAudio::File(waveform.file_path.clone()));
    }

    let samples = waveform
        .active_samples()
        .context("The audio is not loaded")?;
    let gain = waveform.playback_gain();
    let mut file = Cursor::new(Vec::new());
    let mut writer = WavWriter::new(
        &mut file,
        WavSpec {
            channels: waveform.channels.max(1),
            sample_rate: waveform.sample_rate,
            bits_per_sample: 32,
            sample_format: SampleFormat::Float,
        },
    )?;
    for sample in samples {
        writer.write_sample(sample * gain.get())?;
    }
    writer.finalize()?;
    Ok(PresetAudio::Wav(file.into_inner()))
}

/// Whether plugins hear something else than the audio file.
fn is_edited(waveform: &AudioWaveform) -> bool {
    let rendered = waveform
        .edited
        .as_ref()
        .is_some_and(|edited| edited.buffer.is_some());
    rendered || waveform.playback_gain() != Linear::UNITY
}

/// Names the plugin after the preset that was saved from it. Its settings stay as they are, so
/// there is nothing to undo.
pub fn commit_save_preset(ctx: &mut DawContext, completed: CompletedPresetSave) {
    let CompletedPresetSave { target, name } = completed;
    let app = ctx.app_state.unrecorded();
    let preset = Some(name.as_str().to_owned());

    if let PluginTarget::Generator(generator_id) = target {
        for generator in app
            .tracks
            .values_mut()
            .filter_map(|track| track.generator.as_mut())
            .filter(|generator| generator.id == generator_id)
        {
            let GeneratorInstanceType::Plugin(plugin) = &mut generator.instance_type;
            plugin.preset.clone_from(&preset);
        }
    }
    if let Some(plugin) = app.plugin_instance_mut(target) {
        plugin.preset = preset;
    }
    ctx.mark_project_modified();
}

// =====================================
// Loading
// =====================================

/// A preset file to read with [`execute_load_preset`].
pub struct PendingPresetLoad {
    target: PluginTarget,
    plugin: String,
    factory: PluginFactory,
    name: PresetName,
    path: PathBuf,
    /// Files of the audio that the project already has.
    existing: Vec<(AudioSourceId, PathBuf)>,
    /// Folder for audio that it does not have.
    session: PathBuf,
}

/// A read preset. Set the plugin to it with [`commit_load_preset`].
pub struct CompletedPresetLoad {
    target: PluginTarget,
    factory: PluginFactory,
    name: PresetName,
    state: Vec<u8>,
    /// The audio, by its handle in `state`.
    sources: Vec<(u64, LoadedSource)>,
}

enum LoadedSource {
    /// The project has the same audio.
    Existing(AudioSourceId),
    New(Box<AudioWaveform>),
}

/// Finds the saved preset called `name`.
pub fn begin_load_preset(
    ctx: &mut DawContext,
    target: PluginTarget,
    presets: &Path,
    name: &str,
) -> anyhow::Result<PendingPresetLoad> {
    let name = PresetName::new(name)?;
    let (factory, plugin) = registered(ctx, builtin_instance(ctx, target)?)?;
    let library = &mut ctx.app_state.unrecorded().asset_library;

    Ok(PendingPresetLoad {
        target,
        path: PresetFolder::new(presets, &plugin).file(&name),
        plugin,
        factory,
        name,
        session: library.ensure_session_dir()?.join(PRESET_AUDIO_FOLDER),
        existing: library
            .source_map
            .iter()
            .filter(|(_, waveform)| !is_edited(waveform) && waveform.active_samples().is_some())
            .map(|(id, waveform)| (id, waveform.file_path.clone()))
            .collect(),
    })
}

/// Reads the preset and decodes its audio. Holds no project lock.
pub fn execute_load_preset(pending: PendingPresetLoad) -> anyhow::Result<CompletedPresetLoad> {
    let mut preset = PresetFile::open(&pending.path, &pending.plugin)?;

    let mut sources = Vec::new();
    for source in preset.sources().to_vec() {
        let audio = preset.read_source(&source)?;
        let loaded = match same_audio(&pending.existing, &audio) {
            Some(id) => LoadedSource::Existing(id),
            None => {
                let path = extract(&pending.session, source.file_name(), &audio)?;
                let path = path
                    .to_str()
                    .context("The folder for audio is not valid UTF-8")?;
                LoadedSource::New(Box::new(load_audio_file(path, Some(&source.name))?))
            }
        };
        sources.push((source.handle, loaded));
    }

    Ok(CompletedPresetLoad {
        target: pending.target,
        factory: pending.factory,
        name: pending.name,
        state: preset.state().to_vec(),
        sources,
    })
}

/// The source whose file is `audio`, so that loading a preset twice does not add its audio twice.
fn same_audio(existing: &[(AudioSourceId, PathBuf)], audio: &[u8]) -> Option<AudioSourceId> {
    let length = u64::try_from(audio.len()).ok()?;

    existing
        .iter()
        .filter(|(_, path)| {
            path.metadata()
                .is_ok_and(|metadata| metadata.is_file() && metadata.len() == length)
        })
        .find(|(_, path)| read(path).is_ok_and(|bytes| bytes == audio))
        .map(|(id, _)| *id)
}

/// Writes `audio` to a new folder in `session`, which lives as long as the project. Saving the
/// project reads it from there.
fn extract(session: &Path, file_name: &str, audio: &[u8]) -> anyhow::Result<PathBuf> {
    create_dir_all(session)?;
    let path = Builder::new()
        .prefix("audio_")
        .tempdir_in(session)?
        .keep()
        .join(file_name);

    write(&path, audio).with_context(|| format!("Failed to write {}", path.display()))?;
    Ok(path)
}

/// Sets the plugin to the preset and adds its audio to the project, in one undoable step.
pub fn commit_load_preset(
    ctx: &mut DawContext,
    completed: CompletedPresetLoad,
) -> anyhow::Result<()> {
    let CompletedPresetLoad {
        target,
        factory,
        name,
        state,
        sources,
    } = completed;
    capture_settings(ctx, target);

    ctx.edit_together("Load Preset", |ctx| {
        let mut handles = HashMap::with_capacity(sources.len());
        for (handle, source) in sources {
            handles.insert(handle, add_source(ctx, source)?.to_u64());
        }

        let mut plugin = factory();
        plugin.set_state(&state);
        plugin.map_sources(&mut |handle| handles.get(&handle).copied());
        replace_settings(
            ctx,
            target,
            "Load Preset",
            PluginSettings {
                state: plugin.get_state(),
                preset: Some(name.as_str().to_owned()),
            },
        )
    })
}

fn add_source(ctx: &mut DawContext, source: LoadedSource) -> anyhow::Result<AudioSourceId> {
    match source {
        LoadedSource::Existing(id) => {
            ensure!(
                ctx.app_state.asset_library.source_map.contains_key(id),
                "The project changed while the preset was loading. Load the preset again."
            );
            Ok(id)
        }
        LoadedSource::New(mut waveform) => Ok(ctx.edit_always("Import Audio", |edit| {
            edit.asset_library.source_map.insert_with_key(|id| {
                waveform.id = Some(id);
                Arc::from(waveform)
            })
        })),
    }
}
