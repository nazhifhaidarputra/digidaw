//! Automation lanes.

use anyhow::{Context, bail, ensure};
use karbeat_audio::{commands::MixerChannelTarget, context::DawContext, event::PluginTarget};
use karbeat_core::{
    core::project::{
        AutomationCurveType, AutomationPoint, AutomationTarget, EffectAutomationTarget, EffectId,
        MasterAutomationTarget, MixerChannelParamTarget, ModulationSource, TrackAutomationTarget,
    },
    shared::id::AutomationId,
};
use karbeat_core_api::automation_api;
use karbeat_plugin_types::ParameterSpec;
use karbeat_utils::types::{BipolarF64, NormalizedF64};
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{lookup, session::Session, time::ticks};

/// Shape of the line from one point to the next.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Curve {
    #[default]
    Linear,
    /// Slow at the start and fast at the end.
    Exponential,
    /// Fast at the start and slow at the end.
    Logarithmic,
    SCurve,
    /// Holds the value until the next point.
    Step,
}

impl From<Curve> for AutomationCurveType {
    fn from(curve: Curve) -> Self {
        match curve {
            Curve::Linear => Self::Linear,
            Curve::Exponential => Self::Exponential,
            Curve::Logarithmic => Self::Logarithmic,
            Curve::SCurve => Self::SCurve,
            Curve::Step => Self::Step,
        }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct Point {
    pub beat: f64,
    /// Value in the units of the parameter, or the name of a choice.
    pub value: lookup::Value,
    #[serde(default)]
    pub curve: Curve,
    /// Bend of the line, from -1 to 1.
    #[serde(default)]
    pub tension: f64,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WriteAutomation {
    /// What to automate. One of `tempo`; `channel:volume` or `channel:pan`, such as
    /// `Lead:volume`; `plugin:parameter`, such as `Lead:filter0/cutoff` or
    /// `Lead/Delay:delay/wet_mix`; or `channel/effect:mix` for the mix of a whole effect.
    pub target: String,
    /// Points replace those the lane has between the first and the last of them.
    pub points: Vec<Point>,
    /// Replaces the whole lane instead.
    #[serde(default)]
    pub replace_all: bool,
}

fn channel_target(channel: MixerChannelTarget, param: MixerChannelParamTarget) -> AutomationTarget {
    match channel {
        MixerChannelTarget::Track(track_id) => AutomationTarget::Track {
            track_id,
            track_target: TrackAutomationTarget::MixerChannel(param),
        },
        MixerChannelTarget::Bus(bus_id) => AutomationTarget::Bus {
            bus_id,
            mix_target: param,
        },
        MixerChannelTarget::Master => {
            AutomationTarget::Master(MasterAutomationTarget::MixerChannel(param))
        }
    }
}

fn effect_param(
    ctx: &DawContext,
    plugin: PluginTarget,
    effect_id: EffectId,
    name: &str,
) -> anyhow::Result<MixerChannelParamTarget> {
    let parameters = lookup::parameters(ctx, plugin)?;
    let target = match lookup::parameter(&parameters, name) {
        Ok(spec) => EffectAutomationTarget::PluginParam {
            param_id: automatable(spec)?,
        },
        Err(_) if name.eq_ignore_ascii_case("mix") => EffectAutomationTarget::Mix,
        Err(error) => return Err(error),
    };
    Ok(MixerChannelParamTarget::Plugin { effect_id, target })
}

fn automatable(spec: &ParameterSpec) -> anyhow::Result<u32> {
    ensure!(spec.automatable, "{} cannot be automated", spec.path);
    Ok(spec.id)
}

/// Reads a target such as `Lead:filter0/cutoff`, and gives it with a name for its lane.
fn target(ctx: &DawContext, text: &str) -> anyhow::Result<(AutomationTarget, String)> {
    if text.eq_ignore_ascii_case("tempo") {
        let tempo = AutomationTarget::Master(MasterAutomationTarget::TempoBpm);
        return Ok((tempo, "Tempo".to_owned()));
    }
    let (owner, name) = text
        .rsplit_once(':')
        .context("Write the target as owner:parameter, such as Lead:volume")?;
    let fader = match name.to_ascii_lowercase().as_str() {
        "volume" => Some((MixerChannelParamTarget::Volume, "Volume")),
        "pan" => Some((MixerChannelParamTarget::Pan, "Pan")),
        _ => None,
    };
    if let (Some((param, label)), Ok(channel)) = (fader, lookup::channel(ctx, owner)) {
        return Ok((channel_target(channel, param), label.to_owned()));
    }

    let plugin = lookup::plugin(ctx, owner)?;
    let plugin_name = lookup::plugin_instance(ctx, plugin)?.name.clone();
    let (channel, effect) = match plugin {
        PluginTarget::Generator(generator_id) => {
            let parameters = lookup::parameters(ctx, plugin)?;
            let spec = lookup::parameter(&parameters, name)?;
            let target = AutomationTarget::Generator {
                generator_id,
                param_id: automatable(spec)?,
            };
            return Ok((target, format!("{} {}", spec.group, spec.name)));
        }
        PluginTarget::TrackEffect(id, effect) => (MixerChannelTarget::Track(id), effect),
        PluginTarget::BusEffect(id, effect) => (MixerChannelTarget::Bus(id), effect),
        PluginTarget::MasterEffect(effect) => (MixerChannelTarget::Master, effect),
    };
    let param = effect_param(ctx, plugin, effect, name)?;
    Ok((
        channel_target(channel, param),
        format!("{plugin_name} {name}"),
    ))
}

/// The lane that moves `target`, if there is one.
fn lane_of(ctx: &DawContext, target: &AutomationTarget) -> Option<AutomationId> {
    let app = &ctx.app_state;
    app.modulation_links
        .values()
        .filter(|link| link.prop.target == *target)
        .find_map(
            |link| match app.modulation_sources.get(link.prop.source_id) {
                Some(ModulationSource::Automation { lane_id }) => Some(*lane_id),
                _ => None,
            },
        )
}

pub fn write(session: &mut Session, request: &WriteAutomation) -> anyhow::Result<Value> {
    ensure!(!request.points.is_empty(), "Give at least one point");
    let (target, label) = target(&session.ctx, &request.target)?;
    let spec = automation_api::target_parameter_spec(&session.ctx, &target)?;
    let mut points = request
        .points
        .iter()
        .map(|point| {
            let value = point.value.for_parameter(&spec)?;
            ensure!(
                (-1.0..=1.0).contains(&point.tension),
                "The tension goes from -1 to 1"
            );
            let mut placed = AutomationPoint::with_curve(
                ticks(point.beat)?,
                NormalizedF64::from_range(value, spec.min, spec.max),
                point.curve.into(),
            );
            placed.tension = BipolarF64::new(point.tension);
            Ok(placed)
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    points.sort_by_key(|point| point.time_ticks);
    let range = match (request.replace_all, points.as_slice()) {
        (false, [only]) => only.time_ticks..=only.time_ticks,
        (false, [first, .., last]) => first.time_ticks..=last.time_ticks,
        _ => 0..=u32::MAX,
    };

    session.make_room(64)?;
    let total = session.ctx.edit_together("Write Automation", |ctx| {
        let id = match lane_of(ctx, &target) {
            Some(id) => id,
            None => add_lane(ctx, target, &label)?,
        };
        ctx.edit("Write Automation", |edit| {
            let lane = edit
                .automation_pool
                .get_mut(id)
                .context("The automation lane is gone")?;
            let old: Vec<_> = lane
                .points
                .iter()
                .filter(|point| range.contains(&point.time_ticks))
                .map(|point| point.id.to_u64())
                .collect();
            for point in old {
                // Shared regions remove the copies of a point along with it.
                lane.remove_point_mirrored(point);
            }
            for point in points {
                lane.add_point_mirrored(point);
            }
            Ok(lane.points.len())
        })
    })?;
    Ok(json!({ "target": request.target, "points": total }))
}

fn add_lane(
    ctx: &mut DawContext,
    target: AutomationTarget,
    label: &str,
) -> anyhow::Result<AutomationId> {
    let lane = match &target {
        AutomationTarget::Track { track_id, .. } => {
            let track = *track_id;
            automation_api::add_automation_lane_for_track(ctx, track, target, label, None)?
        }
        AutomationTarget::Bus { bus_id, .. } => {
            let bus = *bus_id;
            automation_api::add_automation_lane_for_bus(ctx, bus, target, label, None)?
        }
        AutomationTarget::Generator { .. } | AutomationTarget::Master(_) => {
            automation_api::add_automation_lane(ctx, target, label, None)?.0
        }
    };
    Ok(lane.id)
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RemoveAutomation {
    /// The automated target, written as in automation_write.
    pub target: String,
}

pub fn remove(session: &mut Session, request: &RemoveAutomation) -> anyhow::Result<Value> {
    session.make_room(64)?;
    let (target, _) = target(&session.ctx, &request.target)?;
    if lane_of(&session.ctx, &target).is_none() {
        bail!("{} is not automated", request.target);
    }
    automation_api::remove_automation_lane(&mut session.ctx, target)?;
    Ok(json!({ "removed": request.target }))
}
