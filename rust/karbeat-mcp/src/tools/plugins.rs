//! Built-in plugins and their parameters.

use karbeat_audio::{context::DawContext, event::PluginTarget};
use karbeat_core_api::plugin_api;
use karbeat_plugin_types::{ParameterSpec, ParameterValueType};
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

use crate::{
    lookup::{self, PluginKind},
    session::Session,
};

pub fn list(session: &Session) -> Value {
    let names = |kind| -> Vec<String> {
        lookup::registry(&session.ctx, kind)
            .into_iter()
            .map(|(_, name)| name)
            .collect()
    };
    json!({
        "instruments": names(PluginKind::Instrument),
        "effects": names(PluginKind::Effect),
    })
}

/// A parameter value the way requests write it.
pub fn shown(spec: &ParameterSpec, value: f32) -> Value {
    if let Some(choice) = lookup::choice_of(spec, value) {
        return json!(choice);
    }
    match spec.value_type {
        ParameterValueType::Bool => json!(value >= 0.5),
        _ => json!((f64::from(value) * 1e4).round() / 1e4),
    }
}

/// Sets parameters as part of the edit that is open.
pub fn set(
    ctx: &mut DawContext,
    target: PluginTarget,
    values: &BTreeMap<String, lookup::Value>,
) -> anyhow::Result<()> {
    if values.is_empty() {
        return Ok(());
    }
    // Everything is checked before anything changes, so a typo leaves the plugin alone.
    let parameters = lookup::parameters(ctx, target)?;
    let changes = values
        .iter()
        .map(|(name, value)| {
            let spec = lookup::parameter(&parameters, name)?;
            Ok((spec.id, value.for_parameter(spec)?))
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    for (id, value) in changes {
        plugin_api::set_plugin_parameter(ctx, &target, id, narrowed(value))?;
    }
    Ok(())
}

#[allow(
    clippy::as_conversions,
    reason = "parameters are 32-bit numbers in the engine, and the value is within their limits"
)]
fn narrowed(value: f64) -> f32 {
    value as f32
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetParameters {
    /// A track name for its instrument, or `channel/effect`, where the effect is its name or
    /// its place in the chain, counted from 1.
    pub plugin: String,
    /// Shows only parameters with this in their path, group, or name, such as `filter0`.
    pub filter: Option<String>,
    /// Shows only parameters that differ from their default.
    #[serde(default)]
    pub changed_only: bool,
    /// Adds limits, defaults, and choices.
    #[serde(default)]
    pub details: bool,
}

pub fn get(session: &Session, request: &GetParameters) -> anyhow::Result<Value> {
    shown_parameters(&session.ctx, request)
}

/// The parameters a request asks for, by path.
pub fn shown_parameters(ctx: &DawContext, request: &GetParameters) -> anyhow::Result<Value> {
    let target = lookup::plugin(ctx, &request.plugin)?;
    let filter = request.filter.as_ref().map(|filter| filter.to_lowercase());
    let mut entries = Map::new();
    for (spec, value) in lookup::parameters(ctx, target)? {
        let text = format!("{} {}/{}", spec.path, spec.group, spec.name).to_lowercase();
        if filter.as_ref().is_some_and(|filter| !text.contains(filter)) {
            continue;
        }
        let slack = (spec.max - spec.min).abs() * 1e-6;
        if request.changed_only && (f64::from(value) - spec.default_value).abs() <= slack {
            continue;
        }
        let current = shown(&spec, value);
        let entry = if request.details {
            json!({
                "value": current,
                "name": format!("{}/{}", spec.group, spec.name),
                "min": spec.min,
                "max": spec.max,
                "default": spec.default_value,
                "choices": spec.choices,
                "automatable": spec.automatable,
            })
        } else {
            current
        };
        entries.insert(spec.path, entry);
    }
    Ok(Value::Object(entries))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetParameters {
    /// A track name for its instrument, or `channel/effect`.
    pub plugin: String,
    /// New values by path, such as `filter0/cutoff`, or by name.
    pub values: BTreeMap<String, lookup::Value>,
}

pub fn set_values(session: &mut Session, request: &SetParameters) -> anyhow::Result<Value> {
    session.make_room(request.values.len().saturating_add(16))?;
    let target = lookup::plugin(&session.ctx, &request.plugin)?;
    session
        .ctx
        .edit_together("Change Parameters", |ctx| set(ctx, target, &request.values))?;
    Ok(json!({ "changed": request.values.len() }))
}
