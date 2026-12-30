use std::{any::Any, fmt::Debug};

use karbeat_utils::{
    audio::{Db, Linear},
    types::*,
};
use num_traits::ToPrimitive;
use serde::{Deserialize, Serialize};

fn f64_to_f32(value: f64) -> f32 {
    value.to_f32().unwrap_or_else(|| {
        if value.is_nan() {
            f32::NAN
        } else if value.is_sign_negative() {
            f32::NEG_INFINITY
        } else {
            f32::INFINITY
        }
    })
}

fn f64_to_i32(value: f64) -> i32 {
    value.to_i32().unwrap_or_else(|| {
        if value.is_nan() {
            0
        } else if value.is_sign_negative() {
            i32::MIN
        } else {
            i32::MAX
        }
    })
}

fn f64_to_usize(value: f64) -> usize {
    value.to_usize().unwrap_or_else(|| {
        if value.is_nan() || value.is_sign_negative() {
            0
        } else {
            usize::MAX
        }
    })
}

fn usize_to_f64(value: usize) -> f64 {
    ToPrimitive::to_f64(&value).unwrap_or(f64::MAX)
}

pub trait Normalizable: ParamType {}
impl Normalizable for f32 {}
impl Normalizable for f64 {}
impl Normalizable for i32 {}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ParameterValueType {
    Float,
    Int,
    Bool,
    Choice,
}

fn parameter_automatable_default() -> bool {
    true
}

/// Generic description of a parameter spec for UI generation
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParameterSpec {
    pub id: u32,
    pub path: String,
    pub name: String,
    pub group: String, // e.g., "Oscillator 1", "Master"
    pub value: f64,    // Current value upgraded to f64
    pub min: f64,
    pub max: f64,
    pub default_value: f64,
    pub step: f64, // 0.0 for continuous
    pub value_type: ParameterValueType,
    pub choices: Vec<String>, // Labels for Choice type (index = value)
    /// Whether hosts may create automation lanes for this parameter.
    #[serde(default = "parameter_automatable_default")]
    pub automatable: bool,
}

impl ParameterSpec {
    /// Create a new float parameter (now uses f64 internally but retains f32 backward compatibility in name if desired)
    pub fn new_float(
        id: u32,
        name: &str,
        group: &str,
        val: f64,
        min: f64,
        max: f64,
        default: f64,
        step: f64,
    ) -> Self {
        Self {
            id,
            path: String::new(),
            name: name.to_string(),
            group: group.to_string(),
            value: val,
            min,
            max,
            default_value: default,
            step,
            value_type: ParameterValueType::Float,
            choices: Vec::new(),
            automatable: true,
        }
    }

    /// Create a new boolean parameter
    pub fn new_bool(id: u32, name: &str, group: &str, val: bool, default: bool) -> Self {
        Self {
            id,
            path: String::new(),
            name: name.to_string(),
            group: group.to_string(),
            value: if val { 1.0 } else { 0.0 },
            min: 0.0,
            max: 1.0,
            default_value: if default { 1.0 } else { 0.0 },
            step: 1.0,
            value_type: ParameterValueType::Bool,
            choices: Vec::new(),
            automatable: true,
        }
    }

    /// Create a new choice parameter
    pub fn new_choice(
        id: u32,
        name: &str,
        group: &str,
        val: u32,
        choices: Vec<String>,
        default: u32,
    ) -> Self {
        Self {
            id,
            path: String::new(),
            name: name.to_string(),
            group: group.to_string(),
            value: f64::from(val),
            min: 0.0,
            max: usize_to_f64(choices.len().saturating_sub(1)),
            default_value: f64::from(default),
            step: 1.0,
            value_type: ParameterValueType::Choice,
            choices,
            automatable: true,
        }
    }
}

#[cfg(test)]
mod parameter_spec_tests {
    use super::*;

    #[test]
    fn missing_automatable_field_defaults_to_true() {
        let json = r#"{
            "id": 1,
            "path": "filter/cutoff",
            "name": "Cutoff",
            "group": "Filter",
            "value": 0.5,
            "min": 0.0,
            "max": 1.0,
            "default_value": 0.5,
            "step": 0.0,
            "value_type": "Float",
            "choices": []
        }"#;

        let result = serde_json::from_str::<ParameterSpec>(json);
        assert!(result.is_ok());
        if let Ok(spec) = result {
            assert!(spec.automatable);
        }
    }
}

pub trait ParamType: Copy + Clone + Debug + PartialEq + Any {
    type Smoother: Clone + Debug + PartialEq + Serialize + for<'a> Deserialize<'a>;
    fn create_smoother(val: Self) -> Self::Smoother;
    fn update_smoother_target(smoother: &mut Self::Smoother, target: Self);

    fn from_f64_clamped(val: f64, bounds: &ParamBounds<Self>) -> Self;
    fn from_f64(val: f64) -> Self;
    fn to_f64(self) -> f64;
    fn clamp_value(self, bounds: &ParamBounds<Self>) -> Self;
    /// Whether the value can be stored and processed; floats reject NaN and infinity.
    fn is_valid(self) -> bool {
        true
    }
}

impl ParamType for f32 {
    type Smoother = ParameterSmoother;
    fn create_smoother(val: Self) -> Self::Smoother {
        ParameterSmoother::new(f64::from(val), 1.0)
    }
    fn update_smoother_target(smoother: &mut Self::Smoother, target: Self) {
        smoother.set_target(f64::from(target));
    }

    fn from_f64_clamped(val: f64, bounds: &ParamBounds<Self>) -> Self {
        match bounds {
            // Note: Since min/max are now type T (f32 in this impl), we cast val to f32.
            ParamBounds::Continuous { min, max, .. } => f64_to_f32(val).clamp(*min, *max),
            _ => f64_to_f32(val),
        }
    }
    fn from_f64(val: f64) -> Self {
        f64_to_f32(val)
    }
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    fn clamp_value(self, bounds: &ParamBounds<Self>) -> Self {
        match bounds {
            ParamBounds::Continuous { min, max, .. } => self.clamp(*min, *max),
            _ => self,
        }
    }
    fn is_valid(self) -> bool {
        self.is_finite()
    }
}

/// Rounds `value` to the precision the host exchanges parameters in.
///
/// Hosts set, save and restore parameter values as `f32`. An `f64` parameter holding more
/// precision than that, such as a default of 0.35, would play differently from the same
/// parameter restored from saved state (a reopened project, or the copy an export renders).
fn host_precision(value: f64) -> f64 {
    f64::from(f64_to_f32(value))
}

impl ParamType for f64 {
    type Smoother = ParameterSmoother;
    fn create_smoother(val: Self) -> Self::Smoother {
        ParameterSmoother::new(val, 1.0)
    }
    fn update_smoother_target(smoother: &mut Self::Smoother, target: Self) {
        smoother.set_target(target);
    }
    fn from_f64_clamped(val: f64, bounds: &ParamBounds<Self>) -> Self {
        host_precision(match bounds {
            ParamBounds::Continuous { min, max, .. } => val.clamp(*min, *max),
            _ => val,
        })
    }
    fn from_f64(val: f64) -> Self {
        val
    }
    fn to_f64(self) -> f64 {
        self
    }
    fn clamp_value(self, bounds: &ParamBounds<Self>) -> Self {
        host_precision(match bounds {
            ParamBounds::Continuous { min, max, .. } => self.clamp(*min, *max),
            _ => self,
        })
    }
    fn is_valid(self) -> bool {
        self.is_finite()
    }
}

/// Lets a gain type be a parameter by handling its number like the plain float it wraps.
macro_rules! impl_gain_param_type {
    ($scale:ident, $float:ty) => {
        impl ParamType for $scale<$float> {
            type Smoother = ParameterSmoother;

            fn create_smoother(val: Self) -> Self::Smoother {
                <$float>::create_smoother(val.get())
            }
            fn update_smoother_target(smoother: &mut Self::Smoother, target: Self) {
                <$float>::update_smoother_target(smoother, target.get());
            }

            fn from_f64_clamped(val: f64, bounds: &ParamBounds<Self>) -> Self {
                Self::from_f64(val).clamp_value(bounds)
            }
            fn from_f64(val: f64) -> Self {
                Self::new(<$float>::from_f64(val))
            }
            fn to_f64(self) -> f64 {
                self.get().to_f64()
            }
            fn clamp_value(self, bounds: &ParamBounds<Self>) -> Self {
                let ParamBounds::Continuous { min, max, step } = bounds else {
                    return self;
                };

                Self::new(self.get().clamp_value(&ParamBounds::Continuous {
                    min: min.get(),
                    max: max.get(),
                    step: step.get(),
                }))
            }
            fn is_valid(self) -> bool {
                self.is_finite()
            }
        }
    };
}

impl_gain_param_type!(Db, f32);
impl_gain_param_type!(Db, f64);
impl_gain_param_type!(Linear, f32);
impl_gain_param_type!(Linear, f64);

impl ParamType for i32 {
    fn from_f64_clamped(val: f64, bounds: &ParamBounds<Self>) -> Self {
        match bounds {
            ParamBounds::Discrete { min, max, .. } => {
                f64_to_i32(val.round().clamp(f64::from(*min), f64::from(*max)))
            }
            _ => f64_to_i32(val.round()),
        }
    }
    fn from_f64(val: f64) -> Self {
        f64_to_i32(val.round())
    }
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    fn clamp_value(self, bounds: &ParamBounds<Self>) -> Self {
        match bounds {
            ParamBounds::Discrete { min, max, .. } => self.clamp(*min, *max),
            _ => self,
        }
    }

    type Smoother = ();

    fn create_smoother(_: Self) -> Self::Smoother {}

    fn update_smoother_target(_: &mut Self::Smoother, _: Self) {}
}

impl ParamType for bool {
    fn from_f64_clamped(val: f64, _bounds: &ParamBounds<Self>) -> Self {
        val >= 0.5
    }
    fn from_f64(val: f64) -> Self {
        val >= 0.5
    }
    fn to_f64(self) -> f64 {
        if self { 1.0 } else { 0.0 }
    }
    fn clamp_value(self, _bounds: &ParamBounds<Self>) -> Self {
        self
    }

    type Smoother = ();

    fn create_smoother(_val: Self) -> Self::Smoother {
        ()
    }

    fn update_smoother_target(_smoother: &mut Self::Smoother, target: Self) {
        ()
    }
}

// Enum/Choice Implementation (using usize)
impl ParamType for usize {
    fn from_f64_clamped(val: f64, bounds: &ParamBounds<Self>) -> Self {
        match bounds {
            ParamBounds::Choice { count, .. } => {
                let max_idx = usize_to_f64(count.saturating_sub(1));
                f64_to_usize(val.round().clamp(0.0, max_idx))
            }
            _ => f64_to_usize(val.round()),
        }
    }
    fn from_f64(val: f64) -> Self {
        f64_to_usize(val.round())
    }
    fn to_f64(self) -> f64 {
        usize_to_f64(self)
    }
    fn clamp_value(self, bounds: &ParamBounds<Self>) -> Self {
        match bounds {
            ParamBounds::Choice { count, .. } => {
                let max_idx = count.saturating_sub(1);
                self.clamp(0, max_idx)
            }
            _ => self,
        }
    }

    type Smoother = ();

    fn create_smoother(_val: Self) -> Self::Smoother {}

    fn update_smoother_target(_smoother: &mut Self::Smoother, _target: Self) {}
}

/// A trait that allows an enum to be used safely as an automated parameter.
pub trait EnumParam: Copy + Clone + Debug + PartialEq + Any {
    /// Convert the enum to a raw usize index
    fn to_index(self) -> usize;
    /// Safely convert a usize index back to the enum (falling back to a default if out of bounds)
    fn from_index(index: usize) -> Self;
    /// Provide string labels for the UI
    fn variants() -> &'static [&'static str];
}

impl<T: EnumParam> ParamType for T {
    fn from_f64_clamped(val: f64, _bounds: &ParamBounds<Self>) -> Self {
        // Clamp the float to the exact number of enum variants
        let max_idx = usize_to_f64(T::variants().len().saturating_sub(1));
        let idx = f64_to_usize(val.round().clamp(0.0, max_idx));
        T::from_index(idx)
    }

    fn from_f64(val: f64) -> Self {
        T::from_index(f64_to_usize(val.round()))
    }

    fn to_f64(self) -> f64 {
        usize_to_f64(self.to_index())
    }

    fn clamp_value(self, _bounds: &ParamBounds<Self>) -> Self {
        let max_idx = T::variants().len().saturating_sub(1);
        let idx = self.to_index().clamp(0, max_idx);
        T::from_index(idx)
    }

    type Smoother = ();

    fn create_smoother(_val: Self) -> Self::Smoother {}

    fn update_smoother_target(_smoother: &mut Self::Smoother, _target: Self) {}
}

/// Defines the constraints and behavior of a parameter.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ParamBounds<T> {
    Continuous { min: T, max: T, step: T },
    Discrete { min: T, max: T, step: T },
    Toggle,
    Choice { count: usize, labels: Vec<String> },
}

/// A strictly typed, thread-safe parameter wrapper for DSP plugins.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Param<T: ParamType> {
    pub id: u32,
    pub name: String,
    pub group: String,

    default_value: T,

    /// The value set by the user via the UI (no automation applied)
    base_value: T,

    /// The actual value used by the DSP thread (base_value + automation)
    current_value: T,

    is_automated: bool,

    /// Set when the user changed this parameter by hand. Automation and modulation are ignored
    /// until the transport seeks or playback starts/stops.
    #[serde(default)]
    manually_overridden: bool,

    pub bounds: ParamBounds<T>,

    pub smoother: T::Smoother,
}

impl<T: ParamType> Param<T> {
    /// Read the final, automation-applied value for DSP processing.
    #[inline(always)]
    pub fn get(&self) -> T {
        self.current_value
    }

    /// Read the baseline UI value.
    pub fn get_base(&self) -> T {
        self.base_value
    }

    /// Set the baseline value (e.g., when the user turns a knob in the UI).
    /// This automatically updates the `current_value` and clamps it to valid bounds.
    /// Non-finite floats are ignored, since they cannot be saved or processed.
    pub fn set_base(&mut self, value: T) {
        if !value.is_valid() {
            return;
        }
        let clamped = value.clamp_value(&self.bounds);
        self.base_value = clamped;

        // If no automation is currently overriding it, update current_value immediately.
        if !self.is_automated {
            self.current_value = clamped;
            T::update_smoother_target(&mut self.smoother, self.current_value);
        }
    }

    /// Gives this parameter its own factory default and starts from it. For plugins that share
    /// a block of parameters, but not its defaults.
    pub fn set_default(&mut self, value: T) {
        self.set_base(value);
        self.default_value = self.base_value;
    }

    /// Sets the base value from a user edit and suspends automation for this parameter.
    pub fn set_base_manual(&mut self, value: T) {
        self.manually_overridden = true;
        self.set_base(value);
    }

    /// Sets the base value from a user edit and suspends automation for this parameter.
    pub fn set_base_manual_from_f64(&mut self, raw_value: f64) {
        self.manually_overridden = true;
        self.set_base_from_f64(raw_value);
    }

    /// Clear the manual override so automation and modulation can drive this parameter again.
    ///
    /// The engine calls this when the transport seeks or playback starts/stops, matching the
    /// point where a user edit stops taking precedence over automation.
    pub fn clear_manual_override(&mut self) {
        self.manually_overridden = false;
    }

    /// Whether the user changed this parameter by hand since the last transport reset.
    pub fn is_manually_overridden(&self) -> bool {
        self.manually_overridden
    }

    pub fn is_automated(&self) -> bool {
        self.is_automated
    }

    pub fn enable_automation(&mut self) {
        self.is_automated = true;
    }

    pub fn disable_automation(&mut self) {
        self.is_automated = false;
    }

    /// Like [`Self::set_base`], for a plain number in the parameter's own unit.
    pub fn set_base_from_f64(&mut self, raw_value: f64) {
        if raw_value.is_nan() {
            return;
        }
        let clamped = T::from_f64_clamped(raw_value, &self.bounds);
        self.base_value = clamped;

        // If no automation is currently overriding it, update current_value immediately.
        if !self.is_automated {
            self.current_value = clamped;
            T::update_smoother_target(&mut self.smoother, self.current_value);
        }
    }

    /// Apply an automation frame from the sequencer.
    /// This modifies `current_value` but leaves `base_value` untouched.
    pub fn apply_automation(&mut self, automated_val: T) {
        if self.manually_overridden {
            return;
        }
        let denormalized = self.denormalize(NormalizedF64::new(automated_val.to_f64()));
        self.current_value = T::from_f64_clamped(denormalized.to_f64(), &self.bounds);
        T::update_smoother_target(&mut self.smoother, self.current_value);
    }

    pub fn apply_automation_from_f64(&mut self, automated_val: f64) {
        if self.manually_overridden {
            return;
        }
        let denormalized = self.denormalize(NormalizedF64::new(automated_val));
        self.current_value = T::from_f64_clamped(denormalized.to_f64(), &self.bounds);
        T::update_smoother_target(&mut self.smoother, self.current_value);
    }

    /// Clear automation and snap back to the user's base value.
    pub fn clear_automation(&mut self) {
        self.current_value = self.base_value;
        T::update_smoother_target(&mut self.smoother, self.current_value);
    }

    pub fn to_spec(&self) -> ParameterSpec {
        ParameterSpec {
            id: self.id,
            path: String::new(),
            name: self.name.to_string(),
            group: self.group.to_string(),
            value: self.get_base().to_f64(),
            min: match &self.bounds {
                ParamBounds::Continuous { min, .. } => min.to_f64(),
                ParamBounds::Discrete { min, .. } => min.to_f64(),
                ParamBounds::Toggle => 0.0,
                ParamBounds::Choice { .. } => 0.0,
            },
            max: match &self.bounds {
                ParamBounds::Continuous { max, .. } => max.to_f64(),
                ParamBounds::Discrete { max, .. } => max.to_f64(),
                ParamBounds::Toggle => 1.0,
                ParamBounds::Choice { count, .. } => usize_to_f64(count.saturating_sub(1)),
            },
            // Use the immutable factory default, not the current base_value.
            // This ensures the UI "reset to default" always resets to the
            // originally defined parameter default (e.g. 0 dB for volume).
            default_value: self.default_value.to_f64(),
            step: match &self.bounds {
                ParamBounds::Continuous { step, .. } => step.to_f64(),
                ParamBounds::Discrete { step, .. } => step.to_f64(),
                _ => 1.0, // Toggle and Choice inherently step by 1
            },
            value_type: match &self.bounds {
                ParamBounds::Continuous { .. } => ParameterValueType::Float,
                ParamBounds::Discrete { .. } => ParameterValueType::Int,
                ParamBounds::Toggle => ParameterValueType::Bool,
                ParamBounds::Choice { .. } => ParameterValueType::Choice,
            },
            choices: match &self.bounds {
                ParamBounds::Choice { labels, .. } => {
                    labels.iter().map(|s| s.to_string()).collect()
                }
                _ => vec![],
            },
            automatable: true,
        }
    }

    pub fn normalize_value(&self, value: T) -> NormalizedF64 {
        let (min_f, max_f) = match &self.bounds {
            ParamBounds::Continuous { min, max, .. } | ParamBounds::Discrete { min, max, .. } => {
                (min.to_f64(), max.to_f64())
            }
            ParamBounds::Toggle => (0.0, 1.0),
            ParamBounds::Choice { count, .. } => (0.0, usize_to_f64(count.saturating_sub(1))),
        };

        NormalizedF64::from_range(value.to_f64(), min_f, max_f)
    }

    /// Normalize the current (automation-applied) value to [0.0, 1.0].
    #[inline]
    pub fn normalize(&self) -> NormalizedF64 {
        self.normalize_value(self.current_value)
    }

    /// Normalize the base (UI) value to [0.0, 1.0].
    #[inline]
    pub fn normalize_base(&self) -> NormalizedF64 {
        self.normalize_value(self.base_value)
    }

    /// Convert a normalized [0.0, 1.0] value back to the parameter's native type `T`.
    pub fn denormalize(&self, normalized: NormalizedF64) -> T {
        let (min_f, max_f) = match &self.bounds {
            ParamBounds::Continuous { min, max, .. } | ParamBounds::Discrete { min, max, .. } => {
                (min.to_f64(), max.to_f64())
            }
            ParamBounds::Toggle => (0.0, 1.0),
            ParamBounds::Choice { count, .. } => (0.0, usize_to_f64(count.saturating_sub(1))),
        };

        let denormalized_f64 = normalized.to_range(min_f, max_f);
        T::from_f64_clamped(denormalized_f64, &self.bounds)
    }

    /// Set the base value from a normalized [0.0, 1.0] input.
    /// Respects automation state (only updates `current_value` if not automated).
    pub fn set_base_normalized(&mut self, normalized: NormalizedF64) {
        let value = self.denormalize(normalized);
        self.set_base(value);
    }
}

// In parameter.rs

impl<T: ParamType> Param<T> {
    /// Creates a parameter that moves freely between `min` and `max`, such as a plain float,
    /// a [`Db`], or a [`Linear`] gain.
    pub fn new_continuous(
        id: u32,
        name: &str,
        group: &str,
        default: T,
        min: T,
        max: T,
        step: T,
    ) -> Self {
        let bounds = ParamBounds::Continuous { min, max, step };
        let default_clamped = default.clamp_value(&bounds);

        Self {
            id,
            name: name.to_owned(),
            group: group.to_owned(),
            default_value: default_clamped,
            base_value: default_clamped,
            current_value: default_clamped,
            bounds,
            is_automated: false,
            manually_overridden: false,
            smoother: T::create_smoother(default_clamped),
        }
    }
}

impl Param<f32> {
    pub fn new_f32(
        id: u32,
        name: &str,
        group: &str,
        default: f32,
        min: f32,
        max: f32,
        step: f32,
    ) -> Self {
        Self::new_continuous(id, name, group, default, min, max, step)
    }
}

impl Param<f64> {
    pub fn new_f64(
        id: u32,
        name: &str,
        group: &str,
        default: f64,
        min: f64,
        max: f64,
        step: f64,
    ) -> Self {
        Self::new_continuous(id, name, group, default, min, max, step)
    }
}

impl Param<i32> {
    pub fn new_i32(
        id: u32,
        name: &str,
        group: &str,
        default: i32,
        min: i32,
        max: i32,
        step: i32,
    ) -> Self {
        let default_clamped = default.clamp(min, max);
        Self {
            id,
            name: name.to_owned(),
            group: group.to_owned(),
            default_value: default_clamped,
            base_value: default_clamped,
            current_value: default_clamped,
            bounds: ParamBounds::Discrete { min, max, step },
            is_automated: false,
            manually_overridden: false,
            smoother: i32::create_smoother(default_clamped),
        }
    }
}

impl Param<bool> {
    pub fn new_bool(id: u32, name: &str, group: &str, default: bool) -> Self {
        Self {
            id,
            name: name.to_owned(),
            group: group.to_owned(),
            default_value: default,
            base_value: default,
            current_value: default,
            bounds: ParamBounds::Toggle,
            is_automated: false,
            manually_overridden: false,
            smoother: bool::create_smoother(default),
        }
    }
}

impl Param<usize> {
    pub fn new_choice(id: u32, name: &str, group: &str, default: usize, labels: Vec<&str>) -> Self {
        Self {
            id,
            name: name.to_string(),
            group: group.to_owned(),
            default_value: default,
            base_value: default,
            current_value: default,
            bounds: ParamBounds::Choice {
                count: labels.len(),
                labels: labels.iter().map(|s| s.to_string()).collect(),
            },
            is_automated: false,
            manually_overridden: false,
            smoother: usize::create_smoother(default),
        }
    }
}

impl<T: EnumParam> Param<T> {
    /// Create a strictly typed Enum parameter. Labels and counts are extracted automatically!
    pub fn new_enum(id: u32, name: &str, group: &str, default: T) -> Self {
        Self {
            id,
            name: name.to_owned(),
            group: group.to_owned(),
            default_value: default,
            base_value: default,
            current_value: default,
            bounds: ParamBounds::Choice {
                count: T::variants().len(),
                labels: T::variants().iter().map(|s| s.to_string()).collect(),
            },
            is_automated: false,
            manually_overridden: false,
            smoother: T::create_smoother(default),
        }
    }
}

/// Traits that implements the automatic parameters getter, setter, specs, and automation
/// The interface uses generics with f64 fallbacks for optimal precision scaling.
pub trait AutoParams {
    fn auto_set_parameter<V: ParamType>(&mut self, prefix_hash: u32, id: u32, value: V) -> bool;
    fn auto_get_parameter<V: ParamType>(&self, prefix_hash: u32, id: u32) -> Option<V>;
    fn auto_get_current_parameter<V: ParamType>(&self, prefix_hash: u32, id: u32) -> Option<V> {
        self.auto_get_parameter(prefix_hash, id)
    }
    fn auto_apply_automation<V: ParamType>(&mut self, prefix_hash: u32, id: u32, value: V) -> bool;
    fn auto_clear_automation(&mut self, prefix_hash: u32, id: u32) -> bool;
    /// Clears the manual override on every parameter so automation can drive it again.
    fn auto_clear_parameter_overrides(&mut self, prefix_hash: u32);
    fn auto_get_parameter_specs(&self, prefix_hash: u32, prefix_str: &str) -> Vec<ParameterSpec>;
}

// impl<T: Normalizable> Param<T> {
//     /// Normalize any value of type `T` to the [0.0, 1.0] range based on parameter bounds.
//     pub fn normalize_value(&self, value: T) -> NormalizedF64 {
//         match &self.bounds {
//             ParamBounds::Continuous { min, max, .. } | ParamBounds::Discrete { min, max, .. } => {
//                 let min_f = min.to_f64();
//                 let max_f = max.to_f64();
//                 let range = max_f - min_f;
//                 NormalizedF64::from_range(value.to_f64(), min_f, max_f)
//             }
//             // Unreachable for Normalizable types, but kept for exhaustiveness
//             _ => NormalizedF64::new(value.to_f64()),
//         }
//     }

//     /// Normalize the current (automation-applied) value to [0.0, 1.0].
//     #[inline]
//     pub fn normalize(&self) -> NormalizedF64 {
//         self.normalize_value(self.current_value)
//     }

//     /// Normalize the base (UI) value to [0.0, 1.0].
//     #[inline]
//     pub fn normalize_base(&self) -> NormalizedF64 {
//         self.normalize_value(self.base_value)
//     }

//     /// Convert a normalized [0.0, 1.0] value back to the parameter's native type `T`.
//     pub fn denormalize(&self, normalized: NormalizedF64) -> T {
//         match &self.bounds {
//             ParamBounds::Continuous { min, max, .. } | ParamBounds::Discrete { min, max, .. } => {
//                 let min_f = min.to_f64();
//                 let max_f = max.to_f64();
//                 T::from_f64_clamped(min_f + *normalized * (max_f - min_f), &self.bounds)
//             }
//             // Unreachable for Normalizable types, but kept for exhaustiveness
//             _ => T::from_f64_clamped(0.0, &self.bounds),
//         }
//     }

//     /// Set the base value from a normalized [0.0, 1.0] input.
//     /// Respects automation state (only updates `current_value` if not automated).
//     pub fn set_base_normalized(&mut self, normalized: NormalizedF64) {
//         let value = self.denormalize(normalized);
//         self.set_base(value);
//     }
// }

/// Data structure to prevent zipper noise
/// during real time automation/modulation
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParameterSmoother {
    current: f64,
    target: f64,
    coefficient: f64,
}

/// Rests at 0.0 and jumps to new values, until it gets a coefficient.
impl Default for ParameterSmoother {
    fn default() -> Self {
        Self::new(0.0, 1.0)
    }
}

impl ParameterSmoother {
    /// Creates a new parameter smoother.
    /// - `initial_value`: The starting value of the parameter.
    /// - `coefficient`: Smoothing factor (0.0 = no change, 1.0 = instant).
    ///   Typically calculated as `1.0 - (-2.0 * PI * cutoff_freq / sample_rate).exp()`.
    #[inline(always)]
    pub fn new(initial_value: f64, coefficient: f64) -> Self {
        Self {
            current: initial_value,
            target: initial_value,
            coefficient: coefficient.clamp(0.0, 1.0),
        }
    }

    /// Calculates the smoothing coefficient based on desired time constant (in seconds).
    /// A time constant of ~0.01s (10ms) is usually imperceptible but prevents zipper noise.
    #[inline(always)]
    pub fn coefficient_from_time(time_seconds: f64, sample_rate: f64) -> f64 {
        if time_seconds <= 0.0 {
            return 1.0;
        }
        // 1.0 - exp(-1.0 / (time * sample_rate))
        1.0 - (-1.0 / (time_seconds * sample_rate)).exp()
    }

    /// Sets the new target value to smoothly reach.
    #[inline(always)]
    pub fn set_target(&mut self, target: f64) {
        self.target = target;
    }

    /// Updates the smoothing coefficient (useful if sample rate changes).
    #[inline(always)]
    pub fn set_coefficient(&mut self, coefficient: f64) {
        self.coefficient = coefficient.clamp(0.0, 1.0);
    }

    /// Advances the smoother by one sample and returns the current smoothed value.
    #[inline(always)]
    pub fn next(&mut self) -> f64 {
        self.current += self.coefficient * (self.target - self.current);
        self.current
    }

    #[inline(always)]
    pub fn current(&self) -> f64 {
        self.current
    }

    #[inline(always)]
    pub fn is_settled(&self) -> bool {
        (self.target - self.current).abs() <= 1.0e-9
    }

    /// Applies the smoothly changing parameter to a mono buffer in-place.
    #[inline(always)]
    pub fn apply(&mut self, buffer: &mut [f64]) {
        for sample in buffer.iter_mut() {
            *sample *= self.next();
        }
    }

    /// Applies the smoothly changing parameter to an interleaved stereo buffer in-place.
    /// `channel` specifies which channel to apply to (0 for left, 1 for right).
    #[inline(always)]
    pub fn apply_stereo(&mut self, buffer: &mut [f64], channel: usize) {
        let mut iter = buffer.chunks_exact_mut(2);
        for chunk in iter.by_ref() {
            chunk[channel] *= self.next();
        }
        for chunk in iter.into_remainder() {
            *chunk *= self.next();
        }
    }

    /// Resets the smoother to a specific value instantly (bypassing smoothing).
    #[inline(always)]
    pub fn reset(&mut self, value: f64) {
        self.current = value;
        self.target = value;
    }
}

/// A parameter that glides to new values, one step per sample.
pub trait SmoothableParam {
    /// The smoothed value, in the parameter's own scale and double precision.
    type Smoothed;

    fn set_smoothing_time(&mut self, time_seconds: f64, sample_rate: f64);

    /// Advances by one sample and returns the new value.
    fn next_smoothed(&mut self) -> Self::Smoothed;

    /// The latest value, without advancing.
    fn smoothed(&self) -> Self::Smoothed;
}

macro_rules! impl_smoothable_param {
    ($param:ty, $smoothed:ty, $wrap:expr) => {
        impl SmoothableParam for Param<$param> {
            type Smoothed = $smoothed;

            #[inline(always)]
            fn set_smoothing_time(&mut self, time_seconds: f64, sample_rate: f64) {
                let coeff = ParameterSmoother::coefficient_from_time(time_seconds, sample_rate);
                self.smoother.set_coefficient(coeff);
            }

            #[inline(always)]
            fn next_smoothed(&mut self) -> Self::Smoothed {
                $wrap(self.smoother.next())
            }

            #[inline(always)]
            fn smoothed(&self) -> Self::Smoothed {
                $wrap(self.smoother.current())
            }
        }
    };
}

impl_smoothable_param!(f32, f64, f64::from);
impl_smoothable_param!(f64, f64, f64::from);
impl_smoothable_param!(Db<f32>, Db<f64>, Db::new);
impl_smoothable_param!(Db<f64>, Db<f64>, Db::new);
impl_smoothable_param!(Linear<f32>, Linear<f64>, Linear::new);
impl_smoothable_param!(Linear<f64>, Linear<f64>, Linear::new);

#[cfg(test)]
mod manual_override_tests {
    use super::*;

    #[test]
    fn a_new_default_is_also_the_value_to_start_from() {
        let mut decay = Param::new_f32(1, "Decay", "", 1.0, 0.1, 20.0, 0.1);

        decay.set_default(2.5);
        assert_eq!(decay.get(), 2.5);

        decay.set_base(8.0);
        assert_eq!(decay.to_spec().default_value, 2.5);
    }

    #[test]
    fn user_changes_suspend_automation_until_the_override_is_cleared() {
        let mut gain = Param::new_f32(1, "Gain", "", 0.0, -60.0, 6.0, 0.1);

        gain.set_base_manual(-12.0);
        assert!(gain.is_manually_overridden());

        // Normalized 1.0 maps to the maximum: automation must not overwrite the hand edit.
        gain.apply_automation_from_f64(1.0);
        assert_eq!(gain.get(), -12.0);
        assert_eq!(gain.get_base(), -12.0);

        gain.clear_manual_override();
        assert!(!gain.is_manually_overridden());

        gain.apply_automation_from_f64(1.0);
        assert_eq!(gain.get(), 6.0);
        assert_eq!(gain.get_base(), -12.0);
    }

    #[test]
    fn clearing_automation_keeps_the_manual_override() {
        let mut mode = Param::new_i32(2, "Mode", "", 0, 0, 3, 1);

        mode.set_base_manual(2);
        mode.apply_automation_from_f64(3.0);
        assert_eq!(mode.get(), 2);

        mode.clear_automation();
        assert_eq!(mode.get(), 2);
        assert!(mode.is_manually_overridden());

        mode.apply_automation_from_f64(3.0);
        assert_eq!(mode.get(), 2);
    }

    #[test]
    fn plain_base_updates_are_not_treated_as_user_edits() {
        let mut gain = Param::new_f32(4, "Gain", "", 0.0, -60.0, 6.0, 0.1);

        // Engine initialization, state restore, and DSP setup use the plain setter.
        gain.set_base(3.0);
        gain.set_base_from_f64(-3.0);
        assert!(!gain.is_manually_overridden());
    }

    #[test]
    fn restored_base_values_can_be_released_without_waiting_for_a_transport_event() {
        let mut pan = Param::new_f32(3, "Pan", "", 0.0, -1.0, 1.0, 0.01);

        pan.set_base_manual_from_f64(0.5);
        assert!(pan.is_manually_overridden());

        pan.clear_manual_override();
        pan.apply_automation_from_f64(0.0);
        assert_eq!(pan.get(), -1.0);
    }
}

#[cfg(test)]
mod host_precision_tests {
    use super::*;

    #[test]
    fn f64_parameters_survive_a_save_and_restore_unchanged() {
        // 0.35 has no exact f32 form; saved state carries f32, so a fresh parameter must
        // already hold the value a restored one gets.
        let fresh = Param::new_f64(1, "Feedback", "", 0.35, 0.0, 0.95, 0.01);
        let mut restored = Param::new_f64(1, "Feedback", "", 0.0, 0.0, 0.95, 0.01);
        restored.set_base_from_f64(f64::from(f64_to_f32(fresh.get_base())));
        assert_eq!(fresh.get().to_bits(), restored.get().to_bits());

        let mut edited = Param::new_f64(1, "Feedback", "", 0.0, 0.0, 0.95, 0.01);
        edited.set_base(0.7);
        assert_eq!(edited.get(), f64::from(0.7_f32));
    }
}

#[cfg(test)]
mod gain_param_tests {
    use super::*;

    fn fader() -> Param<Db<f32>> {
        Param::new_continuous(
            1,
            "Volume",
            "",
            Db::new(0.0),
            Db::new(-60.0),
            Db::new(6.0),
            Db::new(0.1),
        )
    }

    #[test]
    fn gain_parameters_clamp_and_automate_like_plain_floats() {
        let mut typed = fader();
        let mut plain = Param::new_f32(1, "Volume", "", 0.0, -60.0, 6.0, 0.1);

        for value in [-90.0, -7.3, 12.0] {
            typed.set_base_from_f64(value);
            plain.set_base_from_f64(value);
            assert_eq!(typed.get().get().to_bits(), plain.get().to_bits());
        }

        typed.apply_automation_from_f64(0.35);
        plain.apply_automation_from_f64(0.35);
        assert_eq!(typed.get().get().to_bits(), plain.get().to_bits());
    }

    #[test]
    fn gain_parameters_are_saved_like_plain_floats() {
        let typed = serde_json::to_string(&fader()).unwrap();
        let plain = Param::new_f32(1, "Volume", "", 0.0, -60.0, 6.0, 0.1);

        assert_eq!(typed, serde_json::to_string(&plain).unwrap());
    }

    #[test]
    fn a_value_that_is_not_a_number_is_ignored() {
        let mut volume = fader();

        volume.set_base_from_f64(f64::NAN);

        assert_eq!(volume.get(), Db::UNITY);
    }
}
