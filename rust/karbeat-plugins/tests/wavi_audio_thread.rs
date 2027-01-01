//! Runs Wavi the way the audio thread does: it must not allocate, and it must be fast enough.

#![allow(
    clippy::unwrap_used,
    clippy::print_stdout,
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_precision_loss,
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    reason = "test signals have fixed lengths, and the measurement is printed for a person"
)]

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    time::Instant,
};

use karbeat_dsp::{
    distortion::DistortionType, voice_filter::VoiceFilterType, wavetable::BuiltinTable,
    wavetable_oscillator::CrossModulation,
};
use karbeat_plugin_api::{
    prelude::*,
    types::{AudioBusBuffer, ProcessingMode},
};
use karbeat_plugins::generator::wavi::{
    Wavi,
    matrix::{FilterTarget, OscillatorTarget, effect, filter, oscillator},
    params::{ModulationSource, OscillatorMode},
    patch::{EffectKind, RackSlot, WaviPatch},
    sequencer::ClipNote,
};

const RATE: f32 = 48_000.0;
const BLOCK: usize = 256;

struct CountingAllocator;

thread_local! {
    static WATCH: Cell<bool> = const { Cell::new(false) };
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

fn count() {
    if WATCH.try_with(Cell::get).unwrap_or(false) {
        let _ = CALLS.try_with(|calls| calls.set(calls.get() + 1));
    }
}

// SAFETY: every operation goes to `System` unchanged; counting does not allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: the caller's layout is passed on.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        count();
        // SAFETY: the pointer goes back to the allocator it came from.
        unsafe { System.dealloc(pointer, layout) };
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count();
        // SAFETY: the caller's pointer, layout, and size are passed on.
        unsafe { System.realloc(pointer, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

struct Player<'a> {
    wavi: Wavi,
    block: usize,
    left: Vec<f32>,
    right: Vec<f32>,
    source: Option<AudioSourceView<'a>>,
}

impl<'a> Player<'a> {
    fn new(
        source: Option<AudioSourceView<'a>>,
        edit: impl FnOnce(&mut Wavi, &mut WaviPatch),
    ) -> Self {
        let mut wavi = Wavi::default();
        let mut patch = WaviPatch::default();
        if source.is_some() {
            patch.sources = [Some(1); 3];
        }
        edit(&mut wavi, &mut patch);
        wavi.set_patch(patch).unwrap();
        wavi.analyse_sources(&|_| source);
        wavi.prepare(RATE, BLOCK);
        Self {
            wavi,
            block: 0,
            left: vec![0.0; BLOCK],
            right: vec![0.0; BLOCK],
            source,
        }
    }

    fn block(&mut self, events: &[MidiEvent]) {
        let samples = self.block * BLOCK;
        let seconds = samples as f64 / f64::from(RATE);
        let context = ProcessContext {
            bpm: 128.0,
            time_sig_numerator: 4,
            time_sig_denominator: 4,
            is_playing: true,
            is_recording: false,
            mode: ProcessingMode::Realtime,
            project_time_seconds: seconds,
            project_time_samples: samples as u64,
            beat_position: 1.0 + seconds * 128.0 / 60.0,
            bar_position: 1.0,
            loop_start_beat: None,
            loop_end_beat: None,
            midi_events: events,
            param_changes: &[],
            audio_sources: [self.source; LENT_SOURCES],
        };
        self.wavi.process(
            &mut AudioBuffers {
                main_inputs: &mut [],
                main_outputs: &mut [AudioBusBuffer {
                    channel_data: &mut [&mut self.left, &mut self.right],
                    is_silent: false,
                }],
                aux_inputs: &mut [],
                aux_outputs: &mut [],
            },
            &context,
        );
        self.block += 1;
    }

    fn peak(&self) -> f32 {
        self.left
            .iter()
            .fold(0.0, |peak, sample| peak.max(sample.abs()))
    }
}

fn note(offset: usize, key: u8, velocity: u8) -> MidiEvent {
    MidiEvent {
        sample_offset: offset,
        data: MidiMessage::NoteOn {
            note_id: None,
            channel: 0,
            key,
            velocity,
        },
    }
}

fn route(wavi: &mut Wavi, slot: usize, source: ModulationSource, to: usize, amount: f32) {
    let row = &mut wavi.slots[slot];
    row.source.set_base(source);
    row.destination.set_base(to as i32);
    row.amount.set_base(amount);
}

/// A sound as heavy as the basses of a loud electronic track.
fn heavy(wavi: &mut Wavi, patch: &mut WaviPatch) {
    for oscillator in &mut wavi.oscillators {
        oscillator.enabled.set_base(true);
        oscillator.table.set_base(BuiltinTable::Growl);
        oscillator.unison_voices.set_base(7);
        oscillator.first_warp.set_base(DistortionType::Bend);
        oscillator.first_warp_amount.set_base(0.5);
    }
    wavi.oscillators[0]
        .cross_mode
        .set_base(CrossModulation::Phase);
    wavi.oscillators[0].cross_amount.set_base(0.3);
    wavi.sub.enabled.set_base(true);
    wavi.noise.enabled.set_base(true);
    for filter in &mut wavi.filters {
        filter.enabled.set_base(true);
        filter.kind.set_base(VoiceFilterType::Ladder);
    }
    let cutoff = filter(0, FilterTarget::Cutoff);
    let position = oscillator(0, OscillatorTarget::Position);
    route(wavi, 0, ModulationSource::Lfo1, cutoff, 0.3);
    route(wavi, 1, ModulationSource::Envelope2, position, 0.7);
    route(wavi, 2, ModulationSource::Lfo2, effect(0, 0, 1), 0.2);
    for (slot, kind) in patch.rack[0].slots.iter_mut().zip([
        EffectKind::Distortion,
        EffectKind::Equalizer,
        EffectKind::Compressor,
        EffectKind::Chorus,
    ]) {
        slot.kind = kind;
    }
}

#[test]
fn processing_never_allocates() {
    let samples: Vec<f32> = (0..96_000)
        .map(|index| (index as f32 * 0.05).sin())
        .collect();
    let source = AudioSourceView {
        samples: &samples,
        channels: 2,
        sample_rate: 44_100,
        gain: Linear::UNITY,
    };
    for mode in [
        OscillatorMode::Wavetable,
        OscillatorMode::Granular,
        OscillatorMode::Spectral,
    ] {
        let mut player = Player::new(Some(source), |wavi, patch| {
            heavy(wavi, patch);
            for oscillator in &mut wavi.oscillators {
                oscillator.mode.set_base(mode);
            }
            wavi.clip.enabled.set_base(true);
            wavi.arp.enabled.set_base(true);
            for (beat, key) in [(0.0, 60), (0.0, 67), (1.0, 63), (2.5, 72)] {
                patch.clips[0].notes.push(ClipNote {
                    beat,
                    beats: 1.5,
                    key,
                    velocity: 100,
                });
            }
            // Every effect takes part, spread over the three chains.
            let kinds = (0..EffectKind::variants().len()).map(EffectKind::from_index);
            let slots = patch.rack.iter_mut().flat_map(|chain| &mut chain.slots);
            for (slot, kind) in slots.zip(kinds) {
                *slot = RackSlot {
                    kind,
                    ..RackSlot::default()
                };
            }
            wavi.master.first_send_db.set_base(Db::new(-6.0));
            wavi.master.second_send_db.set_base(Db::new(-6.0));
        });

        let mut loudest = 0.0_f32;
        for block in 0..600 {
            let events = match block {
                0 => vec![note(0, 48, 100), note(5, 55, 90)],
                200 => vec![note(100, 48, 0), note(100, 50, 100)],
                400 => vec![note(7, 50, 0), note(9, 55, 0)],
                _ => Vec::new(),
            };
            player.wavi.arp.enabled.set_base(block < 300);
            WATCH.set(true);
            player.block(&events);
            WATCH.set(false);
            loudest = loudest.max(player.peak());
        }
        assert!(loudest > 0.01 && loudest.is_finite(), "{mode:?} {loudest}");
        assert_eq!(CALLS.get(), 0, "{mode:?}");
    }
}

/// Prints how much of the available time Wavi takes. Run it with
/// `cargo test -p karbeat-plugins --test wavi_audio_thread -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn measure() {
    let started = Instant::now();
    drop(Player::new(None, |_, _| {}));
    println!("first instance: {:?}", started.elapsed());
    let started = Instant::now();
    drop(Player::new(None, |_, _| {}));
    println!("next instance:  {:?}", started.elapsed());

    let load = |name: &str, notes: u8, edit: &dyn Fn(&mut Wavi, &mut WaviPatch)| {
        let mut player = Player::new(None, |wavi, patch| {
            wavi.master.polyphony.set_base(16);
            edit(wavi, patch);
        });
        let chord: Vec<MidiEvent> = (0..notes)
            .map(|index| note(0, 40 + 3 * index, 100))
            .collect();
        player.block(&chord);
        let blocks = 1_500;
        let started = Instant::now();
        for _ in 0..blocks {
            player.block(&[]);
        }
        let available = f64::from(blocks) * BLOCK as f64 / f64::from(RATE);
        let share = 100.0 * started.elapsed().as_secs_f64() / available;
        println!("{name}, {notes} notes: {share:.2} %");

        // Long after the notes ended, where denormal numbers would show as a rising load.
        let ends: Vec<MidiEvent> = (0..notes).map(|index| note(0, 40 + 3 * index, 0)).collect();
        player.block(&ends);
        for _ in 0..blocks {
            player.block(&[]);
        }
        let started = Instant::now();
        for _ in 0..blocks {
            player.block(&[]);
        }
        let share = 100.0 * started.elapsed().as_secs_f64() / available;
        println!("{name}, {notes} notes released: {share:.2} %");
    };
    load("silent", 0, &|_, _| {});
    load("default", 1, &|_, _| {});
    load("default", 8, &|_, _| {});
    load("heavy", 1, &heavy);
    load("heavy", 4, &heavy);
    load("heavy", 16, &heavy);
}
