//! Audio files and the sampler.

use anyhow::{Context, Error, bail, ensure};
use karbeat_core_api::{audio_waveform_api, plugin_api, undo};
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::absolute;

use crate::{lookup, session::Session};

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ImportSource {
    /// Path of an audio file. The project keeps a copy of it when it is saved.
    pub path: String,
}

pub fn import(session: &mut Session, request: &ImportSource) -> anyhow::Result<Value> {
    session.make_room(64)?;
    let path = audio_file(&request.path)?;
    let id = audio_waveform_api::add_audio_source(&mut session.ctx, &path)?;
    let source = session
        .ctx
        .app_state
        .asset_library
        .source_map
        .get(id)
        .context("The audio source was not added")?;
    Ok(json!({
        "source": source.name,
        "id": id.to_u64(),
        "seconds": source.duration,
    }))
}

fn audio_file(path: &str) -> anyhow::Result<String> {
    let path = absolute(path)?;
    ensure!(path.is_file(), "{} is not a file", path.display());
    let path = path.to_str().context("The path is not valid UTF-8")?;
    Ok(path.to_owned())
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReplaceSource {
    /// Name of the audio source to replace.
    pub source: String,
    /// Path of the audio file that takes its place.
    pub path: String,
}

pub fn replace(session: &mut Session, request: &ReplaceSource) -> anyhow::Result<Value> {
    session.make_room(64)?;
    let id = lookup::source(&session.ctx, &request.source)?;
    let path = audio_file(&request.path)?;
    let audio = audio_waveform_api::decode_replacement_audio(&path)?;
    if audio_waveform_api::replace_audio_source(&mut session.ctx, id, audio)? {
        undo(&mut session.ctx).map_err(Error::msg)?;
        bail!(
            "{} has edits that only the app can render again",
            request.source
        );
    }
    let source = session
        .ctx
        .app_state
        .asset_library
        .source_map
        .get(id)
        .context("The audio source is gone")?;
    Ok(json!({ "source": source.name, "seconds": source.duration }))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetSamplerSource {
    /// Track with a Sampler.
    pub track: String,
    /// Name of an audio source. Without it the Sampler is emptied.
    pub source: Option<String>,
}

pub fn set_sampler(session: &mut Session, request: &SetSamplerSource) -> anyhow::Result<Value> {
    session.make_room(64)?;
    let generator = lookup::generator(&session.ctx, &request.track)?;
    let source = request
        .source
        .as_ref()
        .map(|name| lookup::source(&session.ctx, name))
        .transpose()?;
    plugin_api::set_sampler_source(&mut session.ctx, generator, source)?;
    Ok(json!({ "track": request.track, "source": request.source }))
}
