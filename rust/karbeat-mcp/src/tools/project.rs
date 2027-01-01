//! Creating, opening, saving, and undoing.

use anyhow::{Context, anyhow, bail, ensure};
use karbeat_audio::builtin_plugin::restore_builtin_plugin;
use karbeat_core::core::project::{
    ApplicationState, EffectChain, GeneratorInstanceType, Pattern, PluginInstance, ProjectMetadata,
    TickScale,
};
use karbeat_core_api::{project_api, redo, timeline_api, transport_api, undo};
use karbeat_plugins::registry::PluginRegistry;
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, absolute};

use crate::{
    session::Session,
    time::{beats, ticks},
};

/// Extension of project files.
const EXTENSION: &str = "dgdaw";

// =====================================
// Settings
// =====================================

/// A named place on the timeline.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct Marker {
    pub beat: f64,
    pub name: String,
}

/// Settings of the project. Settings left out stay as they are.
#[derive(Debug, Default, Deserialize, JsonSchema)]
pub struct ProjectSettings {
    pub name: Option<String>,
    pub author: Option<String>,
    pub genre: Option<String>,
    pub description: Option<String>,
    pub bpm: Option<f32>,
    /// Start and end of the loop region in beats.
    pub loop_region: Option<(f64, f64)>,
    /// Replaces all cue markers. Renders are analysed marker by marker.
    pub markers: Option<Vec<Marker>>,
}

pub fn update(session: &mut Session, settings: ProjectSettings) -> anyhow::Result<Value> {
    if let Some(bpm) = settings.bpm {
        ensure!(
            (20.0..=999.0).contains(&bpm),
            "The tempo goes from 20 to 999 BPM"
        );
    }
    let region = settings
        .loop_region
        .map(|(start, end)| anyhow::Ok((u64::from(ticks(start)?), u64::from(ticks(end)?))))
        .transpose()?;
    let markers = settings
        .markers
        .map(|markers| {
            let placed = markers
                .into_iter()
                .map(|marker| anyhow::Ok((u64::from(ticks(marker.beat)?), marker.name)));
            placed.collect::<Result<Vec<_>, _>>()
        })
        .transpose()?;

    let current = ProjectMetadata::clone(&session.ctx.app_state.metadata);
    let metadata = ProjectMetadata {
        name: settings.name.unwrap_or_else(|| current.name.clone()),
        author: settings.author.unwrap_or_else(|| current.author.clone()),
        genre: settings.genre.unwrap_or_else(|| current.genre.clone()),
        description: settings
            .description
            .unwrap_or_else(|| current.description.clone()),
        ..current.clone()
    };

    session
        .ctx
        .edit_together("Change Project Settings", |ctx| {
            if metadata != current {
                project_api::update_project_metadata(ctx, metadata)?;
            }
            if let Some(bpm) = settings.bpm {
                transport_api::set_bpm(ctx, bpm)?;
            }
            if region.is_some() {
                timeline_api::set_loop_region(ctx, region)?;
            }
            if let Some(markers) = markers {
                let old: Vec<_> = ctx.app_state.timeline.markers.keys().collect();
                for id in old {
                    timeline_api::remove_cue_marker(ctx, id)?;
                }
                for (tick, name) in markers {
                    timeline_api::add_cue_marker(ctx, tick, Some(name))?;
                }
            }
            Ok(())
        })?;
    Ok(json!({ "updated": true }))
}

// =====================================
// Files
// =====================================

#[derive(Debug, Deserialize, JsonSchema)]
pub struct NewProject {
    #[serde(flatten)]
    pub settings: ProjectSettings,
    /// Needed when the open project has changes that are not saved.
    #[serde(default)]
    pub discard_changes: bool,
}

/// Refuses to throw away work nobody saved.
fn ensure_saved(session: &Session, discard_changes: bool) -> anyhow::Result<()> {
    ensure!(
        discard_changes || session.ctx.app_state.session.is_saved(),
        "The open project has unsaved changes. Save it, or set discard_changes"
    );
    Ok(())
}

pub fn create(session: &mut Session, request: NewProject) -> anyhow::Result<Value> {
    ensure_saved(session, request.discard_changes)?;
    session.make_room(16)?;
    project_api::new_blank_project(&mut session.ctx)?;
    session.path = None;
    update(session, request.settings)?;
    Ok(json!({ "created": session.ctx.app_state.metadata.name }))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct OpenProject {
    /// Path of a .dgdaw file.
    pub path: String,
    /// Needed when the open project has changes that are not saved.
    #[serde(default)]
    pub discard_changes: bool,
}

pub fn open(session: &mut Session, request: OpenProject) -> anyhow::Result<Value> {
    ensure_saved(session, request.discard_changes)?;
    let path = absolute(&request.path)?;
    let path_name = path.to_str().context("The path is not valid UTF-8")?;
    ensure_built_in(&project_api::load_project_file(path_name)?)?;

    session.make_room(1_024)?;
    project_api::load_project(&mut session.ctx, path_name, |_| ())?;
    session.path = Some(path);
    Ok(json!({ "opened": session.ctx.app_state.metadata.name }))
}

/// Plugins of an effect chain, each with the place it has.
fn chain<'a>(
    place: &str,
    effects: &'a EffectChain,
) -> impl Iterator<Item = (String, &'a PluginInstance)> + use<'a> {
    let place = place.to_owned();
    effects.iter().map(move |effect| {
        let place = format!("effect {} of {place}", effect.id.to_u64());
        (place, &effect.instance)
    })
}

/// Plugins of the whole project, each with the place it has.
fn plugins(app: &ApplicationState) -> Vec<(String, &PluginInstance)> {
    let generators = app.generator_pool.iter().map(|(id, generator)| {
        let GeneratorInstanceType::Plugin(instance) = &generator.instance_type;
        (format!("instrument {}", id.to_u64()), instance)
    });
    let tracks = app.mixer.channels.iter().flat_map(|(id, channel)| {
        chain(&format!("track {}", id.to_u64()), &channel.channel.effects)
    });
    let buses = app
        .mixer
        .buses
        .values()
        .flat_map(|bus| chain(&format!("bus {}", bus.name), &bus.channel.effects));
    let master = chain("the master", &app.mixer.master_bus.effects);
    generators
        .chain(tracks)
        .chain(buses)
        .chain(master)
        .collect()
}

/// External plugins would need their hosts, windows, and licenses, so their projects are left
/// to the app.
fn ensure_built_in(app: &ApplicationState) -> anyhow::Result<()> {
    let external: Vec<_> = plugins(app)
        .into_iter()
        .filter_map(|(_, plugin)| plugin.external.as_ref())
        .map(|external| external.descriptor.name.clone())
        .collect();
    ensure!(
        external.is_empty(),
        "This project uses external plugins, which only the app can edit: {}",
        external.join(", ")
    );
    Ok(())
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SaveProject {
    /// Path of the .dgdaw file. Without it the project goes back to the file it came from.
    pub path: Option<String>,
    /// Needed to replace a file that exists.
    #[serde(default)]
    pub overwrite: bool,
}

pub fn save(session: &mut Session, request: SaveProject) -> anyhow::Result<Value> {
    let path = match &request.path {
        Some(path) => absolute(path)?,
        None => session
            .path
            .clone()
            .context("The project has no file yet. Give a path")?,
    };
    ensure!(
        path.extension()
            .is_some_and(|extension| extension == EXTENSION),
        "Project files end in .{EXTENSION}"
    );
    ensure!(
        path.parent().is_some_and(Path::is_dir),
        "The folder of {} does not exist",
        path.display()
    );
    ensure!(
        request.overwrite || !path.exists(),
        "{} exists. Set overwrite to replace it",
        path.display()
    );

    let path_name = path.to_str().context("The path is not valid UTF-8")?;
    session.make_room(1_024)?;
    session.clear_feedback();
    project_api::save_project(&mut session.ctx, path_name)?;
    session.path = Some(path.clone());

    let loaded = project_api::load_project_file(path_name)
        .context("The project was saved but cannot be opened again")?;
    check_reloaded(
        &session.ctx.app_state,
        &loaded,
        &session.ctx.plugin_registry,
    )
    .context("The project was saved but reads back differently")?;
    Ok(json!({
        "saved": path.display().to_string(),
        "bytes": path.metadata()?.len(),
        "checked": true,
    }))
}

/// Notes only compare by their start, so this looks at all of them that is heard.
fn same_notes(a: &Pattern, b: &Pattern) -> bool {
    a.notes.len() == b.notes.len()
        && a.notes.iter().zip(&b.notes).all(|(a, b)| {
            (a.start_tick, a.duration, a.key, a.velocity, a.mute)
                == (b.start_tick, b.duration, b.key, b.velocity, b.mute)
        })
}

/// Compares what was saved with what the file holds.
fn check_reloaded(
    saved: &ApplicationState,
    loaded: &ApplicationState,
    registry: &PluginRegistry,
) -> anyhow::Result<()> {
    ensure!(*saved.metadata == *loaded.metadata, "The settings changed");
    ensure!(
        saved.transport.bpm.to_bits() == loaded.transport.bpm.to_bits(),
        "The tempo changed"
    );
    ensure!(
        saved.pattern_pool.len() == loaded.pattern_pool.len()
            && saved.pattern_pool.iter().all(|(id, pattern)| {
                let other = loaded.pattern_pool.get(id);
                other.is_some_and(|other| same_notes(pattern, other))
            }),
        "The notes changed"
    );
    ensure!(
        saved.tracks.len() == loaded.tracks.len()
            && saved.tracks.iter().all(|(id, track)| {
                let other = loaded.tracks.get(id);
                other.is_some_and(|other| other.name == track.name && other.clips == track.clips)
            }),
        "The tracks changed"
    );
    ensure!(
        saved.clips_pool.iter().all(|(id, clip)| {
            let other = loaded.clips_pool.get(id);
            other.is_some_and(|other| other.time == clip.time)
        }),
        "The clips changed"
    );
    ensure!(
        saved.automation_pool.iter().all(|(id, lane)| {
            let other = loaded.automation_pool.get(id);
            other.is_some_and(|other| other.points.len() == lane.points.len())
        }),
        "The automation changed"
    );
    ensure!(
        saved.mixer.routing.len() == loaded.mixer.routing.len(),
        "The routing changed"
    );
    for (id, source) in saved.asset_library.source_map.iter() {
        let other = loaded.asset_library.source_map.get(id);
        ensure!(
            other.is_some_and(|other| other.buffer.is_some()),
            "The audio of {} is missing",
            source.name
        );
    }

    let (saved, loaded) = (plugins(saved), plugins(loaded));
    ensure!(saved.len() == loaded.len(), "The number of plugins changed");
    for ((place, saved), (_, loaded)) in saved.iter().zip(&loaded) {
        check_plugin(saved, loaded, registry)
            .with_context(|| format!("{} ({place})", saved.name))?;
    }
    Ok(())
}

fn check_plugin(
    saved: &PluginInstance,
    loaded: &PluginInstance,
    registry: &PluginRegistry,
) -> anyhow::Result<()> {
    ensure!(
        saved.registry_id == loaded.registry_id,
        "It is another plugin"
    );
    ensure!(!loaded.plugin_state.is_empty(), "Its settings are missing");
    let (factory, _) = registry
        .create_plugin_by_id(loaded.registry_id)
        .ok_or_else(|| anyhow!("It is not a built-in plugin"))?;
    let (saved, loaded) = (
        restore_builtin_plugin(factory, saved),
        restore_builtin_plugin(factory, loaded),
    );
    for spec in loaded.get_parameter_specs() {
        ensure!(
            saved.get_parameter(spec.id).to_bits() == loaded.get_parameter(spec.id).to_bits(),
            "{} changed",
            spec.path
        );
    }
    Ok(())
}

// =====================================
// History
// =====================================

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Undo,
    Redo,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct MoveInHistory {
    pub direction: Direction,
    /// Number of steps, 1 if left out. Each tool call is one step.
    pub steps: Option<u32>,
}

pub fn move_in_history(session: &mut Session, request: &MoveInHistory) -> anyhow::Result<Value> {
    let mut done = Vec::new();
    for _ in 0..request.steps.unwrap_or(1).min(1_000) {
        session.make_room(1_024)?;
        let history = &session.ctx.history;
        let (label, result) = match request.direction {
            Direction::Undo => (history.undo_label(), undo(&mut session.ctx)),
            Direction::Redo => (history.redo_label(), redo(&mut session.ctx)),
        };
        let Some(label) = label else {
            break;
        };
        if let Err(error) = result {
            bail!("{label}: {error}");
        }
        done.push(label);
    }
    ensure!(
        !done.is_empty(),
        "There is nothing to {:?}",
        request.direction
    );
    Ok(json!({ "steps": done }))
}

/// Length of the song in beats, to the end of its last clip.
pub fn song_beats(session: &Session) -> f64 {
    let app = &session.ctx.app_state;
    let scale = TickScale::new(app.transport.bpm, app.audio_config.sample_rate);
    let end = app
        .clips_pool
        .values()
        .filter_map(|clip| clip.time.end_tick(scale))
        .max()
        .unwrap_or(0);
    beats(end)
}
