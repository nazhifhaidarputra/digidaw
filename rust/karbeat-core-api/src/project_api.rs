use std::{path::Path, time::Duration};

use karbeat_audio::exporter::{
    PendingAudioExport, RenderOptions, begin_export, execute_export,
    export_project as export_project_internal,
};

use karbeat_audio::commands::{AudioCommand, MixerChannelTarget};
use karbeat_audio::context::DawContext;
use karbeat_audio::writer::AudioExportConfig;
use karbeat_core::core::file_manager::project_loader::load_daw_project;
use karbeat_core::core::project::ApplicationState;
use karbeat_core::core::project::{
    ProjectMetadata, generator::GeneratorInstance, transport::TransportState,
};
/// Maps the current project's metadata without cloning unrelated project state.
pub fn get_project_metadata<T, F>(ctx: &DawContext, mapper: F) -> anyhow::Result<T>
where
    F: Fn(&ProjectMetadata) -> T,
{
    Ok(mapper(&ctx.app_state.metadata))
}

/// Replaces project metadata, records history, and leaves audio-only state unchanged.
pub fn update_project_metadata(
    ctx: &mut DawContext,
    metadata: ProjectMetadata,
) -> anyhow::Result<ProjectMetadata> {
    let metadata = metadata.normalize_and_validate()?;
    ctx.edit("Edit Project Information", |edit| {
        *edit.metadata = metadata.clone();
        Ok(metadata)
    })
}

/// Maps the serialized project transport state.
pub fn get_transport_state<T, F>(ctx: &DawContext, mapper: F) -> anyhow::Result<T>
where
    F: Fn(&TransportState) -> T,
{
    Ok(mapper(&ctx.app_state.transport))
}

/// Maps every project generator instance into a caller-selected collection.
pub fn get_generator_list<C, U, M>(ctx: &DawContext, mapper: M) -> anyhow::Result<C>
where
    M: Fn(u64, &GeneratorInstance) -> U,
    C: FromIterator<U>,
{
    Ok(ctx
        .app_state
        .generator_pool
        .iter()
        .map(|(id, generator)| mapper(id.to_u64(), generator))
        .collect())
}

mod restore;
mod save;
pub use restore::{CompletedProjectRestore, PendingProjectRestore};
pub use save::{CompletedProjectSave, PendingChannelTemplateSave, PendingProjectSave};
pub(crate) use save::{
    PendingTrackCapture, begin_track_capture, capture_live_state, execute_track_capture,
    hosted_instance_with_handles,
};

pub fn begin_save_project(ctx: &DawContext, path_name: &str) -> PendingProjectSave {
    save::begin_save(ctx, Path::new(path_name))
}

pub fn execute_save_project(pending: PendingProjectSave) -> anyhow::Result<CompletedProjectSave> {
    save::execute_save(pending, Duration::from_secs(2))
}

pub fn commit_save_project(ctx: &mut DawContext, completed: CompletedProjectSave) {
    save::commit_save(ctx, completed);
}

/// Prepares to save a channel's effect chain as a template at `path_name`.
pub fn begin_save_channel_template(
    ctx: &DawContext,
    channel: MixerChannelTarget,
    path_name: &str,
) -> anyhow::Result<PendingChannelTemplateSave> {
    save::begin_channel_template_save(ctx, channel, Path::new(path_name))
}

/// Captures the chain's live plugin state and atomically writes the template. Needs no project
/// lock, and leaves the project unchanged.
pub fn execute_save_channel_template(pending: PendingChannelTemplateSave) -> anyhow::Result<()> {
    save::execute_channel_template_save(pending, Duration::from_secs(2))
}

/// Reads a project file into a staged state that remembers `path_name` as its project file.
pub fn load_project_file(path_name: &str) -> anyhow::Result<ApplicationState> {
    let mut loaded = load_daw_project(Path::new(path_name))?;
    loaded.session.set_file_path(Some(path_name.into()));
    Ok(loaded)
}

pub fn begin_loaded_project_restore(
    ctx: &DawContext,
    mut loaded: ApplicationState,
) -> anyhow::Result<PendingProjectRestore> {
    loaded.audio_config = ctx.app_state.audio_config.clone();
    loaded.clipboard = ctx.app_state.clipboard.clone();
    restore::begin_replace(ctx, loaded)
}

pub fn begin_project_restore(
    ctx: &DawContext,
    staged: ApplicationState,
) -> anyhow::Result<PendingProjectRestore> {
    restore::begin_replace(ctx, staged)
}

pub fn execute_project_restore(
    pending: PendingProjectRestore,
) -> anyhow::Result<CompletedProjectRestore> {
    restore::execute_replace(pending)
}

/// Publishes a replacement project. History belongs to the previous project and is cleared.
pub fn commit_project_restore(ctx: &mut DawContext, completed: CompletedProjectRestore) {
    restore::commit_replace(ctx, completed);
    ctx.clear_history();
}

/// Synchronizes live engine values, captures hosted state, and atomically saves the project.
pub fn save_project(ctx: &mut DawContext, path_name: &str) -> anyhow::Result<()> {
    let host_state_capture = ctx.host_state_capture.clone();
    save::save_project(
        ctx,
        Path::new(path_name),
        Duration::from_secs(2),
        move |identity, instance| host_state_capture.capture_state(identity, instance),
    )
}

/// Loads and migrates a project, restores runtime resources, hydrates the engine, and maps it.
pub fn load_project<T, F>(ctx: &mut DawContext, path_name: &str, mapper: F) -> anyhow::Result<T>
where
    F: FnOnce(&ApplicationState) -> T,
{
    let mut loaded = load_project_file(path_name)?;
    loaded.audio_config = ctx.app_state.audio_config.clone();
    loaded.clipboard = ctx.app_state.clipboard.clone();
    if restore::has_external(&loaded) || restore::has_external(&ctx.app_state) {
        restore::replace(ctx, loaded)?;
    } else {
        ctx.send_audio_command(AudioCommand::StopAndReset)
            .or_else(|error| {
                if ctx.command_sender.lock().is_none() {
                    Ok(())
                } else {
                    Err(error)
                }
            })?;
        ctx.load_project(loaded);
        ctx.broadcast_full_graph();
        if ctx.command_sender.lock().is_some() {
            ctx.send_audio_command(AudioCommand::SetBPM(ctx.app_state.transport.bpm))?;
            ctx.broadcast_loop_region();
            ctx.broadcast_punch_region();
            hydrate_live_audio_engine(ctx)?;
        }
    }
    ctx.clear_history();
    Ok(mapper(&ctx.app_state))
}

/// Renders the current project through an offline engine snapshot and reports export progress.
pub fn export_project<F>(
    ctx: &mut DawContext,
    output_path: &str,
    config: AudioExportConfig,
    options: RenderOptions,
    progress_callback: F,
) -> anyhow::Result<()>
where
    F: FnMut(f32) -> bool + Send,
{
    export_project_internal(ctx, output_path, config, options, progress_callback)
        .map_err(|e| anyhow::anyhow!("{}", e))?;

    Ok(())
}

pub fn begin_project_export(ctx: &DawContext) -> PendingAudioExport {
    begin_export(ctx)
}

pub fn execute_project_export<F>(
    pending: PendingAudioExport,
    output_path: &str,
    config: AudioExportConfig,
    options: RenderOptions,
    progress_callback: F,
) -> anyhow::Result<()>
where
    F: FnMut(f32) -> bool + Send,
{
    execute_export(pending, output_path, config, options, progress_callback)
        .map_err(|error| anyhow::anyhow!(error.to_string()))
}

/// Create a blank, new, default project.
/// Replaces project state with a blank project and fully rehydrates audio-thread state.
pub fn new_blank_project(ctx: &mut DawContext) -> anyhow::Result<ApplicationState> {
    let mut staged = ctx.app_state.clone();
    staged.new_blank_project();
    if restore::has_external(&ctx.app_state) {
        restore::replace(ctx, staged)?;
    } else {
        ctx.load_project(staged);
        ctx.broadcast_full_graph();
        if ctx.command_sender.lock().is_some() {
            ctx.send_audio_command(AudioCommand::SetBPM(ctx.app_state.transport.bpm))?;
            ctx.broadcast_loop_region();
            ctx.broadcast_punch_region();
            hydrate_live_audio_engine(ctx)?;
        }
    }
    ctx.clear_history();
    Ok(ctx.app_state.clone())
}

/// Rebuilds and publishes plugins, mixer values, routing, transport, and graph state.
pub fn hydrate_live_audio_engine(ctx: &mut DawContext) -> anyhow::Result<()> {
    if restore::has_external(&ctx.app_state) {
        return restore::replace(ctx, ctx.app_state.clone());
    }
    if ctx.command_sender.lock().is_none() {
        return Ok(());
    }
    // The plugins start over from the settings the project has.
    ctx.plugin_controls.clear();
    let dsp = ctx.audio_runtime_settings.read().requested_dsp;
    let command = restore::hydration_command(
        &ctx.app_state,
        &ctx.plugin_registry,
        &ctx.external_plugin_failures,
        dsp.sample_rate,
        dsp.block_size as usize,
    );
    ctx.send_audio_command(command)
}
