//! The Schroeder, room, and hall reverbs as plugins. The algorithms are in
//! `karbeat_dsp::reverb`; this file connects them to the engine: buffers in, buffers out.

#![allow(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "channel and frame counts are limited to the buffers' own lengths before indexing"
)]

use std::marker::PhantomData;

use karbeat_dsp::reverb::{FdnReverb, SchroederReverb};
use karbeat_macros::{auto_param, karbeat_plugin};
use karbeat_plugin_api::prelude::*;
use karbeat_utils::hash::hash_str;

const DEFAULT_SAMPLE_RATE: f32 = 48_000.0;
const DEFAULT_CHANNELS: usize = 2;

/// Channels and frames that the main input and output have in common, up to `channels`.
fn shared_layout(input: &[&mut [f32]], output: &[&mut [f32]], channels: usize) -> (usize, usize) {
    let frames = input
        .iter()
        .chain(output)
        .map(|channel| channel.len())
        .min()
        .unwrap_or(0);

    (channels.min(input.len()).min(output.len()), frames)
}

// =====================================
// Schroeder reverb
// =====================================

/// Adds the sound of a room with Schroeder's comb and allpass filters.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawSchroederReverb {
    #[nested(prefix = "reverb/")]
    pub reverb: SchroederReverb,

    channels: usize,
    sample_rate: f32,
}

impl Default for DigidawSchroederReverb {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.channels = DEFAULT_CHANNELS;
        plugin.sample_rate = DEFAULT_SAMPLE_RATE;
        plugin
    }
}

impl DigidawSchroederReverb {
    fn prepare_reverb(&mut self) {
        self.reverb
            .prepare(f64::from(self.sample_rate), self.channels);
    }
}

#[auto_param]
impl AudioPlugin for DigidawSchroederReverb {
    fn name(&self) -> &str {
        "DigiDAW Schroeder Reverb"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate;
        self.prepare_reverb();
    }

    fn settle_parameters(&mut self) {
        self.reverb.settle_parameters();
    }

    fn reset(&mut self) {
        self.reverb.reset();
    }

    fn set_io_layout(&mut self, inputs: &[BusConfig], _outputs: &[BusConfig]) {
        let channels = inputs
            .first()
            .map_or(DEFAULT_CHANNELS, |bus| bus.channel_count);

        if self.channels != channels {
            self.channels = channels;
            self.prepare_reverb();
        }
    }

    /// The engine keeps the plugin running this long after its input ends, so the reverb can
    /// ring out.
    fn tail_samples(&self) -> u32 {
        self.reverb.tail_samples() as u32
    }

    fn process(&mut self, buffers: &mut AudioBuffers, _context: &ProcessContext) {
        let (Some(input), Some(output)) = (
            buffers.main_inputs.first(),
            buffers.main_outputs.first_mut(),
        ) else {
            return;
        };

        let input = &input.channel_data;
        let output = &mut output.channel_data;
        let (channels, frames) = shared_layout(input, output, self.channels);

        self.reverb.update_parameters();

        for frame in 0..frames {
            let mix = self.reverb.next_mix();

            for channel in 0..channels {
                let sample = f64::from(input[channel][frame]);

                output[channel][frame] = self.reverb.process_sample(channel, sample, mix) as f32;
            }
        }
    }
}

impl AudioPluginBuilder for DigidawSchroederReverb {
    fn build() -> Self {
        Self::default()
    }
}

impl Manifestable for DigidawSchroederReverb {
    fn build_manifest() -> PluginManifest {
        let id = "effect_schroeder_reverb";

        PluginManifest {
            id: hash_str(id),
            id_string: id.to_string(),
            name: "DigiDAW Schroeder Reverb".to_string(),
            internal_type: "DigidawSchroederReverb".to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

// =====================================
// Room and hall reverb
// =====================================

/// A space that [`DigidawFdnReverb`] imitates.
pub trait ReverbKind: Clone + Send + Sync + 'static {
    const NAME: &'static str;
    const ID: &'static str;

    /// Name of the plugin's type, which its screen is generated for.
    const TYPE_NAME: &'static str;

    fn reverb() -> FdnReverb;
}

#[derive(Clone, Debug)]
pub struct Room;

impl ReverbKind for Room {
    const NAME: &'static str = "DigiDAW Room Reverb";
    const ID: &'static str = "effect_room_reverb";
    const TYPE_NAME: &'static str = "DigidawRoomReverb";

    fn reverb() -> FdnReverb {
        FdnReverb::room()
    }
}

#[derive(Clone, Debug)]
pub struct Hall;

impl ReverbKind for Hall {
    const NAME: &'static str = "DigiDAW Hall Reverb";
    const ID: &'static str = "effect_hall_reverb";
    const TYPE_NAME: &'static str = "DigidawHallReverb";

    fn reverb() -> FdnReverb {
        FdnReverb::hall()
    }
}

pub type DigidawRoomReverb = DigidawFdnReverb<Room>;
pub type DigidawHallReverb = DigidawFdnReverb<Hall>;

/// Adds the sound of a space with a feedback delay network.
#[karbeat_plugin]
#[derive(Clone, Debug)]
pub struct DigidawFdnReverb<K: ReverbKind> {
    #[nested(prefix = "reverb/")]
    pub reverb: FdnReverb,

    /// One sample per channel, on its way through the reverb.
    frame: Vec<f64>,
    sample_rate: f32,
    kind: PhantomData<K>,
}

impl<K: ReverbKind> Default for DigidawFdnReverb<K> {
    fn default() -> Self {
        let mut plugin = Self::base_default();
        plugin.reverb = K::reverb();
        plugin.frame = vec![0.0; DEFAULT_CHANNELS];
        plugin.sample_rate = DEFAULT_SAMPLE_RATE;
        plugin
    }
}

impl<K: ReverbKind> DigidawFdnReverb<K> {
    fn prepare_reverb(&mut self) {
        self.reverb
            .prepare(f64::from(self.sample_rate), self.frame.len());
    }
}

#[auto_param]
impl<K: ReverbKind> AudioPlugin for DigidawFdnReverb<K> {
    fn name(&self) -> &str {
        K::NAME
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Effect
    }

    fn prepare(&mut self, sample_rate: f32, _max_buffer_size: usize) {
        self.sample_rate = sample_rate;
        self.prepare_reverb();
    }

    fn settle_parameters(&mut self) {
        self.reverb.settle_parameters();
    }

    fn reset(&mut self) {
        self.reverb.reset();
    }

    fn set_io_layout(&mut self, inputs: &[BusConfig], _outputs: &[BusConfig]) {
        let channels = inputs
            .first()
            .map_or(DEFAULT_CHANNELS, |bus| bus.channel_count);

        if self.frame.len() != channels {
            self.frame = vec![0.0; channels];
            self.prepare_reverb();
        }
    }

    /// The engine keeps the plugin running this long after its input ends, so the reverb can
    /// ring out.
    fn tail_samples(&self) -> u32 {
        self.reverb.tail_samples() as u32
    }

    fn process(&mut self, buffers: &mut AudioBuffers, _context: &ProcessContext) {
        let (Some(input), Some(output)) = (
            buffers.main_inputs.first(),
            buffers.main_outputs.first_mut(),
        ) else {
            return;
        };

        let input = &input.channel_data;
        let output = &mut output.channel_data;
        let (channels, frames) = shared_layout(input, output, self.frame.len());

        for index in 0..frames {
            for channel in 0..channels {
                self.frame[channel] = f64::from(input[channel][index]);
            }

            self.reverb.process_frame(&mut self.frame);

            for channel in 0..channels {
                output[channel][index] = self.frame[channel] as f32;
            }
        }
    }
}

impl<K: ReverbKind> AudioPluginBuilder for DigidawFdnReverb<K> {
    fn build() -> Self {
        Self::default()
    }
}

impl<K: ReverbKind> Manifestable for DigidawFdnReverb<K> {
    fn build_manifest() -> PluginManifest {
        PluginManifest {
            id: hash_str(K::ID),
            id_string: K::ID.to_string(),
            name: K::NAME.to_string(),
            internal_type: K::TYPE_NAME.to_string(),
            is_synth: false,
            parameters: Self::static_parameter_specs(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAMES: usize = 9_600;

    fn context() -> ProcessContext<'static> {
        ProcessContext {
            bpm: 120.0,
            time_sig_numerator: 4,
            time_sig_denominator: 4,
            is_playing: true,
            is_recording: false,
            mode: ProcessingMode::Realtime,
            project_time_seconds: 0.0,
            project_time_samples: 0,
            beat_position: 0.0,
            bar_position: 0.0,
            loop_start_beat: None,
            loop_end_beat: None,
            midi_events: &[],
            param_changes: &[],
            audio_sources: Default::default(),
        }
    }

    /// Plays a click on both channels in blocks of `block` frames.
    fn play_click(plugin: &mut impl AudioPlugin, block: usize) -> [Vec<f32>; 2] {
        let mut input = vec![0.0_f32; FRAMES];
        input[0] = 1.0;
        let mut rendered = [Vec::new(), Vec::new()];

        for chunk in input.chunks(block) {
            let (mut in_left, mut in_right) = (chunk.to_vec(), chunk.to_vec());
            let (mut out_left, mut out_right) = (vec![0.0; chunk.len()], vec![0.0; chunk.len()]);

            plugin.process(
                &mut AudioBuffers {
                    main_inputs: &mut [AudioBusBuffer {
                        channel_data: &mut [&mut in_left, &mut in_right],
                        is_silent: false,
                    }],
                    main_outputs: &mut [AudioBusBuffer {
                        channel_data: &mut [&mut out_left, &mut out_right],
                        is_silent: false,
                    }],
                    aux_inputs: &mut [],
                    aux_outputs: &mut [],
                },
                &context(),
            );

            rendered[0].extend(out_left);
            rendered[1].extend(out_right);
        }

        rendered
    }

    fn prepared<P: AudioPlugin + Default>() -> P {
        let mut plugin = P::default();
        plugin.prepare(48_000.0, FRAMES);
        plugin
    }

    fn rings_on_with_different_channels(plugin: &mut impl AudioPlugin) {
        let [left, right] = play_click(plugin, FRAMES);

        assert!(left[0] > 0.9, "the dry click stays audible");
        assert!(left[4_800..].iter().any(|sample| sample.abs() > 1e-3));
        assert_ne!(left, right);
    }

    #[test]
    fn a_click_rings_on_and_differs_between_the_channels() {
        rings_on_with_different_channels(&mut prepared::<DigidawSchroederReverb>());
        rings_on_with_different_channels(&mut prepared::<DigidawRoomReverb>());
        rings_on_with_different_channels(&mut prepared::<DigidawHallReverb>());
    }

    fn ignores_the_block_size<P: AudioPlugin + Default>() {
        let whole = play_click(&mut prepared::<P>(), FRAMES);
        let blocks = play_click(&mut prepared::<P>(), 97);

        assert_eq!(whole, blocks);
    }

    #[test]
    fn the_output_does_not_depend_on_the_block_size() {
        ignores_the_block_size::<DigidawSchroederReverb>();
        ignores_the_block_size::<DigidawRoomReverb>();
        ignores_the_block_size::<DigidawHallReverb>();
    }

    #[test]
    fn a_longer_decay_reports_a_longer_tail() {
        let mut schroeder: DigidawSchroederReverb = prepared();
        let short = schroeder.tail_samples();
        schroeder.reverb.decay_seconds.set_base(6.0);
        assert!(schroeder.tail_samples() > short * 3);

        let mut hall: DigidawHallReverb = prepared();
        let short = hall.tail_samples();
        hall.reverb.decay.seconds.set_base(8.0);
        assert!(hall.tail_samples() > short * 3);
    }

    #[test]
    fn room_and_hall_share_parameters_but_not_defaults() {
        let room = DigidawRoomReverb::static_parameter_specs();
        let hall = DigidawHallReverb::static_parameter_specs();

        assert!(
            room.iter()
                .map(|spec| spec.id)
                .eq(hall.iter().map(|spec| spec.id))
        );
        assert!(
            room.iter()
                .chain(&hall)
                .all(|spec| spec.value == spec.default_value)
        );
        assert!(
            room.iter()
                .zip(&hall)
                .any(|(room, hall)| room.default_value != hall.default_value)
        );
    }
}
