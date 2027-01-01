//! What is in the project.

use karbeat_audio::{commands::MixerChannelTarget, context::DawContext};
use karbeat_core::core::project::{
    Clip, DawSource, GeneratorInstanceType, MixerChannel, ModulationSource, RoutingNode,
    SidechainRoute, TickScale,
};
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::{
    lookup,
    session::Session,
    time::beats,
    tools::{plugins, project::song_beats},
};

#[derive(Debug, Deserialize, JsonSchema)]
pub struct Inspect {
    /// Lists the clips of this track. The whole project without its clips if left out.
    pub track: Option<String>,
}

pub fn inspect(session: &Session, request: &Inspect) -> anyhow::Result<Value> {
    match &request.track {
        Some(name) => track_clips(&session.ctx, name),
        None => Ok(overview(session)),
    }
}

fn channel(ctx: &DawContext, target: MixerChannelTarget, channel: &MixerChannel) -> Value {
    let effects: Vec<_> = channel
        .effects
        .iter()
        .map(|effect| {
            let mut shown = Map::new();
            shown.insert("name".to_owned(), json!(effect.instance.name));
            if effect.instance.bypass {
                shown.insert("bypass".to_owned(), json!(true));
            }
            if effect.instance.mix.get_base() < 1.0 {
                shown.insert("mix".to_owned(), json!(effect.instance.mix.get_base()));
            }
            Value::Object(shown)
        })
        .collect();

    let node = lookup::routing_node(target);
    let routes = || {
        let routing = ctx.app_state.mixer.routing.iter();
        routing.filter(|route| route.source == node)
    };
    let output = routes()
        .find(|route| !route.is_send)
        .map(|route| node_name(ctx, route.destination));
    let sends: Vec<_> = routes()
        .filter(|route| route.is_send)
        .map(|route| {
            json!({
                "to": node_name(ctx, route.destination),
                "level": route.send_level.get(),
            })
        })
        .collect();
    json!({
        "name": lookup::channel_name(ctx, target),
        "volume_db": channel.volume.get_base().get(),
        "pan": channel.pan.get_base(),
        "mute": channel.mute,
        "solo": channel.solo,
        "effects": effects,
        "output": output,
        "sends": sends,
    })
}

fn node_name(ctx: &DawContext, node: RoutingNode) -> String {
    let sidechain =
        |target: MixerChannelTarget| format!("sidechain on {}", lookup::channel_name(ctx, target));
    match node {
        RoutingNode::Track(id) => lookup::channel_name(ctx, MixerChannelTarget::Track(id)),
        RoutingNode::Bus(id) => lookup::channel_name(ctx, MixerChannelTarget::Bus(id)),
        RoutingNode::Master => "master".to_owned(),
        RoutingNode::PluginSidechain(SidechainRoute::Generator(_)) => {
            "sidechain of an instrument".to_owned()
        }
        RoutingNode::PluginSidechain(SidechainRoute::TrackEffect(id, _)) => {
            sidechain(MixerChannelTarget::Track(id))
        }
        RoutingNode::PluginSidechain(SidechainRoute::BusEffect(id, _)) => {
            sidechain(MixerChannelTarget::Bus(id))
        }
        RoutingNode::PluginSidechain(SidechainRoute::MasterEffect(_)) => {
            sidechain(MixerChannelTarget::Master)
        }
    }
}

fn overview(session: &Session) -> Value {
    let ctx = &session.ctx;
    let app = &ctx.app_state;
    let mut ordered: Vec<_> = app.tracks.iter().collect();
    ordered.sort_by_key(|(_, track)| track.order_idx);
    let tracks: Vec<_> = ordered
        .into_iter()
        .map(|(id, track)| {
            let instrument = track.generator.as_ref().map(|generator| {
                let GeneratorInstanceType::Plugin(plugin) = &generator.instance_type;
                plugin.name.clone()
            });
            let strip = app
                .mixer
                .channels
                .get(id)
                .map(|strip| channel(ctx, MixerChannelTarget::Track(id), &strip.channel));
            json!({
                "id": id.to_u64(),
                "instrument": instrument,
                "clips": track.clips.len(),
                "channel": strip,
            })
        })
        .collect();
    let buses: Vec<_> = app
        .mixer
        .buses
        .iter()
        .map(|(id, bus)| channel(ctx, MixerChannelTarget::Bus(id), &bus.channel))
        .collect();

    let patterns: Vec<_> = app
        .pattern_pool
        .values()
        .map(|pattern| json!({ "name": pattern.name, "notes": pattern.notes.len() }))
        .collect();
    let sources: Vec<_> = app
        .asset_library
        .source_map
        .values()
        .map(|source| json!({ "name": source.name, "seconds": source.duration }))
        .collect();
    let mut markers: Vec<_> = app.timeline.markers.values().collect();
    markers.sort_by_key(|marker| marker.tick);
    let markers: Vec<_> = markers
        .into_iter()
        .map(|marker| json!({ "beat": beats(marker.tick), "name": marker.name }))
        .collect();

    json!({
        "name": app.metadata.name,
        "author": app.metadata.author,
        "genre": app.metadata.genre,
        "description": app.metadata.description,
        "path": session.path,
        "saved": app.session.is_saved(),
        "bpm": app.transport.bpm,
        "beats": song_beats(session),
        "markers": markers,
        "tracks": tracks,
        "buses": buses,
        "master": channel(ctx, MixerChannelTarget::Master, &app.mixer.master_bus),
        "patterns": patterns,
        "sources": sources,
        "automation": automation(ctx),
    })
}

fn automation(ctx: &DawContext) -> Vec<Value> {
    let app = &ctx.app_state;
    app.modulation_links
        .values()
        .filter_map(|link| {
            let source = app.modulation_sources.get(link.prop.source_id)?;
            let ModulationSource::Automation { lane_id } = source else {
                return None;
            };
            let lane = app.automation_pool.get(*lane_id)?;
            Some(json!({
                "lane": lane.label,
                "points": lane.points.len(),
                "enabled": lane.enabled,
            }))
        })
        .collect()
}

fn track_clips(ctx: &DawContext, name: &str) -> anyhow::Result<Value> {
    let id = lookup::track(ctx, name)?;
    let app = &ctx.app_state;
    let scale = TickScale::new(app.transport.bpm, app.audio_config.sample_rate);
    let content = |clip: &Clip| match clip.source {
        Some(DawSource::Midi(id)) => app.pattern_pool.get(id).map(|item| item.name.clone()),
        Some(DawSource::Audio(id)) => {
            let source = app.asset_library.source_map.get(id);
            source.map(|item| item.name.clone())
        }
        Some(DawSource::Automation(_)) | None => None,
    };
    let clips: Vec<_> = app
        .tracks
        .get(id)
        .into_iter()
        .flat_map(|track| &track.clips)
        .filter_map(|id| app.clips_pool.get(*id))
        .map(|clip| {
            json!({
                "plays": content(clip),
                "from": beats(clip.time.start_time_raw()),
                "to": clip.time.end_tick(scale).map(beats),
            })
        })
        .collect();

    let changed = plugins::GetParameters {
        plugin: name.to_owned(),
        filter: None,
        changed_only: true,
        details: false,
    };
    Ok(json!({
        "clips": clips,
        "instrument_settings": lookup::generator(ctx, name)
            .ok()
            .and_then(|_| plugins::shown_parameters(ctx, &changed).ok()),
    }))
}
