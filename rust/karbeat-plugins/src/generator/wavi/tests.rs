#![allow(
    clippy::unwrap_used,
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "test signals have fixed lengths"
)]

use std::f32::consts::TAU;

use hashbrown::HashSet;
use karbeat_dsp::{
    distortion::DistortionType, modulation_lfo::LfoMode, voice_filter::VoiceFilterType,
    wavetable::BuiltinTable, wavetable_oscillator::CrossModulation,
};
use karbeat_plugin_api::types::{AudioBusBuffer, ProcessingMode};

use super::{
    matrix::{FilterTarget, OscillatorTarget, describe, effect, filter, oscillator},
    params::{
        FilterDestination, FilterRouting, LfoTrigger, ModulationSource, OscillatorMode,
        PortamentoMode, Voicing,
    },
    patch::{EffectKind, RackSlot, TableData},
    sequencer::ClipNote,
    *,
};

const RATE: f32 = 48_000.0;

/// A key that is pressed or let go of at a sample.
type KeyMove = (usize, u8, bool);

fn on(offset: usize, key: u8) -> KeyMove {
    (offset, key, true)
}

fn off(offset: usize, key: u8) -> KeyMove {
    (offset, key, false)
}

fn message(key: u8, pressed: bool) -> MidiMessage {
    if pressed {
        MidiMessage::NoteOn {
            note_id: None,
            channel: 0,
            key,
            velocity: 127,
        }
    } else {
        MidiMessage::NoteOff {
            note_id: None,
            channel: 0,
            key,
        }
    }
}

/// How a test plays the synth.
struct Stage<'a> {
    playing: bool,
    block: usize,
    sources: [Option<AudioSourceView<'a>>; LENT_SOURCES],
}

impl Default for Stage<'_> {
    fn default() -> Self {
        Self {
            playing: false,
            block: 512,
            sources: [None; LENT_SOURCES],
        }
    }
}

impl Stage<'_> {
    /// Plays at 120 BPM and returns both channels.
    fn play(&self, wavi: &mut Wavi, frames: usize, events: &[KeyMove]) -> [Vec<f32>; 2] {
        let mut left = vec![0.0; frames];
        let mut right = vec![0.0; frames];
        let mut from = 0;
        while from < frames {
            let to = frames.min(from + self.block);
            let midi: Vec<MidiEvent> = events
                .iter()
                .filter(|(offset, ..)| (from..to).contains(offset))
                .map(|(offset, key, pressed)| MidiEvent {
                    sample_offset: offset - from,
                    data: message(*key, *pressed),
                })
                .collect();
            let seconds = from as f64 / f64::from(RATE);
            let context = ProcessContext {
                bpm: 120.0,
                time_sig_numerator: 4,
                time_sig_denominator: 4,
                is_playing: self.playing,
                is_recording: false,
                mode: ProcessingMode::Realtime,
                project_time_seconds: seconds,
                project_time_samples: from as u64,
                beat_position: 1.0 + seconds * 2.0,
                bar_position: 1.0 + seconds / 2.0,
                loop_start_beat: None,
                loop_end_beat: None,
                midi_events: &midi,
                param_changes: &[],
                audio_sources: self.sources,
            };
            wavi.process(
                &mut AudioBuffers {
                    main_inputs: &mut [],
                    main_outputs: &mut [AudioBusBuffer {
                        channel_data: &mut [&mut left[from..to], &mut right[from..to]],
                        is_silent: false,
                    }],
                    aux_inputs: &mut [],
                    aux_outputs: &mut [],
                },
                &context,
            );
            from = to;
        }
        [left, right]
    }
}

fn wavi(edit: impl Fn(&mut Wavi, &mut WaviPatch)) -> Wavi {
    let mut wavi = Wavi::default();
    let mut patch = WaviPatch::default();
    edit(&mut wavi, &mut patch);
    wavi.set_patch(patch).unwrap();
    wavi.prepare(RATE, 512);
    wavi
}

/// Level of one frequency in a signal.
fn level(samples: &[f32], hertz: f32) -> f32 {
    let (mut re, mut im) = (0.0_f32, 0.0_f32);
    for (index, sample) in samples.iter().enumerate() {
        let (sin, cos) = (TAU * hertz * index as f32 / RATE).sin_cos();
        let window = 0.5 - 0.5 * (TAU * index as f32 / samples.len() as f32).cos();
        re += sample * cos * window;
        im += sample * sin * window;
    }
    4.0 * (re * re + im * im).sqrt() / samples.len() as f32
}

fn peak(samples: &[f32]) -> f32 {
    samples
        .iter()
        .fold(0.0, |peak, sample| peak.max(sample.abs()))
}

fn route(wavi: &mut Wavi, slot: usize, source: ModulationSource, to: usize, amount: f32) {
    let row = &mut wavi.slots[slot];
    row.source.set_base(source);
    row.destination.set_base(to as i32);
    row.amount.set_base(amount);
}

/// A synth that uses as many of its parts as possible.
fn busy() -> Wavi {
    wavi(|wavi, patch| {
        wavi.master.velocity_sensitivity.set_base(0.5);
        wavi.master.filter_routing.set_base(FilterRouting::Serial);
        for (index, oscillator) in wavi.oscillators.iter_mut().enumerate() {
            oscillator.enabled.set_base(true);
            oscillator.table.set_base(BuiltinTable::Growl);
            oscillator.unison_voices.set_base(3 + index as i32);
            oscillator.first_warp.set_base(DistortionType::Sync);
            oscillator.first_warp_amount.set_base(0.3);
            oscillator.level_db.set_base(Db::new(-12.0));
        }
        wavi.oscillators[0]
            .cross_mode
            .set_base(CrossModulation::Phase);
        wavi.oscillators[0].cross_amount.set_base(0.4);
        wavi.sub.enabled.set_base(true);
        wavi.noise.enabled.set_base(true);
        for filter in &mut wavi.filters {
            filter.enabled.set_base(true);
            filter.kind.set_base(VoiceFilterType::Ladder);
        }
        wavi.lfos[0].mode.set_base(LfoMode::Lorenz);
        wavi.lfos[1].trigger.set_base(LfoTrigger::Free);
        route(
            wavi,
            0,
            ModulationSource::Lfo1,
            filter(0, FilterTarget::Cutoff),
            -0.3,
        );
        route(
            wavi,
            1,
            ModulationSource::Lfo2,
            oscillator(1, OscillatorTarget::Position),
            0.5,
        );
        route(wavi, 2, ModulationSource::Envelope2, effect(0, 0, 1), 0.5);
        wavi.master.first_send_db.set_base(Db::new(-12.0));
        for (chain, kind) in [EffectKind::Distortion, EffectKind::Reverb]
            .into_iter()
            .enumerate()
        {
            patch.rack[chain].slots[0] = RackSlot {
                kind,
                ..RackSlot::default()
            };
        }
    })
}

#[test]
fn a_note_has_its_pitch() {
    let mut wavi = wavi(|_, _| {});
    let [left, right] = Stage::default().play(&mut wavi, 24_000, &[on(0, 69)]);
    let tone = level(&left[12_000..], 440.0);
    assert!(tone > 0.1, "{tone}");
    for other in [220.0, 415.3, 466.2, 880.0] {
        assert!(level(&left[12_000..], other) < 0.01 * tone, "{other}");
    }
    assert_eq!(left, right);
}

#[test]
fn a_released_note_ends_and_frees_its_voice() {
    let mut wavi = wavi(|wavi, _| wavi.envelopes[0].release_ms.set_base(50.0));
    let stage = Stage::default();
    let [left, _] = stage.play(&mut wavi, 24_000, &[on(0, 60), off(12_000, 60)]);
    assert!(peak(&left[11_000..12_000]) > 0.05);
    assert_eq!(peak(&left[15_000..]), 0.0);
    assert!(!wavi.has_pending_work());
}

#[test]
fn the_block_size_does_not_change_the_sound() {
    let events = [
        on(100, 40),
        on(5_003, 52),
        off(9_001, 40),
        on(11_111, 45),
        off(15_000, 52),
    ];
    for playing in [false, true] {
        let run = |block| {
            Stage {
                playing,
                block,
                ..Stage::default()
            }
            .play(&mut busy(), 24_000, &events)
        };
        let whole = run(24_000);
        assert!(peak(&whole[0]) > 0.05);
        for block in [77, 512] {
            let split = run(block);
            for (split, whole) in split.iter().zip(&whole) {
                let difference = split
                    .iter()
                    .zip(whole)
                    .fold(0.0_f32, |most, (a, b)| most.max((a - b).abs()));
                // While playing, the song position is rounded differently in every block.
                let allowed = if playing { 1.0e-3 } else { 0.0 };
                assert!(difference <= allowed, "{block}: {difference}");
            }
        }
    }
}

#[test]
fn repeated_playback_is_identical() {
    let stage = Stage {
        playing: true,
        ..Stage::default()
    };
    let events = [on(100, 40), off(9_000, 40)];
    let mut wavi = busy();
    let first = stage.play(&mut wavi, 24_000, &events);
    wavi.reset();
    assert!(peak(&first[0]) > 0.05);
    assert!(first == stage.play(&mut wavi, 24_000, &events));
    assert!(first == stage.play(&mut busy(), 24_000, &events));
}

#[test]
fn the_state_keeps_everything() {
    let mut original = Wavi::default();
    let specs = original.get_parameter_specs();
    let ids: HashSet<u32> = specs.iter().map(|spec| spec.id).collect();
    assert_eq!(ids.len(), specs.len(), "two parameters share an id");
    let labels: HashSet<(&str, &str)> = specs
        .iter()
        .map(|spec| (spec.group.as_str(), spec.name.as_str()))
        .collect();
    assert_eq!(labels.len(), specs.len(), "two parameters have one label");

    for spec in &specs {
        original.set_parameter(spec.id, (0.3 * spec.min + 0.7 * spec.max) as f32);
    }
    let mut patch = WaviPatch::default();
    patch.tables[2] = Some(TableData::new("Mine", &vec![0.25; 4_096]));
    patch.sources[1] = Some(77);
    original.set_patch(patch.clone()).unwrap();
    let state = original.get_state();

    let mut restored = Wavi::default();
    restored.set_state(&state);
    for spec in &specs {
        assert_eq!(
            restored.get_parameter(spec.id),
            original.get_parameter(spec.id),
            "{}",
            spec.path
        );
    }
    assert_eq!(restored.patch(), &patch);
    assert_eq!(restored.audio_sources()[..3], [None, Some(77), None]);
    assert_eq!(patch_of_state(&state).unwrap(), patch);
    assert_eq!(restored.get_state(), state);
}

#[test]
fn a_new_effect_starts_with_its_usual_settings() {
    let mut wavi = Wavi::default();
    wavi.set_effect(2, 1, EffectKind::Reverb).unwrap();
    assert_eq!(wavi.patch().rack[2].slots[1].kind, EffectKind::Reverb);
    let params = &wavi.effects[17];
    let seconds = EffectKind::Reverb.knobs()[0].value(params.first.get());
    assert!((seconds - 1.8).abs() < 1.0e-3);
    assert_eq!(params.mix.get(), EffectKind::Reverb.usual_mix());
    assert!(wavi.set_effect(0, 8, EffectKind::Reverb).is_err());
}

#[test]
fn effects_are_added_after_the_others() {
    let mut wavi = Wavi::default();
    for expected in 0..EFFECT_SLOTS {
        assert_eq!(wavi.add_effect(1, EffectKind::Chorus), Ok(expected));
    }
    assert!(wavi.add_effect(1, EffectKind::Chorus).is_err());
    assert!(wavi.add_effect(3, EffectKind::Chorus).is_err());

    wavi.set_effect(1, 2, EffectKind::Empty).unwrap();
    wavi.set_effect(1, 5, EffectKind::Empty).unwrap();
    assert_eq!(wavi.add_effect(1, EffectKind::Delay), Ok(2));
    assert_eq!(wavi.patch().rack[1].order, [0, 1, 3, 4, 6, 7, 2, 5]);
}

#[test]
fn every_destination_of_the_matrix_is_a_parameter() {
    let paths: HashSet<String> = Wavi::static_parameter_specs()
        .into_iter()
        .map(|spec| spec.path)
        .collect();
    for (_, path) in (0..=matrix::LAST_DESTINATION).filter_map(describe) {
        assert!(paths.contains(&path), "{path}");
    }
}

#[test]
fn the_matrix_moves_a_control() {
    let amplitude = |amount| {
        let mut wavi = wavi(|wavi, _| {
            wavi.macros.macro_1.set_base(1.0);
            let target = oscillator(0, OscillatorTarget::Level);
            route(wavi, 7, ModulationSource::Macro1, target, amount);
        });
        let [left, _] = Stage::default().play(&mut wavi, 12_000, &[on(0, 60)]);
        peak(&left[6_000..])
    };
    // A share of 0.1 of the 66 dB range is 6.6 dB.
    let ratio = amplitude(0.0) / amplitude(-0.1);
    assert!((20.0 * ratio.log10() - 6.6).abs() < 0.1, "{ratio}");
}

#[test]
fn polyphony_and_mono_limit_the_notes() {
    let tones = |voicing, polyphony| {
        let mut wavi = wavi(|wavi, _| {
            wavi.master.voicing.set_base(voicing);
            wavi.master.polyphony.set_base(polyphony);
        });
        let events = [on(0, 57), on(4_800, 69), on(9_600, 81)];
        let [left, _] = Stage::default().play(&mut wavi, 36_000, &events);
        [220.0, 440.0, 880.0].map(|hertz| level(&left[12_000..], hertz) > 0.05)
    };
    assert_eq!(tones(Voicing::Poly, 8), [true, true, true]);
    assert_eq!(tones(Voicing::Poly, 2), [false, true, true]);
    assert_eq!(tones(Voicing::Mono, 8), [false, false, true]);
    assert_eq!(tones(Voicing::Legato, 8), [false, false, true]);
}

#[test]
fn letting_go_of_a_mono_key_returns_to_the_held_one() {
    for voicing in [Voicing::Mono, Voicing::Legato] {
        let mut wavi = wavi(|wavi, _| wavi.master.voicing.set_base(voicing));
        let events = [on(0, 57), on(4_800, 69), off(9_600, 69), off(36_000, 57)];
        let [left, _] = Stage::default().play(&mut wavi, 96_000, &events);
        assert!(level(&left[12_000..36_000], 220.0) > 0.05);
        assert!(level(&left[12_000..36_000], 440.0) < 0.005);
        assert_eq!(peak(&left[72_000..]), 0.0, "{voicing:?}");
    }
}

#[test]
fn a_glide_arrives_at_its_key() {
    let mut wavi = wavi(|wavi, _| {
        wavi.master.voicing.set_base(Voicing::Legato);
        wavi.master.glide_mode.set_base(PortamentoMode::Always);
        wavi.master.glide_seconds.set_base(0.2);
    });
    let [left, _] = Stage::default().play(&mut wavi, 48_000, &[on(0, 57), on(12_000, 69)]);
    // Halfway through the glide, the pitch is halfway between the keys.
    let halfway = &left[15_800..17_800];
    assert!(level(halfway, 311.1) > 2.0 * level(halfway, 440.0));
    assert!(level(&left[24_000..], 440.0) > 0.1);
}

#[test]
fn recorded_sound_plays_through_granular_and_spectral() {
    // A tone of 440 Hz, recorded as key 69.
    let samples: Vec<f32> = (0..48_000)
        .map(|index| (TAU * 440.0 * index as f32 / RATE).sin())
        .collect();
    let view = AudioSourceView {
        samples: &samples,
        channels: 1,
        sample_rate: RATE as u32,
        gain: Linear::UNITY,
    };
    for mode in [OscillatorMode::Granular, OscillatorMode::Spectral] {
        for loaded in [true, false] {
            let mut wavi = Wavi::default();
            wavi.oscillators[0].mode.set_base(mode);
            wavi.oscillators[0].root_note.set_base(69);
            wavi.oscillators[0].position.set_base(0.5);
            wavi.oscillators[0].grain_spray.set_base(0.0);
            let mut patch = WaviPatch::default();
            patch.sources[0] = Some(5);
            wavi.set_patch(patch).unwrap();
            let lend = |handle: u64| (loaded && handle == 5).then_some(view);
            wavi.analyse_sources(&lend);
            wavi.prepare(RATE, 512);
            let stage = Stage {
                sources: [lend(5); LENT_SOURCES],
                ..Stage::default()
            };
            let [left, _] = stage.play(&mut wavi, 24_000, &[on(0, 81)]);
            let tone = level(&left[8_000..], 880.0);
            if loaded {
                assert!(tone > 0.05, "{mode:?} {tone}");
                assert!(level(&left[8_000..], 440.0) < 0.1 * tone, "{mode:?}");
            } else {
                assert_eq!(peak(&left), 0.0, "{mode:?}");
            }
        }
    }
}

#[test]
fn the_arpeggiator_and_clips_play_and_let_go() {
    let run = |clips: bool, arp: bool| {
        let mut wavi = wavi(|wavi, patch| {
            wavi.envelopes[0].release_ms.set_base(5.0);
            wavi.envelopes[0].attack_ms.set_base(1.0);
            wavi.clip.enabled.set_base(clips);
            wavi.arp.enabled.set_base(arp);
            patch.clips[0].notes.push(ClipNote {
                beat: 0.5,
                beats: 0.25,
                key: 72,
                velocity: 127,
            });
        });
        let stage = Stage {
            playing: true,
            ..Stage::default()
        };
        let events = [on(0, 60), off(30_000, 60)];
        let [left, _] = stage.play(&mut wavi, 48_000, &events);
        assert!(!wavi.has_pending_work());
        assert_eq!(peak(&left[32_000..]), 0.0, "{clips} {arp}");
        // The middle of every eighth of a beat.
        [1_500, 4_500, 7_500, 13_500].map(|at| peak(&left[at..at + 200]) > 0.01)
    };
    assert_eq!(run(false, false), [true, true, true, true]);
    assert_eq!(run(false, true), [true, false, true, true]);
    assert_eq!(run(true, false), [false, false, false, true]);
}

#[test]
fn switching_the_arpeggiator_on_leaves_no_note_hanging() {
    let mut wavi = wavi(|wavi, _| wavi.envelopes[0].release_ms.set_base(5.0));
    let stage = Stage::default();
    stage.play(&mut wavi, 4_800, &[on(0, 60)]);
    wavi.arp.enabled.set_base(true);
    stage.play(&mut wavi, 4_800, &[off(0, 60)]);
    assert!(!wavi.has_pending_work());

    stage.play(&mut wavi, 4_800, &[on(0, 60)]);
    wavi.arp.enabled.set_base(false);
    stage.play(&mut wavi, 4_800, &[]);
    assert!(!wavi.has_pending_work());
}

#[test]
fn a_filter_destination_reaches_its_filter() {
    let run = |destination| {
        let mut wavi = wavi(|wavi, _| {
            wavi.oscillators[0].destination.set_base(destination);
            wavi.filters[1].enabled.set_base(true);
            wavi.filters[1].cutoff_note.set_base(30.0);
        });
        let [left, _] = Stage::default().play(&mut wavi, 24_000, &[on(0, 84)]);
        peak(&left[12_000..])
    };
    let open = run(FilterDestination::Filter1);
    assert!(run(FilterDestination::Filter2) < 0.05 * open);
    let both = run(FilterDestination::Both);
    assert!((both / open - 1.0).abs() < 0.1);
}

#[test]
fn every_preset_sounds_at_a_similar_level() {
    let names: HashSet<&str> = PRESETS.iter().map(|preset| preset.name).collect();
    assert_eq!(names.len(), PRESETS.len());
    let stage = Stage {
        playing: true,
        ..Stage::default()
    };
    let mut wrong = Vec::new();
    for (index, preset) in PRESETS.iter().enumerate() {
        let mut wavi = Wavi::default();
        wavi.load_preset(index);
        assert_eq!(wavi.current_preset_index(), Some(index));
        wavi.prepare(RATE, 512);
        // Basses play one low note, and everything else a chord.
        let events = if preset.category == "Bass" {
            vec![on(0, 36)]
        } else {
            vec![on(0, 60), on(0, 63), on(0, 67)]
        };
        // Risers take four bars to reach their full level.
        let frames = if preset.category == "Effect" {
            384_000
        } else {
            96_000
        };
        let [left, right] = stage.play(&mut wavi, frames, &events);
        let loudest = 20.0 * peak(&left).max(peak(&right)).log10();
        if !(-14.0..=-3.0).contains(&loudest) {
            wrong.push(format!("{}: {loudest:.1} dB", preset.name));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
