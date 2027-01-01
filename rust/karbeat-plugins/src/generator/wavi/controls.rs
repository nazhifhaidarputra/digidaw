//! Parameter values of one block in the form the voices use them.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "oscillator indices are wrapped, and parameter values are clamped to their range"
)]

use std::array::from_fn;

use karbeat_dsp::{
    distortion::DistortionType,
    noise::NoiseColor,
    voice_filter::VoiceFilterType,
    wavetable::BuiltinTable,
    wavetable_oscillator::{CrossModulation, MAX_UNISON},
};
use karbeat_plugin_api::prelude::*;

use super::{
    matrix::OSCILLATORS,
    params::{
        CrossSource, FilterDestination, FilterParams, FilterRouting, NoiseParams, OscillatorMode,
        OscillatorParams, SubParams, SubWaveform,
    },
};

/// Level at which a fader is all the way down, in decibels.
const SILENT_DB: f32 = -60.0;

/// Gain of a fader. At its lowest it is silent.
pub fn fader_gain(level_db: f32) -> f32 {
    if level_db <= SILENT_DB {
        0.0
    } else {
        Db::new(level_db).to_linear().get()
    }
}

/// Gain of the left and right side for a pan from -1.0 to 1.0.
pub fn pan_gains(pan: f32) -> [f32; 2] {
    let pan = pan.clamp(-1.0, 1.0);
    [1.0 - pan.max(0.0), 1.0 + pan.min(0.0)]
}

/// Which signal modulates an oscillator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modulator {
    Oscillator(usize),
    Sub,
    Noise,
}

#[derive(Clone, Copy, Debug)]
pub struct GranularControls {
    pub grain_ms: f32,
    pub density: f32,
    pub spray: f32,
    pub reverse: f32,
    pub spread: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SpectralControls {
    pub shift_hz: f32,
    pub low_hz: f32,
    pub high_hz: f32,
    pub smear: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct UnisonControls {
    pub voices: usize,
    pub detune: f32,
    pub blend: f32,
    pub spread: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct OscillatorControls {
    pub audible: bool,
    /// Audible, or modulating an oscillator that is.
    pub needed: bool,
    pub mode: OscillatorMode,
    pub table: BuiltinTable,
    pub position: f32,
    pub level_db: f32,
    pub pan: f32,
    /// Distance from the played key, in semitones.
    pub tune: f32,
    pub key_track: f32,
    pub unison: UnisonControls,
    pub phase: f32,
    pub random_phase: f32,
    pub warps: [(DistortionType, f32); 2],
    pub cross: CrossModulation,
    pub modulator: Modulator,
    pub cross_amount: f32,
    pub root_note: f32,
    pub scan: f32,
    pub granular: GranularControls,
    pub spectral: SpectralControls,
    pub destination: FilterDestination,
}

impl OscillatorControls {
    fn gather(index: usize, params: &OscillatorParams) -> Self {
        let modulator = match params.cross_source.get() {
            CrossSource::Next => Modulator::Oscillator((index + 1) % OSCILLATORS),
            CrossSource::Previous => Modulator::Oscillator((index + OSCILLATORS - 1) % OSCILLATORS),
            CrossSource::Sub => Modulator::Sub,
            CrossSource::Noise => Modulator::Noise,
        };
        Self {
            audible: params.enabled.get(),
            needed: params.enabled.get(),
            mode: params.mode.get(),
            table: params.table.get(),
            position: params.position.get(),
            level_db: params.level_db.get().get(),
            pan: params.pan.get(),
            tune: params.coarse_tune.get() as f32 + params.fine_tune.get() / 100.0,
            key_track: params.key_track.get(),
            unison: UnisonControls {
                voices: (params.unison_voices.get().max(1) as usize).min(MAX_UNISON),
                detune: params.unison_detune.get(),
                blend: params.unison_blend.get(),
                spread: params.stereo_spread.get(),
            },
            phase: params.phase.get(),
            random_phase: params.random_phase.get(),
            warps: [
                (params.first_warp.get(), params.first_warp_amount.get()),
                (params.second_warp.get(), params.second_warp_amount.get()),
            ],
            cross: params.cross_mode.get(),
            modulator,
            cross_amount: params.cross_amount.get(),
            root_note: params.root_note.get() as f32,
            scan: params.scan.get(),
            granular: GranularControls {
                grain_ms: params.grain_ms.get(),
                density: params.grain_density.get(),
                spray: params.grain_spray.get(),
                reverse: params.grain_reverse.get(),
                spread: params.grain_spread.get(),
            },
            spectral: SpectralControls {
                shift_hz: params.spectral_shift_hz.get(),
                low_hz: params.spectral_low_hz.get(),
                high_hz: params.spectral_high_hz.get(),
                smear: params.spectral_smear.get(),
            },
            destination: params.destination.get(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SubControls {
    pub audible: bool,
    pub needed: bool,
    /// Place of the wave in [`BuiltinTable::BasicShapes`].
    pub position: f32,
    pub octave: f32,
    pub level_db: f32,
    pub pan: f32,
    pub destination: FilterDestination,
}

impl SubControls {
    fn gather(params: &SubParams) -> Self {
        Self {
            audible: params.enabled.get(),
            needed: params.enabled.get(),
            position: match params.waveform.get() {
                SubWaveform::Sine => 0.0,
                SubWaveform::Triangle => 1.0 / 3.0,
                SubWaveform::Saw => 2.0 / 3.0,
                SubWaveform::Square => 1.0,
            },
            octave: params.octave.get() as f32,
            level_db: params.level_db.get().get(),
            pan: params.pan.get(),
            destination: params.destination.get(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NoiseControls {
    pub audible: bool,
    pub needed: bool,
    pub color: NoiseColor,
    pub level_db: f32,
    pub pan: f32,
    pub destination: FilterDestination,
}

impl NoiseControls {
    fn gather(params: &NoiseParams) -> Self {
        Self {
            audible: params.enabled.get(),
            needed: params.enabled.get(),
            color: params.color.get(),
            level_db: params.level_db.get().get(),
            pan: params.pan.get(),
            destination: params.destination.get(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FilterControls {
    /// On, and at least one oscillator reaches it.
    pub used: bool,
    pub kind: VoiceFilterType,
    pub cutoff_note: f32,
    pub resonance: f32,
    pub drive_db: f32,
    pub mix: f32,
    pub key_track: f32,
}

impl FilterControls {
    fn gather(params: &FilterParams) -> Self {
        Self {
            used: params.enabled.get(),
            kind: params.kind.get(),
            cutoff_note: params.cutoff_note.get(),
            resonance: params.resonance.get(),
            drive_db: params.drive_db.get().get(),
            mix: params.mix.get(),
            key_track: params.key_track.get(),
        }
    }
}

/// An oscillator to render, and whether its modulator was rendered before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderStep {
    pub oscillator: usize,
    pub modulated: bool,
}

/// Everything the voices read from the parameters.
#[derive(Clone, Copy, Debug)]
pub struct Controls {
    pub oscillators: [OscillatorControls; OSCILLATORS],
    /// The oscillators in the order they are rendered.
    pub order: [RenderStep; OSCILLATORS],
    pub sub: SubControls,
    pub noise: NoiseControls,
    pub filters: [FilterControls; 2],
    pub routing: FilterRouting,
    pub bend_range: f32,
    pub velocity_sensitivity: f32,
}

impl Controls {
    pub fn gather(
        oscillators: &[OscillatorParams; OSCILLATORS],
        sub: &SubParams,
        noise: &NoiseParams,
        filters: &[FilterParams; 2],
    ) -> Self {
        let mut controls = Self {
            oscillators: from_fn(|index| OscillatorControls::gather(index, &oscillators[index])),
            order: from_fn(|oscillator| RenderStep {
                oscillator,
                modulated: false,
            }),
            sub: SubControls::gather(sub),
            noise: NoiseControls::gather(noise),
            filters: from_fn(|index| FilterControls::gather(&filters[index])),
            routing: FilterRouting::default(),
            bend_range: 2.0,
            velocity_sensitivity: 1.0,
        };
        controls.find_needed();
        controls.order = render_order(&controls.oscillators);
        controls
    }

    /// Sets how the filters are connected, which decides whether they are used.
    pub fn with_routing(mut self, routing: FilterRouting) -> Self {
        self.routing = routing;
        let mut reached = [false; 2];
        let audible = self
            .oscillators
            .iter()
            .map(|oscillator| (oscillator.audible, oscillator.destination))
            .chain([
                (self.sub.audible, self.sub.destination),
                (self.noise.audible, self.noise.destination),
            ]);
        for (_, destination) in audible.filter(|(audible, _)| *audible) {
            reached[0] |= matches!(
                destination,
                FilterDestination::Filter1 | FilterDestination::Both
            );
            reached[1] |= matches!(
                destination,
                FilterDestination::Filter2 | FilterDestination::Both
            );
        }
        reached[1] |= reached[0] && routing == FilterRouting::Serial;
        for (filter, reached) in self.filters.iter_mut().zip(reached) {
            filter.used &= reached;
        }
        self
    }

    /// Marks the signals that audible oscillators are modulated with.
    fn find_needed(&mut self) {
        // A chain of modulators is at most as long as there are oscillators.
        for _ in 0..OSCILLATORS {
            for index in 0..OSCILLATORS {
                let oscillator = self.oscillators[index];
                if !oscillator.needed || oscillator.cross == CrossModulation::Off {
                    continue;
                }
                match oscillator.modulator {
                    Modulator::Oscillator(source) => self.oscillators[source].needed = true,
                    Modulator::Sub => self.sub.needed = true,
                    Modulator::Noise => self.noise.needed = true,
                }
            }
        }
    }
}

/// Puts modulators before the oscillators they modulate. In a circle, the first oscillator
/// goes without its modulator.
fn render_order(oscillators: &[OscillatorControls; OSCILLATORS]) -> [RenderStep; OSCILLATORS] {
    let mut rendered = [false; OSCILLATORS];
    from_fn(|_| {
        let ready = |index: usize, rendered: &[bool; OSCILLATORS]| {
            let oscillator = &oscillators[index];
            match oscillator.modulator {
                Modulator::Oscillator(source) if oscillator.cross != CrossModulation::Off => {
                    rendered[source]
                }
                _ => true,
            }
        };
        let waiting = |index: &usize| !rendered[*index];
        let next = (0..OSCILLATORS)
            .filter(waiting)
            .find(|index| ready(*index, &rendered));
        let oscillator = next
            .or_else(|| (0..OSCILLATORS).find(waiting))
            .unwrap_or_default();
        rendered[oscillator] = true;
        RenderStep {
            oscillator,
            modulated: next.is_some() && oscillators[oscillator].cross != CrossModulation::Off,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gather(edit: impl Fn(&mut [OscillatorParams; 3])) -> Controls {
        let mut oscillators = from_fn(|_| OscillatorParams::default());
        edit(&mut oscillators);
        Controls::gather(
            &oscillators,
            &SubParams::default(),
            &NoiseParams::default(),
            &from_fn(|_| FilterParams::default()),
        )
    }

    fn order(controls: &Controls) -> [(usize, bool); 3] {
        controls.order.map(|step| (step.oscillator, step.modulated))
    }

    #[test]
    fn modulators_are_rendered_first() {
        let chain = gather(|oscillators| {
            oscillators[0].enabled.set_base(true);
            oscillators[0].cross_mode.set_base(CrossModulation::Phase);
            oscillators[1]
                .cross_mode
                .set_base(CrossModulation::Frequency);
        });
        assert_eq!(order(&chain), [(2, false), (1, true), (0, true)]);
        assert!(chain.oscillators.iter().all(|it| it.needed));

        let circle = gather(|oscillators| {
            for oscillator in oscillators {
                oscillator.enabled.set_base(true);
                oscillator.cross_mode.set_base(CrossModulation::Ring);
            }
        });
        assert_eq!(order(&circle), [(0, false), (2, true), (1, true)]);
    }

    #[test]
    fn an_unused_filter_is_skipped() {
        let controls = gather(|oscillators| oscillators[0].enabled.set_base(true));
        let mut controls = controls;
        controls.filters.iter_mut().for_each(|it| it.used = true);
        let parallel = controls.with_routing(FilterRouting::Parallel);
        assert_eq!(parallel.filters.map(|it| it.used), [true, false]);
        let serial = controls.with_routing(FilterRouting::Serial);
        assert_eq!(serial.filters.map(|it| it.used), [true, true]);
    }
}
