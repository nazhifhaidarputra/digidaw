//! Presets of built-in plugins.
//!
//! The saved ones are in `<app support>/presets`, in one folder per plugin.

use karbeat_core_api::{
    jobs::{JobClass, JobKind, JobSpec},
    preset_api,
};
use karbeat_plugin_api::types::PresetInfo;

use crate::api::{
    context::{DawContext, project_ctx, read_ctx},
    jobs::run_job,
    plugin::UiPluginTarget,
    settings::presets_folder,
};

/// A preset that a plugin brings with it.
#[derive(Clone, Debug)]
pub struct UiPresetInfo {
    pub name: String,
    /// Heading the preset is listed under, which can be empty.
    pub category: String,
}

impl From<PresetInfo> for UiPresetInfo {
    fn from(preset: PresetInfo) -> Self {
        Self {
            name: preset.name,
            category: preset.category,
        }
    }
}

/// The presets a built-in plugin can be set to.
#[derive(Clone, Debug)]
pub struct UiPluginPresets {
    /// Presets the plugin brings with it.
    pub factory: Vec<UiPresetInfo>,
    /// Names of the presets the user saved, in alphabetical order.
    pub saved: Vec<String>,
    /// Name of the one the plugin was last set to. It may no longer exist.
    pub current: Option<String>,
}

pub fn get_plugin_presets(
    ctx: &DawContext,
    target: UiPluginTarget,
) -> anyhow::Result<UiPluginPresets> {
    let folder = presets_folder()?;
    read_ctx!(ctx);
    let presets = preset_api::plugin_presets(ctx, target.into(), &folder)?;
    Ok(UiPluginPresets {
        factory: presets.factory.into_iter().map(Into::into).collect(),
        saved: presets.saved,
        current: presets.current,
    })
}

/// Sets a plugin to preset `index` of those it brings with it.
pub fn load_factory_preset(
    ctx: &DawContext,
    target: UiPluginTarget,
    index: u32,
) -> anyhow::Result<()> {
    project_ctx!(ctx);
    let index = usize::try_from(index).unwrap_or(usize::MAX);
    preset_api::load_factory_preset(ctx, target.into(), index)
}

/// Sets a plugin to what it is when it is added.
pub fn load_default_plugin_settings(
    ctx: &DawContext,
    target: UiPluginTarget,
) -> anyhow::Result<()> {
    project_ctx!(ctx);
    preset_api::load_default_settings(ctx, target.into())
}

/// Saves what a plugin is set to as the preset `name`, with the audio it plays. A preset that is
/// already called that is an error, unless `replace` is set.
pub async fn save_plugin_preset(
    ctx: &DawContext,
    target: UiPluginTarget,
    name: String,
    replace: bool,
) -> Result<(), String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PresetSave, JobClass::Control),
        move |_| save_blocking(&ctx, target, &name, replace).map_err(|error| format!("{error:#}")),
    )
    .await
}

fn save_blocking(
    ctx: &DawContext,
    target: UiPluginTarget,
    name: &str,
    replace: bool,
) -> anyhow::Result<()> {
    let folder = presets_folder()?;
    let operation = ctx.begin_project_operation();
    let pending = preset_api::begin_save_preset(
        &mut operation.write_core(),
        target.into(),
        &folder,
        name,
        replace,
    )?;
    let completed = preset_api::execute_save_preset(pending)?;
    preset_api::commit_save_preset(&mut operation.write_core(), completed);
    Ok(())
}

/// Sets a plugin to the saved preset `name`, and adds the audio of the preset to the project.
pub async fn load_plugin_preset(
    ctx: &DawContext,
    target: UiPluginTarget,
    name: String,
) -> Result<(), String> {
    let ctx = ctx.clone();
    run_job(
        JobSpec::new(JobKind::PresetLoad, JobClass::Control),
        move |_| load_blocking(&ctx, target, &name).map_err(|error| format!("{error:#}")),
    )
    .await
}

fn load_blocking(ctx: &DawContext, target: UiPluginTarget, name: &str) -> anyhow::Result<()> {
    let folder = presets_folder()?;
    let operation = ctx.begin_project_operation();
    let pending =
        preset_api::begin_load_preset(&mut operation.write_core(), target.into(), &folder, name)?;
    let completed = preset_api::execute_load_preset(pending)?;
    preset_api::commit_load_preset(&mut operation.write_core(), completed)
}

/// Deletes the saved preset `name`. Plugins that are set to it keep their settings.
pub fn delete_plugin_preset(
    ctx: &DawContext,
    target: UiPluginTarget,
    name: String,
) -> anyhow::Result<()> {
    let folder = presets_folder()?;
    read_ctx!(ctx);
    preset_api::delete_preset(ctx, target.into(), &folder, &name)
}
