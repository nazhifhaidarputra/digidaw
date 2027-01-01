//! Which audio the drum pads play.

use anyhow::ensure;
use karbeat_audio::{context::DawContext, event::PluginTarget};
use karbeat_core::{
    core::{history::actions::PluginSettings, project::GeneratorId},
    shared::id::AudioSourceId,
};
use karbeat_plugin_api::traits::AudioPlugin;
use karbeat_plugins::generator::drum_pads::{DRUM_PADS_ID, DrumPads};
use karbeat_utils::hash::hash_str;

use super::preset_api::{builtin_instance, capture_settings, replace_settings};

/// The drum pads of generator `generator_id` as the project saves them.
fn drum_pads(ctx: &DawContext, generator_id: GeneratorId) -> anyhow::Result<DrumPads> {
    let plugin = builtin_instance(ctx, PluginTarget::Generator(generator_id))?;
    ensure!(
        plugin.registry_id == hash_str(DRUM_PADS_ID),
        "Generator {generator_id} has no drum pads"
    );

    let mut pads = DrumPads::default();
    pads.set_state(&plugin.plugin_state);
    Ok(pads)
}

/// The audio source on each pad, from the first one.
pub fn drum_pad_sources(
    ctx: &DawContext,
    generator_id: GeneratorId,
) -> anyhow::Result<Vec<Option<AudioSourceId>>> {
    let pads = drum_pads(ctx, generator_id)?;
    Ok(pads
        .sources()
        .iter()
        .map(|source| source.map(AudioSourceId::from_u64))
        .collect())
}

/// Puts audio sources on pads, or takes them off with `None`, as one undoable step. Pads count
/// from 0. Sounding pads stop.
pub fn set_drum_pad_sources(
    ctx: &mut DawContext,
    generator_id: GeneratorId,
    changes: &[(usize, Option<AudioSourceId>)],
) -> anyhow::Result<()> {
    let target = PluginTarget::Generator(generator_id);
    drum_pads(ctx, generator_id)?;
    capture_settings(ctx, target);

    let mut pads = drum_pads(ctx, generator_id)?;
    let before = *pads.sources();
    for (pad, source) in changes {
        if let Some(source) = source {
            ensure!(
                ctx.app_state.asset_library.source_map.contains_key(*source),
                "Audio source {source} not found"
            );
        }
        ensure!(
            pads.set_source(*pad, source.map(AudioSourceId::to_u64)),
            "There is no pad {pad}"
        );
    }
    if *pads.sources() == before {
        return Ok(());
    }

    let preset = builtin_instance(ctx, target)?.preset.clone();
    replace_settings(
        ctx,
        target,
        "Change Pad Audio",
        PluginSettings {
            state: pads.get_state(),
            preset,
        },
    )
}
