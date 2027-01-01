//! The sounds that come with Wavi.

use karbeat_dsp::{
    distortion::DistortionType::{Bend, Fold, FormantWarp, PulseWidth, Squeeze, Sync},
    envelope::AdvancedEnvelopeSettings,
    modulation_lfo::{LfoMode, LfoPoint},
    noise::NoiseColor,
    voice_filter::VoiceFilterType::{self, Acid, Bp12, Comb, Formant, Hp12, Ladder, Lp12, Lp24},
    wavetable::BuiltinTable::{
        self, BasicShapes, Digital, Growl, Organ, PulseWidth as Pulses, Resonance, SawSweep, Vowels,
    },
    wavetable_oscillator::CrossModulation,
};
use karbeat_plugin_types::{Db, Linear};

use super::{
    Wavi,
    matrix::{
        EFFECT_SLOTS, FilterTarget, MasterTarget, NOISE_LEVEL_TARGET,
        OscillatorTarget::{self, FirstWarp, Pitch, Position},
        filter, lfo_rate, master, oscillator,
    },
    params::{
        BeatDivision, FilterDestination, FilterRouting, LfoTrigger, ModulationSource as From,
        OscillatorParams, PortamentoMode, SubWaveform, Voicing,
    },
    patch::{EffectKind, RackSlot, WaviPatch},
    sequencer::{ArpMode, ArpStep, ClipNote},
};

/// A sound that comes with Wavi.
#[derive(Clone, Copy)]
pub struct Preset {
    pub name: &'static str,
    pub category: &'static str,
    make: fn(&mut Maker),
}

impl Preset {
    const fn new(name: &'static str, category: &'static str, make: fn(&mut Maker)) -> Self {
        Self {
            name,
            category,
            make,
        }
    }

    /// Settings and patch of the sound.
    pub fn build(&self) -> (Wavi, WaviPatch) {
        let mut maker = Maker {
            wavi: Wavi::default(),
            patch: WaviPatch {
                preset: Some(self.name.to_owned()),
                ..WaviPatch::default()
            },
            rows: 0,
        };
        (self.make)(&mut maker);
        (maker.wavi, maker.patch)
    }
}

pub const PRESETS: &[Preset] = &[
    Preset::new("Init", "Basic", |_| {}),
    Preset::new("Growl Bass", "Bass", growl_bass),
    Preset::new("Talking Bass", "Bass", talking_bass),
    Preset::new("Metal Bass", "Bass", metal_bass),
    Preset::new("Sync Ripper", "Bass", sync_ripper),
    Preset::new("Wobble Bass", "Bass", wobble_bass),
    Preset::new("Reese", "Bass", reese),
    Preset::new("Acid Line", "Bass", acid_line),
    Preset::new("Clean Sub", "Bass", clean_sub),
    Preset::new("Square Stab", "Bass", square_stab),
    Preset::new("Supersaw", "Lead", supersaw),
    Preset::new("Glide Lead", "Lead", glide_lead),
    Preset::new("Chip Lead", "Lead", chip_lead),
    Preset::new("Sidechain Chords", "Chords", sidechain_chords),
    Preset::new("Glass Pluck", "Pluck", glass_pluck),
    Preset::new("FM Bell", "Pluck", fm_bell),
    Preset::new("Comb String", "Pluck", comb_string),
    Preset::new("Warm Pad", "Pad", warm_pad),
    Preset::new("Choir Pad", "Pad", choir_pad),
    Preset::new("Drawbars", "Keys", drawbars),
    Preset::new("Arp Runner", "Sequence", arp_runner),
    Preset::new("Clip Groove", "Sequence", clip_groove),
    Preset::new("Noise Riser", "Effect", noise_riser),
    Preset::new("Chaos Drone", "Effect", chaos_drone),
];

/// Builds a sound step by step.
struct Maker {
    wavi: Wavi,
    patch: WaviPatch,
    /// Rows of the matrix in use.
    rows: usize,
}

impl Maker {
    fn volume(&mut self, level_db: f32) {
        self.wavi.master.volume_db.set_base(Db::new(level_db));
    }

    /// Turns on oscillator `index` with a table at a position.
    fn oscillator(
        &mut self,
        index: usize,
        table: BuiltinTable,
        position: f32,
        level_db: f32,
        edit: impl FnOnce(&mut OscillatorParams),
    ) {
        if let Some(params) = self.wavi.oscillators.get_mut(index) {
            params.enabled.set_base(true);
            params.table.set_base(table);
            params.position.set_base(position);
            params.level_db.set_base(Db::new(level_db));
            edit(params);
        }
    }

    fn sub(&mut self, waveform: SubWaveform, level_db: f32) {
        self.wavi.sub.enabled.set_base(true);
        self.wavi.sub.waveform.set_base(waveform);
        self.wavi.sub.level_db.set_base(Db::new(level_db));
    }

    fn noise(&mut self, color: NoiseColor, level_db: f32) {
        self.wavi.noise.enabled.set_base(true);
        self.wavi.noise.color.set_base(color);
        self.wavi.noise.level_db.set_base(Db::new(level_db));
    }

    /// `cutoff` is a key: 60 is the middle C, and each 12 more double the frequency.
    fn filter(
        &mut self,
        index: usize,
        kind: VoiceFilterType,
        cutoff: f32,
        resonance: f32,
        drive_db: f32,
    ) {
        if let Some(params) = self.wavi.filters.get_mut(index) {
            params.enabled.set_base(true);
            params.kind.set_base(kind);
            params.cutoff_note.set_base(cutoff);
            params.resonance.set_base(resonance);
            params.drive_db.set_base(Db::new(drive_db));
        }
    }

    /// Attack, decay, and release in milliseconds, and the sustain level.
    fn envelope(&mut self, index: usize, attack: f32, decay: f32, sustain: f32, release: f32) {
        if let Some(params) = self.wavi.envelopes.get_mut(index) {
            let AdvancedEnvelopeSettings {
                attack_ms,
                decay_ms,
                sustain_level,
                release_ms,
                ..
            } = params;
            attack_ms.set_base(attack);
            decay_ms.set_base(decay);
            sustain_level.set_base(Linear::new(sustain));
            release_ms.set_base(release);
        }
    }

    fn lfo(&mut self, index: usize, division: BeatDivision, trigger: LfoTrigger) {
        if let Some(params) = self.wavi.lfos.get_mut(index) {
            params.division.set_base(division);
            params.trigger.set_base(trigger);
        }
    }

    /// Lets an LFO run at a speed of its own, in cycles per second.
    fn lfo_hertz(&mut self, index: usize, mode: LfoMode, hertz: f32) {
        if let Some(params) = self.wavi.lfos.get_mut(index) {
            params.mode.set_base(mode);
            params.synced.set_base(false);
            params.rate_hz.set_base(hertz);
        }
    }

    /// Draws the shape of an LFO: points of time, height, and bend.
    fn shape(&mut self, index: usize, points: &[(f32, f32, f32)]) {
        if let Some(lfo) = self.patch.lfos.get_mut(index) {
            lfo.shape = points
                .iter()
                .map(|(x, y, tension)| LfoPoint {
                    x: *x,
                    y: *y,
                    tension: *tension,
                })
                .collect();
        }
    }

    fn route(&mut self, source: From, destination: usize, amount: f32) {
        if let Some(row) = self.wavi.slots.get_mut(self.rows)
            && let Ok(destination) = i32::try_from(destination)
        {
            row.source.set_base(source);
            row.destination.set_base(destination);
            row.amount.set_base(amount);
            self.rows = self.rows.saturating_add(1);
        }
    }

    fn move_oscillator(&mut self, source: From, index: usize, to: OscillatorTarget, amount: f32) {
        self.route(source, oscillator(index, to), amount);
    }

    fn move_cutoff(&mut self, source: From, index: usize, amount: f32) {
        self.route(source, filter(index, FilterTarget::Cutoff), amount);
    }

    /// Adds an effect to the main chain. `values` are in the units of its knobs.
    fn effect(&mut self, kind: EffectKind, mix: f32, values: &[f32]) {
        let Some([main, ..]) = Some(&mut self.patch.rack) else {
            return;
        };
        let Some(place) = main
            .slots
            .iter()
            .position(|slot| slot.kind == EffectKind::Empty)
            .filter(|place| *place < EFFECT_SLOTS)
        else {
            return;
        };
        if let (Some(slot), Some(params)) =
            (main.slots.get_mut(place), self.wavi.effects.get_mut(place))
        {
            *slot = RackSlot {
                kind,
                ..RackSlot::default()
            };
            params.set_up(kind, mix, values);
        }
    }

    fn mono(&mut self, voicing: Voicing, glide_seconds: f32) {
        self.wavi.master.voicing.set_base(voicing);
        self.wavi.master.glide_mode.set_base(PortamentoMode::Legato);
        self.wavi.master.glide_seconds.set_base(glide_seconds);
    }
}

fn unison(voices: i32, detune: f32, spread: f32) -> impl Fn(&mut OscillatorParams) {
    move |params| {
        params.unison_voices.set_base(voices);
        params.unison_detune.set_base(detune);
        params.stereo_spread.set_base(spread);
    }
}

// =====================================
// Basses
// =====================================

fn growl_bass(maker: &mut Maker) {
    maker.volume(-5.0);
    maker.mono(Voicing::Mono, 0.04);
    maker.oscillator(0, Growl, 0.2, -4.0, |params| {
        params.first_warp.set_base(FormantWarp);
        params.first_warp_amount.set_base(0.15);
        params.cross_mode.set_base(CrossModulation::Phase);
        params.cross_amount.set_base(0.25);
    });
    maker.oscillator(1, SawSweep, 0.6, -14.0, unison(5, 0.25, 0.8));
    maker.sub(SubWaveform::Sine, -5.0);
    maker.filter(0, Ladder, 78.0, 0.35, 12.0);
    maker.envelope(0, 2.0, 200.0, 0.9, 60.0);
    maker.envelope(1, 1.0, 260.0, 0.0, 80.0);
    maker.lfo(0, BeatDivision::Eighth, LfoTrigger::Retrigger);
    maker.shape(0, &[(0.0, -1.0, -0.2), (0.35, 1.0, -0.3), (1.0, -1.0, 0.0)]);
    maker.move_oscillator(From::Lfo1, 0, Position, 0.35);
    maker.move_oscillator(From::Lfo1, 0, FirstWarp, 0.2);
    maker.move_cutoff(From::Lfo1, 0, 0.18);
    maker.move_cutoff(From::Macro1, 0, 0.3);
    maker.effect(EffectKind::Distortion, 0.8, &[16.0, 0.0, 9_000.0, -8.0]);
    maker.effect(EffectKind::Compressor, 1.0, &[-20.0, 5.0, 4.0, 5.0]);
}

fn talking_bass(maker: &mut Maker) {
    maker.volume(-10.0);
    maker.mono(Voicing::Mono, 0.05);
    maker.oscillator(0, SawSweep, 0.95, -5.0, unison(3, 0.12, 0.4));
    maker.oscillator(1, Vowels, 0.1, -7.0, |_| {});
    maker.sub(SubWaveform::Sine, -6.0);
    maker
        .wavi
        .master
        .filter_routing
        .set_base(FilterRouting::Serial);
    maker.filter(0, Formant, 60.0, 0.75, 9.0);
    maker.filter(1, Lp24, 108.0, 0.1, 0.0);
    maker.envelope(0, 2.0, 150.0, 1.0, 50.0);
    maker.lfo(0, BeatDivision::Quarter, LfoTrigger::Retrigger);
    maker.shape(
        0,
        &[
            (0.0, -1.0, 0.0),
            (0.25, 0.6, 0.0),
            (0.5, -0.5, 0.0),
            (0.75, 1.0, 0.0),
            (1.0, -1.0, 0.0),
        ],
    );
    maker.move_cutoff(From::Lfo1, 0, 0.4);
    maker.move_oscillator(From::Lfo1, 1, Position, 0.45);
    maker.effect(EffectKind::Distortion, 0.7, &[14.0, 1.0, 11_000.0, -9.0]);
    maker.effect(EffectKind::Equalizer, 1.0, &[1.0, 3.0, 1_500.0, 2.0]);
}

fn metal_bass(maker: &mut Maker) {
    maker.volume(-3.0);
    maker.mono(Voicing::Mono, 0.0);
    maker.oscillator(0, Digital, 0.3, -5.0, |params| {
        params.cross_mode.set_base(CrossModulation::Frequency);
        params.cross_amount.set_base(0.35);
    });
    maker.oscillator(1, BasicShapes, 0.0, -60.0, |params| {
        params.coarse_tune.set_base(7);
    });
    maker.sub(SubWaveform::Triangle, -6.0);
    maker.filter(0, Comb, 72.0, 0.5, 6.0);
    maker.envelope(0, 1.0, 300.0, 0.7, 70.0);
    maker.envelope(1, 1.0, 180.0, 0.0, 60.0);
    maker.move_oscillator(From::Envelope2, 0, OscillatorTarget::CrossAmount, 0.4);
    maker.move_cutoff(From::Envelope2, 0, 0.25);
    maker.move_oscillator(From::Macro1, 0, Position, 0.7);
    maker.effect(EffectKind::Distortion, 0.6, &[18.0, 2.0, 8_000.0, -9.0]);
    maker.effect(EffectKind::BitCrusher, 0.3, &[8.0, 14_000.0]);
}

fn sync_ripper(maker: &mut Maker) {
    maker.volume(-11.0);
    maker.mono(Voicing::Legato, 0.06);
    maker.oscillator(0, BasicShapes, 0.66, -4.0, |params| {
        params.first_warp.set_base(Sync);
        params.first_warp_amount.set_base(0.2);
        params.unison_voices.set_base(4);
        params.unison_detune.set_base(0.15);
    });
    maker.sub(SubWaveform::Square, -12.0);
    maker.filter(0, Lp24, 112.0, 0.2, 8.0);
    maker.envelope(0, 1.0, 100.0, 1.0, 50.0);
    maker.envelope(1, 1.0, 380.0, 0.0, 100.0);
    maker.move_oscillator(From::Envelope2, 0, FirstWarp, 0.6);
    maker.move_oscillator(From::ModWheel, 0, FirstWarp, 0.4);
    maker.effect(EffectKind::Distortion, 0.6, &[12.0, 0.0, 12_000.0, -7.0]);
    maker.effect(EffectKind::Phaser, 0.4, &[0.2, 60.0, 40.0, 900.0]);
}

fn wobble_bass(maker: &mut Maker) {
    maker.volume(-9.0);
    maker.mono(Voicing::Mono, 0.03);
    maker.oscillator(0, BasicShapes, 0.66, -6.0, unison(3, 0.18, 0.5));
    maker.oscillator(1, BasicShapes, 1.0, -9.0, |params| {
        params.fine_tune.set_base(8.0);
    });
    maker.sub(SubWaveform::Sine, -5.0);
    maker.filter(0, Ladder, 66.0, 0.5, 10.0);
    maker.envelope(0, 2.0, 100.0, 1.0, 60.0);
    maker.lfo(0, BeatDivision::EighthTriplet, LfoTrigger::Retrigger);
    maker.move_cutoff(From::Lfo1, 0, 0.25);
    maker.route(From::Macro1, lfo_rate(0), 0.25);
    maker.effect(EffectKind::Distortion, 0.5, &[12.0, 0.0, 10_000.0, -6.0]);
}

fn reese(maker: &mut Maker) {
    maker.volume(-9.0);
    maker.mono(Voicing::Legato, 0.08);
    for (index, tune) in [(0, -11.0), (1, 11.0)] {
        maker.oscillator(index, BasicShapes, 0.66, -7.0, |params| {
            params.fine_tune.set_base(tune);
            params.unison_voices.set_base(2);
            params.unison_detune.set_base(0.12);
        });
    }
    maker.sub(SubWaveform::Sine, -7.0);
    maker.filter(0, Lp24, 74.0, 0.25, 8.0);
    maker.envelope(0, 5.0, 100.0, 1.0, 120.0);
    maker.lfo(0, BeatDivision::TwoBars, LfoTrigger::Free);
    maker.move_cutoff(From::Lfo1, 0, 0.1);
    maker.effect(EffectKind::Distortion, 0.5, &[10.0, 0.0, 7_000.0, -4.0]);
    maker.effect(EffectKind::Chorus, 0.5, &[0.3, 40.0]);
}

fn acid_line(maker: &mut Maker) {
    maker.volume(-1.0);
    maker.mono(Voicing::Legato, 0.06);
    maker.oscillator(0, BasicShapes, 0.66, -4.0, |_| {});
    maker.filter(0, Acid, 58.0, 0.78, 8.0);
    maker.envelope(0, 1.0, 300.0, 0.6, 30.0);
    maker.envelope(1, 1.0, 220.0, 0.0, 60.0);
    maker.move_cutoff(From::Envelope2, 0, 0.3);
    maker.move_cutoff(From::Velocity, 0, 0.12);
    maker.move_cutoff(From::Macro1, 0, 0.3);
    maker.effect(EffectKind::Distortion, 0.7, &[14.0, 0.0, 9_000.0, -8.0]);
    maker.effect(EffectKind::Delay, 0.18, &[11.0, 35.0, 1.0]);
}

fn clean_sub(maker: &mut Maker) {
    maker.volume(-7.0);
    maker.mono(Voicing::Legato, 0.04);
    maker.oscillator(0, BasicShapes, 0.05, -4.0, |params| {
        params.random_phase.set_base(0.0);
        params.destination.set_base(FilterDestination::None);
    });
    maker.envelope(0, 4.0, 200.0, 0.95, 60.0);
    maker.envelope(1, 1.0, 45.0, 0.0, 30.0);
    // A short drop in pitch gives the note a clear start.
    maker.move_oscillator(From::Envelope2, 0, Pitch, 0.08);
    maker.effect(EffectKind::Distortion, 0.4, &[6.0, 0.0, 4_000.0, -2.0]);
}

fn square_stab(maker: &mut Maker) {
    maker.volume(-10.0);
    maker.mono(Voicing::Mono, 0.0);
    maker.oscillator(0, Pulses, 0.1, -4.0, |params| {
        params.first_warp.set_base(PulseWidth);
    });
    maker.oscillator(1, BasicShapes, 1.0, -10.0, |params| {
        params.coarse_tune.set_base(12);
    });
    maker.filter(0, Lp12, 80.0, 0.45, 12.0);
    maker.envelope(0, 1.0, 140.0, 0.0, 40.0);
    maker.envelope(1, 1.0, 90.0, 0.0, 40.0);
    maker.move_cutoff(From::Envelope2, 0, 0.3);
    maker.move_oscillator(From::Envelope2, 0, FirstWarp, 0.5);
    maker.effect(EffectKind::BitCrusher, 0.5, &[7.0, 18_000.0]);
}

// =====================================
// Leads and chords
// =====================================

fn supersaw(maker: &mut Maker) {
    maker.volume(-12.0);
    maker.oscillator(0, BasicShapes, 0.66, -6.0, unison(9, 0.32, 1.0));
    maker.oscillator(1, BasicShapes, 0.66, -11.0, |params| {
        unison(5, 0.28, 0.8)(params);
        params.coarse_tune.set_base(12);
    });
    maker.filter(0, Hp12, 46.0, 0.05, 0.0);
    maker.envelope(0, 4.0, 300.0, 0.85, 220.0);
    maker.effect(EffectKind::Equalizer, 1.0, &[-2.0, 1.5, 3_000.0, 2.5]);
    maker.effect(EffectKind::Reverb, 0.2, &[1.8, 100.0, 7_000.0, 20.0]);
}

fn glide_lead(maker: &mut Maker) {
    maker.volume(-5.0);
    maker.mono(Voicing::Legato, 0.09);
    maker
        .wavi
        .master
        .glide_mode
        .set_base(PortamentoMode::Always);
    maker.oscillator(0, Resonance, 0.45, -5.0, unison(3, 0.12, 0.5));
    maker.oscillator(1, BasicShapes, 0.66, -10.0, |_| {});
    maker.filter(0, Lp12, 112.0, 0.2, 4.0);
    maker.envelope(0, 3.0, 200.0, 0.9, 120.0);
    maker.lfo_hertz(0, LfoMode::Shape, 5.5);
    if let Some(vibrato) = maker.wavi.lfos.first_mut() {
        vibrato.rise_ms.set_base(500.0);
    }
    for index in 0..2 {
        maker.move_oscillator(From::Lfo1, index, Pitch, 0.003);
    }
    maker.move_oscillator(From::Envelope1, 0, Position, 0.25);
    maker.effect(EffectKind::Delay, 0.22, &[9.0, 38.0, 1.0]);
    maker.effect(EffectKind::Reverb, 0.18, &[1.6, 90.0, 6_500.0, 15.0]);
}

fn chip_lead(maker: &mut Maker) {
    maker.volume(-6.0);
    maker.oscillator(0, Pulses, 0.55, -4.0, |params| {
        params.random_phase.set_base(0.0);
    });
    maker.envelope(0, 1.0, 120.0, 0.75, 40.0);
    maker.lfo_hertz(0, LfoMode::Shape, 6.0);
    maker.move_oscillator(From::Lfo1, 0, Position, 0.15);
    maker.move_oscillator(From::Lfo1, 0, Pitch, 0.002);
    maker.effect(EffectKind::BitCrusher, 1.0, &[6.0, 16_000.0]);
}

fn sidechain_chords(maker: &mut Maker) {
    maker.volume(-12.0);
    maker.oscillator(0, SawSweep, 0.85, -6.0, unison(7, 0.26, 0.9));
    maker.oscillator(1, Pulses, 0.2, -12.0, unison(3, 0.2, 0.7));
    maker.filter(0, Lp24, 98.0, 0.15, 3.0);
    maker.envelope(0, 3.0, 300.0, 0.9, 150.0);
    // Dips on every beat, like a compressor that listens to the kick drum.
    maker.lfo(0, BeatDivision::Quarter, LfoTrigger::Free);
    maker.shape(0, &[(0.0, -1.0, -0.2), (0.45, 0.0, 0.0), (1.0, 0.0, 0.0)]);
    maker.route(From::Lfo1, master(MasterTarget::Volume), 0.35);
    maker.move_cutoff(From::Macro1, 0, -0.4);
    maker.effect(EffectKind::Reverb, 0.2, &[2.2, 110.0, 6_000.0, 20.0]);
}

// =====================================
// Plucks, pads, and keys
// =====================================

fn glass_pluck(maker: &mut Maker) {
    maker.volume(-9.0);
    maker.oscillator(0, Resonance, 0.65, -6.0, unison(3, 0.14, 0.8));
    maker.oscillator(1, BasicShapes, 0.0, -10.0, |params| {
        params.coarse_tune.set_base(12);
    });
    maker.filter(0, Lp24, 78.0, 0.3, 0.0);
    maker.envelope(0, 1.0, 420.0, 0.0, 300.0);
    maker.envelope(1, 1.0, 200.0, 0.0, 200.0);
    maker.move_cutoff(From::Envelope2, 0, 0.35);
    maker.move_cutoff(From::Velocity, 0, 0.1);
    maker.effect(EffectKind::Delay, 0.25, &[9.0, 40.0, 1.0]);
    maker.effect(EffectKind::Reverb, 0.25, &[2.4, 110.0, 8_000.0, 20.0]);
}

fn fm_bell(maker: &mut Maker) {
    maker.volume(-9.0);
    maker.oscillator(0, BasicShapes, 0.0, -5.0, |params| {
        params.cross_mode.set_base(CrossModulation::Phase);
        params.random_phase.set_base(0.0);
    });
    maker.oscillator(1, BasicShapes, 0.0, -60.0, |params| {
        // The ratio of 3.5 gives the overtones of a bell.
        params.coarse_tune.set_base(21);
        params.fine_tune.set_base(68.8);
        params.random_phase.set_base(0.0);
    });
    maker.envelope(0, 1.0, 1_800.0, 0.0, 1_200.0);
    maker.envelope(1, 1.0, 700.0, 0.0, 500.0);
    maker.move_oscillator(From::Envelope2, 0, OscillatorTarget::CrossAmount, 0.5);
    maker.effect(EffectKind::Chorus, 0.4, &[0.4, 40.0]);
    maker.effect(EffectKind::Reverb, 0.25, &[3.0, 120.0, 9_000.0, 25.0]);
}

fn comb_string(maker: &mut Maker) {
    maker.volume(-8.0);
    if let Some(first) = maker.wavi.oscillators.first_mut() {
        first.enabled.set_base(false);
    }
    // A short burst of noise in a comb filter tuned to the key rings like a string.
    maker.noise(NoiseColor::White, -60.0);
    maker.filter(0, Comb, 60.0, 0.97, 0.0);
    if let Some(comb) = maker.wavi.filters.first_mut() {
        comb.key_track.set_base(1.0);
    }
    maker.envelope(0, 1.0, 2_500.0, 0.0, 300.0);
    maker.envelope(1, 1.0, 12.0, 0.0, 10.0);
    maker.route(From::Envelope2, NOISE_LEVEL_TARGET, 0.95);
    maker.effect(EffectKind::Reverb, 0.2, &[1.4, 80.0, 7_000.0, 10.0]);
}

fn warm_pad(maker: &mut Maker) {
    maker.volume(-11.0);
    maker.oscillator(0, SawSweep, 0.45, -6.0, unison(6, 0.22, 1.0));
    maker.oscillator(1, BasicShapes, 0.33, -9.0, |params| {
        params.coarse_tune.set_base(-12);
    });
    maker.filter(0, Lp12, 82.0, 0.1, 0.0);
    maker.envelope(0, 700.0, 1_000.0, 0.85, 1_500.0);
    maker.lfo_hertz(0, LfoMode::Shape, 0.12);
    maker.move_cutoff(From::Lfo1, 0, 0.08);
    maker.move_oscillator(From::Lfo1, 0, Position, 0.12);
    maker.effect(EffectKind::Chorus, 0.6, &[0.25, 60.0]);
    maker.effect(EffectKind::Reverb, 0.35, &[4.5, 130.0, 5_000.0, 30.0]);
}

fn choir_pad(maker: &mut Maker) {
    maker.volume(2.0);
    maker.oscillator(0, Vowels, 0.05, -5.0, unison(6, 0.18, 1.0));
    maker.noise(NoiseColor::Pink, -34.0);
    maker.filter(0, Lp12, 104.0, 0.05, 0.0);
    maker.envelope(0, 450.0, 800.0, 0.9, 1_100.0);
    maker.lfo_hertz(0, LfoMode::SampleAndHold, 0.5);
    maker.lfo_hertz(1, LfoMode::Shape, 0.15);
    maker.move_oscillator(From::Lfo2, 0, Position, 0.3);
    maker.move_oscillator(From::Random, 0, Position, 0.1);
    maker.effect(EffectKind::Chorus, 0.5, &[0.35, 50.0]);
    maker.effect(EffectKind::Reverb, 0.4, &[5.0, 140.0, 6_000.0, 30.0]);
}

fn drawbars(maker: &mut Maker) {
    maker.volume(-13.0);
    maker.oscillator(0, Organ, 0.55, -5.0, |params| {
        params.random_phase.set_base(0.3);
    });
    maker.envelope(0, 2.0, 100.0, 1.0, 40.0);
    maker.wavi.master.velocity_sensitivity.set_base(0.2);
    maker.move_oscillator(From::Macro1, 0, Position, 0.45);
    maker.effect(EffectKind::Chorus, 0.6, &[5.8, 25.0]);
    maker.effect(EffectKind::Distortion, 0.3, &[8.0, 0.0, 6_000.0, -4.0]);
}

// =====================================
// Sequences and effects
// =====================================

fn arp_runner(maker: &mut Maker) {
    glass_pluck(maker);
    maker.volume(-9.0);
    maker.wavi.arp.enabled.set_base(true);
    maker.wavi.arp.mode.set_base(ArpMode::UpDown);
    maker.wavi.arp.octaves.set_base(2);
    maker.wavi.arp.gate.set_base(0.6);
    for (index, step) in maker.patch.arp_steps.iter_mut().enumerate() {
        *step = ArpStep {
            enabled: !matches!(index, 5 | 13),
            level: if index.is_multiple_of(4) { 1.0 } else { 0.7 },
            transpose: 0,
        };
    }
}

fn clip_groove(maker: &mut Maker) {
    square_stab(maker);
    maker.volume(-9.0);
    maker.wavi.clip.enabled.set_base(true);
    if let Some(clip) = maker.patch.clips.first_mut() {
        clip.beats = 4.0;
        clip.notes = [
            (0.0, 60, 127),
            (0.75, 60, 90),
            (1.0, 72, 110),
            (1.5, 63, 100),
            (2.25, 60, 90),
            (2.5, 67, 115),
            (3.0, 70, 105),
            (3.5, 67, 95),
        ]
        .map(|(beat, key, velocity)| ClipNote {
            beat,
            beats: 0.25,
            key,
            velocity,
        })
        .to_vec();
    }
}

fn noise_riser(maker: &mut Maker) {
    maker.volume(-5.0);
    maker.mono(Voicing::Mono, 0.0);
    maker.oscillator(0, BasicShapes, 0.66, -16.0, |params| {
        unison(7, 0.4, 1.0)(params);
        params.second_warp.set_base(Squeeze);
        params.second_warp_amount.set_base(0.2);
    });
    maker.noise(NoiseColor::White, -8.0);
    maker.filter(0, Bp12, 60.0, 0.45, 0.0);
    maker.envelope(0, 300.0, 100.0, 1.0, 400.0);
    maker.lfo(0, BeatDivision::FourBars, LfoTrigger::Once);
    maker.shape(0, &[(0.0, 0.0, 0.1), (1.0, 1.0, 0.0)]);
    maker.move_cutoff(From::Lfo1, 0, 0.5);
    maker.move_oscillator(From::Lfo1, 0, Pitch, 0.25);
    maker.effect(EffectKind::Reverb, 0.35, &[3.0, 130.0, 9_000.0, 0.0]);
}

fn chaos_drone(maker: &mut Maker) {
    maker.volume(-12.0);
    maker.oscillator(0, Digital, 0.4, -7.0, |params| {
        unison(4, 0.3, 1.0)(params);
        params.first_warp.set_base(Bend);
        params.first_warp_amount.set_base(0.3);
    });
    maker.oscillator(1, Growl, 0.5, -11.0, |params| {
        params.coarse_tune.set_base(-12);
        params.first_warp.set_base(Fold);
        params.first_warp_amount.set_base(0.3);
    });
    maker.filter(0, Ladder, 76.0, 0.4, 6.0);
    maker.envelope(0, 900.0, 500.0, 1.0, 2_000.0);
    maker.lfo_hertz(0, LfoMode::Lorenz, 0.4);
    maker.lfo_hertz(1, LfoMode::Rossler, 0.25);
    maker.move_oscillator(From::Lfo1, 0, Position, 0.4);
    maker.move_oscillator(From::Lfo1Y, 0, FirstWarp, 0.3);
    maker.move_oscillator(From::Lfo2, 1, Position, 0.4);
    maker.move_cutoff(From::Lfo2Y, 0, 0.15);
    maker.effect(EffectKind::FrequencyShifter, 0.25, &[37.0]);
    maker.effect(EffectKind::Reverb, 0.4, &[7.0, 140.0, 4_500.0, 40.0]);
}
