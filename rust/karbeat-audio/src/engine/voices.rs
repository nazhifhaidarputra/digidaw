use karbeat_plugin_api::types::{MidiEvent, MidiMessage, NoteExpressionType};
use karbeat_utils::audio::Linear;
use smallvec::SmallVec;
use std::{ops::Range, sync::Arc};

use crate::{
    engine::{
        controllers::{ClipTicks, ControllerTracker},
        helper::{FrameGain, LoopBounds, render_audio_waveform},
        stretch_pool::{StretchKey, StretchLease, StretchPool, StretchRate, StretchSource},
    },
    render_state::AudioPluginState,
};
use karbeat_core::{
    core::project::{
        AudioTrack, AudioWaveform, Clip, ClipModulation, ClipTimeUnit, DawSource, EnvelopeCursor,
        GainEnvelope, GeneratorInstance, Note, Pattern, TickScale, audio_waveform::AudioSampleMode,
        equal_power, track::note_transform::PITCH_RANGE,
    },
    shared::{ClipId, GeneratorId, NoteId, PatternId, TrackId},
};

/// Borrowed parts of an audio graph used to decide which sounding notes changed.
#[derive(Clone, Copy)]
pub struct GraphView<'a> {
    pub tracks: &'a [AudioTrack],
    pub clips: &'a hashbrown::HashMap<ClipId, Clip>,
    pub patterns: &'a hashbrown::HashMap<PatternId, Pattern>,
}

impl<'a> GraphView<'a> {
    /// The pattern and note behind a scheduled note ID (see `note_event_id`).
    fn pattern_note(&self, event_id: u64) -> Option<(&'a Pattern, &'a Note)> {
        let pattern_index = u32::try_from(event_id >> 32).ok()?;
        let note_index = u32::try_from(event_id & u64::from(u32::MAX)).ok()?;
        self.patterns
            .values()
            .filter(|pattern| pattern.id.to_u32() == pattern_index)
            .find_map(|pattern| {
                let note = pattern.notes.iter().find(|n| n.id.to_u32() == note_index)?;
                Some((pattern, note))
            })
    }

    /// Clips on `track_id` that play `pattern_id`.
    fn placements(
        &self,
        track_id: TrackId,
        pattern_id: PatternId,
    ) -> impl Iterator<Item = &'a Clip> + 'a {
        let clips = self.clips;
        self.tracks
            .iter()
            .filter(move |track| track.id == track_id)
            .flat_map(|track| track.clips.iter())
            .filter_map(move |clip_id| clips.get(clip_id))
            .filter(move |clip| {
                matches!(
                    clip.source,
                    Some(DawSource::Midi(id)) if id == pattern_id
                )
            })
    }

    /// Whether `pattern_id` sits in the same clips, at the same times, on `track_id` in
    /// both graphs.
    fn same_placement(
        &self,
        other: &GraphView<'_>,
        track_id: TrackId,
        pattern_id: PatternId,
    ) -> bool {
        self.placements(track_id, pattern_id).count()
            == other.placements(track_id, pattern_id).count()
            && self.placements(track_id, pattern_id).all(|clip| {
                other
                    .placements(track_id, pattern_id)
                    .any(|candidate| candidate.id == clip.id && candidate.time == clip.time)
            })
    }
}

/// MIDI events a generator voice has room for before a block has to grow its queue.
const EVENT_CAPACITY: usize = 64;

/// Audio-thread reference to one active generator instance.
pub struct GeneratorVoice {
    pub id: GeneratorId,
    pub track_id: TrackId,
    pub midi_events: SmallVec<[MidiEvent; 4]>,
    pub active: bool,
    pub playing_keys: Vec<u8>,
    /// Notes the plugin is holding: updated only from events it actually received.
    pub playing_notes: SmallVec<[PlayingNote; 8]>,
    /// Whether the generator processed this block's events. Set by the renderer.
    pub delivered: bool,
    /// Whether the generator did not process in the last block. It settles its parameters
    /// when it processes again.
    pub parked: bool,
    /// Frames still owed after the last note/event before the generator can park.
    pub tail_remaining: u32,
    /// Controllers the pattern lanes drive on the generator.
    pub controllers: ControllerTracker,
}

/// What one audio voice plays in a block, decided before anything renders.
struct VoiceBlock<'a> {
    source: &'a [f32],
    source_channels: usize,
    playback_rate: f64,
    pitch_step: f64,
    step: f64,
    source_frames: f64,
    is_looping: bool,
    loop_crossfade: f64,
    frames: usize,
    keeps_pitch: bool,
    pitch_scale: f64,
    preserve_formants: bool,
    /// A pitch curve shapes this clip, so it stays on its stretcher while the curve crosses zero.
    pitch_curve: bool,
}

impl<'a> VoiceBlock<'a> {
    /// `None` when the voice has nothing to play this block.
    fn new(
        waveform: &'a AudioWaveform,
        source_read_index: f64,
        output_offset_samples: usize,
        sample_rate: u32,
        bpm: f32,
        buffer_frames: usize,
        curve_pitch_scale: Option<f64>,
    ) -> Option<Self> {
        let source = waveform.get_playable_buffer()?;
        let source_channels = waveform.channels as usize;
        let playback_rate = waveform.tempo_rate(bpm);
        let pitch_step = waveform.sample_rate as f64 / sample_rate as f64;
        let step = pitch_step * playback_rate;
        let source_frames = (source.len() / source_channels) as f64;
        let is_looping = waveform.is_looping && source_frames > 0.0;
        let loop_crossfade = if is_looping {
            waveform.envelope.loop_crossfade(source_frames as u64) as f64
        } else {
            0.0
        };
        let mut frames = buffer_frames.saturating_sub(output_offset_samples);
        if !is_looping {
            let max_steps = (source_frames - 1.0 - source_read_index) / step;
            frames = if max_steps < 0.0 {
                0
            } else {
                frames.min(max_steps.floor() as usize + 1)
            };
        }
        if frames == 0 {
            return None;
        }
        let (pitch_scale, preserve_formants) = waveform.realtime_pitch().unwrap_or((1.0, false));
        let pitch_scale = pitch_scale * curve_pitch_scale.unwrap_or(1.0);
        Some(Self {
            source,
            source_channels,
            playback_rate,
            pitch_step,
            step,
            source_frames,
            is_looping,
            loop_crossfade,
            frames,
            keeps_pitch: waveform.sample_mode == AudioSampleMode::Stretch,
            pitch_scale,
            preserve_formants,
            pitch_curve: curve_pitch_scale.is_some(),
        })
    }

    /// Stretch mode off its own tempo keeps the pitch, and a realtime pitch shift moves it,
    /// through a realtime stretcher; without one the voice falls back to resampling.
    fn wants_stretch(&self) -> bool {
        (self.keeps_pitch && (self.playback_rate - 1.0).abs() > 1e-9)
            || (self.pitch_scale - 1.0).abs() > 1e-9
            || self.pitch_curve
    }
}

/// Frames of a modulated voice rendered per call, into a scratch block on the stack.
const MODULATED_CHUNK: usize = 256;

/// Renders frames of a clip voice into stereo `output` through `pan`, which gives the balance of
/// the `frame`-th frame, a chunk at a time.
#[allow(
    clippy::too_many_arguments,
    reason = "the real-time render path passes independent preallocated state explicitly"
)]
fn render_panned(
    source: &[f32],
    source_channels: usize,
    output: &mut [f32],
    read_index: &mut f64,
    step: f64,
    is_looping: bool,
    source_frames: f64,
    loop_crossfade: f64,
    level: Linear<f32>,
    mut gain: impl FnMut(u32, f64) -> f32,
    pan: impl Fn(u32) -> f64,
) {
    let mut first_frame = 0_u32;
    for chunk in output.chunks_mut(MODULATED_CHUNK * 2) {
        let mut scratch = [0.0_f32; MODULATED_CHUNK * 2];
        let Some(rendered) = scratch.get_mut(..chunk.len()) else {
            return;
        };
        render_audio_waveform(
            source,
            source_channels,
            rendered,
            2,
            read_index,
            step,
            is_looping,
            source_frames,
            loop_crossfade,
            level,
            |frame: u32, read_pos: f64| gain(first_frame + frame, read_pos),
        );
        // The curve is read at the chunk's ends and ramped between them, so a moving pan costs
        // two curve lookups a chunk and has no steps.
        let frames = (chunk.len() / 2) as u32;
        let (from_left, from_right) = ClipModulation::balance_gains(pan(first_frame));
        let (to_left, to_right) = ClipModulation::balance_gains(pan(first_frame + frames));
        let slope = 1.0 / frames.max(1) as f32;
        for (index, (out, frame)) in chunk
            .chunks_exact_mut(2)
            .zip(rendered.chunks_exact(2))
            .enumerate()
        {
            let t = index as f32 * slope;
            if let ([left, right], [sample_left, sample_right]) = (out, frame) {
                *left += sample_left * (from_left + (to_left - from_left) * t);
                *right += sample_right * (from_right + (to_right - from_right) * t);
            }
        }
        first_frame += frames;
    }
}

/// Renders the block of a looping clip voice, one repeat at a time.
///
/// Each repeat reads the content from the clip's first frame, so the read position is fixed by
/// the repeat alone: the pitch curve applies per repeat, read where the repeat starts, and the
/// voice plays by resampling. Short ramps at both ends of a repeat keep the jump from clicking.
fn render_looping_voice(
    voice: &mut AudioVoice,
    modulation: &ClipModulation,
    sample_rate: u32,
    output: &mut [f32],
    channels: usize,
    bpm: f32,
) {
    let waveform = &*voice.waveform;
    let Some(source) = waveform.get_playable_buffer() else {
        return;
    };
    let source_channels = usize::from(waveform.channels);
    let source_frames = (source.len() / source_channels) as f64;
    if source_frames <= 0.0 {
        return;
    }
    let is_looping = waveform.is_looping;
    let loop_crossfade = if is_looping {
        waveform.envelope.loop_crossfade(source_frames as u64) as f64
    } else {
        0.0
    };
    let bounds = LoopBounds::new(is_looping, source_frames, loop_crossfade);
    let pitch_step = f64::from(waveform.sample_rate) / f64::from(sample_rate);
    let tempo_rate = waveform.tempo_rate(bpm);
    // Where the content starts follows the tempo; how fast a repeat reads does too unless the
    // source keeps its pitch.
    let read_rate = pitch_step
        * if waveform.sample_mode == AudioSampleMode::Stretch {
            1.0
        } else {
            tempo_rate
        }
        * waveform.realtime_pitch().map_or(1.0, |(scale, _)| scale);
    let clip_offset = voice.clip_content_offset;
    let content = voice.content;
    let origin = clip_offset as f64 * pitch_step * tempo_rate;
    let declick_samples = (sample_rate as f32 * 0.002) as u64;
    // From the source's first frame there is nothing cut off to click, so the clip opens at
    // full level.
    let from_source_start = reads_from_source_start(waveform, clip_offset);
    let level = waveform.playback_gain();

    let clip_envelope = voice
        .clip_envelope
        .as_deref()
        .filter(|envelope| envelope.shapes_gain());
    let waveform_envelope = Some(&waveform.envelope).filter(|e| e.shapes_gain());
    let start_elapsed = voice.clip_elapsed_samples;
    let mut gain = ClipGain {
        start_elapsed,
        clip_length: voice.clip_loop_length,
        declick_in: if from_source_start {
            0
        } else {
            declick_samples as u32
        },
        declick_out: declick_samples as u32,
        clip_envelope,
        clip_cursor: clip_envelope
            .map(|envelope| EnvelopeCursor::seek(envelope, content.at(u64::from(start_elapsed))))
            .unwrap_or_default(),
        content,
        waveform_envelope,
        waveform_cursor: EnvelopeCursor::default(),
        waveform_frames: source_frames as u64,
        crossfade: voice.crossfade,
    };

    let buffer_frames = output.len() / channels;
    let block_start = voice.output_offset_samples;
    let clip_left = u64::from(voice.clip_loop_length).saturating_sub(u64::from(start_elapsed));
    let frames = (buffer_frames.saturating_sub(block_start) as u64).min(clip_left) as usize;
    let mut done = 0;
    while done < frames {
        let elapsed = u64::from(start_elapsed) + done as u64;
        // The loop counts content units; the render counts output samples.
        let content_elapsed = content.elapsed(elapsed);
        let phase = modulation.loop_phase(content.offset, content_elapsed);
        let left_in_repeat = (content
            .to_samples(phase.length.saturating_sub(phase.into) as f64)
            .ceil() as u64)
            .max(1);
        let mut run = (frames - done).min(usize::try_from(left_in_repeat).unwrap_or(usize::MAX));
        let run_start = done;
        done += run;

        let timeline_pos = content.offset.saturating_add(content_elapsed);
        let repeat_start = timeline_pos.saturating_sub(phase.into);
        // Only the first repeat opens the clip; later ones follow a repeat that faded out, and
        // ramp in to hide the jump back.
        let ramps_in = !(from_source_start && content_elapsed == phase.into);
        let step = read_rate * modulation.pitch_scale_at(repeat_start);
        let into_samples = content.to_samples(phase.into as f64);
        let unwrapped = origin + into_samples * step;
        if !is_looping {
            // A source that ends inside the repeat is silent for the rest of it.
            let max_steps = (source_frames - 1.0 - unwrapped) / step;
            if max_steps < 0.0 {
                continue;
            }
            run = run.min(max_steps.floor() as usize + 1);
        }
        let mut read_index = bounds.read_pos(0.0, unwrapped);

        let length_samples = content.to_samples(phase.length as f64).round() as u64;
        let ramp = declick_samples.min(length_samples / 4).max(1);
        let (into, length) = (into_samples.round() as u64, length_samples);
        let repeat_gain = move |frame: u32| {
            let at = into + u64::from(frame);
            let to_end = length.saturating_sub(at);
            let edge = if ramps_in { at.min(to_end) } else { to_end };
            (edge as f32 / ramp as f32).min(1.0)
        };
        let first = run_start as u32;
        let at = (block_start + run_start) * channels;
        let Some(target) = output.get_mut(at..at + run * channels) else {
            break;
        };
        if channels == 2 && modulation.has_pan() {
            render_panned(
                source,
                source_channels,
                target,
                &mut read_index,
                step,
                is_looping,
                source_frames,
                loop_crossfade,
                level,
                |frame, read_pos| gain.at(first + frame, read_pos) * repeat_gain(frame),
                |frame| modulation.pan_at(content.at(elapsed.saturating_add(u64::from(frame)))),
            );
        } else {
            render_audio_waveform(
                source,
                source_channels,
                target,
                channels,
                &mut read_index,
                step,
                is_looping,
                source_frames,
                loop_crossfade,
                level,
                |frame: u32, read_pos: f64| gain.at(first + frame, read_pos) * repeat_gain(frame),
            );
        }
    }
    voice.clip_elapsed_samples += frames as u32;
    voice.output_offset_samples = 0;
}

/// Renders one track's audio voices into `output`. Stretching voices play through the
/// stretchers leased to them by [`VoiceState::lease_stretchers`]. Returns whether any voice
/// played.
pub(super) fn render_oneshot_voices(
    voices: &mut [AudioVoice],
    sample_rate: u32,
    output: &mut [f32],
    channels: usize,
    bpm: f32,
) -> bool {
    let mut did_render = false;
    let buffer_frames = output.len() / channels;
    let declick_samples = (sample_rate as f32 * 0.002) as u32;

    for voice in voices.iter_mut() {
        did_render = true;
        // The graph keeps its own reference, so this never drops the last one here.
        let modulation = voice.modulation.clone();
        let modulation = modulation.as_deref();
        if let Some(looping) = modulation.filter(|modulation| modulation.loops()) {
            render_looping_voice(voice, looping, sample_rate, output, channels, bpm);
            continue;
        }
        let waveform = &*voice.waveform;
        let source_start = voice.source_read_index;
        let content = voice.content;
        let elapsed = u64::from(voice.clip_elapsed_samples);
        let Some(block) = VoiceBlock::new(
            waveform,
            voice.source_read_index,
            voice.output_offset_samples,
            sample_rate,
            bpm,
            buffer_frames,
            modulation
                .filter(|modulation| modulation.has_pitch())
                .map(|modulation| modulation.pitch_scale_at(content.at(elapsed))),
        ) else {
            continue;
        };
        let VoiceBlock {
            source,
            source_channels,
            step,
            source_frames,
            is_looping,
            loop_crossfade,
            frames: frames_to_process,
            ..
        } = block;

        let clip_envelope = voice
            .clip_envelope
            .as_deref()
            .filter(|envelope| envelope.shapes_gain());
        let waveform_envelope = Some(&waveform.envelope).filter(|e| e.shapes_gain());
        let pan = modulation.filter(|modulation| modulation.has_pan());
        let mut gain = ClipGain {
            start_elapsed: voice.clip_elapsed_samples,
            clip_length: voice.clip_loop_length,
            declick_in: if reads_from_source_start(waveform, voice.clip_content_offset) {
                0
            } else {
                declick_samples
            },
            declick_out: declick_samples,
            clip_envelope,
            clip_cursor: clip_envelope
                .map(|envelope| EnvelopeCursor::seek(envelope, content.at(elapsed)))
                .unwrap_or_default(),
            content,
            waveform_envelope,
            waveform_cursor: waveform_envelope
                .map(|envelope| EnvelopeCursor::seek(envelope, voice.source_read_index as u64))
                .unwrap_or_default(),
            waveform_frames: source_frames as u64,
            crossfade: voice.crossfade,
        };

        let start = voice.output_offset_samples * channels;
        let end = start + frames_to_process * channels;
        let level = waveform.playback_gain();
        let bounds = LoopBounds::new(is_looping, source_frames, loop_crossfade);
        let stretched = match voice.stretch.as_mut() {
            Some(lease) if block.wants_stretch() => {
                lease.render(
                    source_start,
                    StretchRate {
                        step,
                        feed_step: if block.keeps_pitch {
                            block.pitch_step
                        } else {
                            step
                        },
                        pitch_scale: block.pitch_scale,
                        preserve_formants: block.preserve_formants,
                    },
                    &StretchSource {
                        buffer: source,
                        channels: source_channels,
                        bounds,
                        frames: source_frames,
                        is_looping,
                    },
                    frames_to_process,
                    |index, frame| {
                        let read_pos = bounds.read_pos(source_start, index as f64 * step);
                        let frame_gain = gain.at(index as u32, read_pos) * level;
                        let at = start + index * channels;
                        let (left_gain, right_gain) = pan.map_or((1.0, 1.0), |modulation| {
                            ClipModulation::balance_gains(
                                modulation.pan_at(content.at(elapsed.saturating_add(index as u64))),
                            )
                        });
                        match output.get_mut(at..at + channels) {
                            Some([left, right, ..]) => {
                                *left += frame[0] * frame_gain * left_gain;
                                *right += frame[1] * frame_gain * right_gain;
                            }
                            Some([mono]) => *mono += frame[0] * frame_gain,
                            _ => {}
                        }
                    },
                );
                true
            }
            _ => false,
        };
        if stretched {
            voice.source_read_index =
                bounds.read_pos(voice.source_read_index, frames_to_process as f64 * step);
        } else if let (Some(modulation), 2) = (pan, channels) {
            render_panned(
                source,
                source_channels,
                &mut output[start..end],
                &mut voice.source_read_index,
                step,
                is_looping,
                source_frames,
                loop_crossfade,
                level,
                |frame, read_pos| gain.at(frame, read_pos),
                |frame| modulation.pan_at(content.at(elapsed.saturating_add(u64::from(frame)))),
            );
        } else {
            render_audio_waveform(
                source,
                source_channels,
                &mut output[start..end],
                channels,
                &mut voice.source_read_index,
                step,
                is_looping,
                source_frames,
                loop_crossfade,
                level,
                gain,
            );
        }
        voice.clip_elapsed_samples += frames_to_process as u32;
        voice.output_offset_samples = 0;
    }

    did_render
}

#[cfg(test)]
mod midi_tests {
    use super::{GeneratorVoice, PlayingNote, VoiceState};
    use crate::engine::schedule::clip_span_samples;
    use crate::engine::transport::first_tick_at;
    use karbeat_core::shared::{NoteId, PatternId};
    use karbeat_core::{
        core::project::{ClipTimeUnit, Note, Pattern, TickScale},
        shared::{GeneratorId, TrackId},
    };
    use karbeat_plugin_api::types::{MidiEvent, MidiMessage, NoteExpressionType};
    use smallvec::SmallVec;

    #[test]
    fn tracks_overlapping_notes_by_identity() {
        let mut notes = SmallVec::<[PlayingNote; 8]>::new();
        for note_id in [10, 11] {
            VoiceState::update_playing_notes(
                &mut notes,
                &MidiMessage::NoteOn {
                    note_id: Some(note_id),
                    channel: 2,
                    key: 60,
                    velocity: 100,
                },
            );
        }

        VoiceState::update_playing_notes(
            &mut notes,
            &MidiMessage::NoteExpression {
                note_id: 11,
                expression: NoteExpressionType::Pressure,
                value: 0.8,
            },
        );
        VoiceState::update_playing_notes(
            &mut notes,
            &MidiMessage::NoteOff {
                note_id: Some(10),
                channel: 2,
                key: 60,
            },
        );

        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].note_id, Some(11));
    }

    #[test]
    fn pattern_notes_carry_pan_and_pitch_as_expressions() {
        let note = Note {
            id: NoteId::from(1),
            start_tick: 0,
            duration: 960,
            key: 60,
            velocity: 100,
            probability: 1.0,
            micro_offset: 0,
            mute: false,
            pan: -1.0,
            pitch: 1.0,
        };
        let mut events = SmallVec::new();
        VoiceState::schedule_pattern_notes(
            &mut events,
            PatternId::from(1),
            &[note],
            TickScale::new(120.0, 48_000),
            0..first_tick_at(TickScale::new(120.0, 48_000), 64),
            0,
            64,
        );

        let expressions: Vec<_> = events
            .iter()
            .filter_map(|event| match event.data {
                MidiMessage::NoteExpression {
                    expression, value, ..
                } => Some((expression, value)),
                _ => None,
            })
            .collect();
        assert!(matches!(events[0].data, MidiMessage::NoteOn { .. }));
        assert_eq!(
            expressions,
            [
                (NoteExpressionType::Pan, 0.0),
                (NoteExpressionType::Tuning, 0.75)
            ]
        );
    }

    #[test]
    fn note_off_on_another_key_keeps_the_held_key_tracked() {
        let mut notes = SmallVec::<[PlayingNote; 8]>::new();
        VoiceState::update_playing_notes(
            &mut notes,
            &MidiMessage::NoteOn {
                note_id: Some(7),
                channel: 0,
                key: 60,
                velocity: 100,
            },
        );
        VoiceState::update_playing_notes(
            &mut notes,
            &MidiMessage::NoteOff {
                note_id: Some(7),
                channel: 0,
                key: 64,
            },
        );
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].key, 60);
    }

    #[test]
    fn undelivered_blocks_keep_one_release_per_held_note() {
        let mut voice = GeneratorVoice::new(GeneratorId::from(1), TrackId::from(1), true);
        voice.midi_events.push(MidiEvent {
            sample_offset: 5,
            data: MidiMessage::NoteOn {
                note_id: Some(1),
                channel: 0,
                key: 60,
                velocity: 100,
            },
        });
        voice.delivered = true;
        voice.finish_block();
        assert_eq!(voice.playing_notes.len(), 1);

        // Stopped twice while the generator is not rendering, plus a stray note-on.
        voice.release_all();
        voice.release_all();
        voice.midi_events.push(MidiEvent {
            sample_offset: 9,
            data: MidiMessage::NoteOn {
                note_id: Some(2),
                channel: 0,
                key: 62,
                velocity: 100,
            },
        });
        voice.finish_block();
        voice.finish_block();
        assert_eq!(voice.midi_events.len(), 1);
        assert!(matches!(
            voice.midi_events[0].data,
            MidiMessage::NoteOff { key: 60, .. }
        ));
        assert_eq!(voice.playing_notes.len(), 1);

        voice.delivered = true;
        voice.finish_block();
        assert!(voice.playing_notes.is_empty());
        assert!(voice.midi_events.is_empty());
    }

    #[test]
    fn scheduled_identity_includes_pattern() {
        let note_id = NoteId::from(4);

        assert_ne!(
            VoiceState::note_event_id(PatternId::from(1), note_id),
            VoiceState::note_event_id(PatternId::from(2), note_id)
        );
    }

    /// Tempos whose samples per beat are fractional as well as whole.
    const TEMPOS: [f32; 5] = [97.0, 120.0, 128.5, 130.0, 173.0];
    const SAMPLE_RATES: [u32; 2] = [44_100, 48_000];

    fn note(start_tick: u64, duration: u64) -> Note {
        Note {
            id: NoteId::from(1),
            start_tick,
            duration,
            key: 60,
            velocity: 100,
            probability: 1.0,
            micro_offset: 0,
            mute: false,
            pan: 0.0,
            pitch: 0.0,
        }
    }

    fn pattern(notes: Vec<Note>) -> Pattern {
        Pattern {
            id: PatternId::from(1),
            length_ticks: 7_680,
            notes,
            ..Pattern::default()
        }
    }

    /// Absolute sample positions of the note-ons and note-offs scheduled in `start..end`.
    fn scheduled(
        pattern: &Pattern,
        time: &ClipTimeUnit,
        scale: TickScale,
        start: u32,
        end: u32,
    ) -> (Vec<u32>, Vec<u32>) {
        let mut events = SmallVec::new();
        let ticks = first_tick_at(scale, start)..first_tick_at(scale, end);
        VoiceState::schedule_midi_events(&mut events, pattern, time, scale, ticks, start, end);
        let at = |event: &MidiEvent| start + event.sample_offset as u32;
        let ons = events
            .iter()
            .filter(|event| matches!(event.data, MidiMessage::NoteOn { .. }))
            .map(at)
            .collect();
        let offs = events
            .iter()
            .filter(|event| matches!(event.data, MidiMessage::NoteOff { .. }))
            .map(at)
            .collect();
        (ons, offs)
    }

    #[test]
    fn cut_clip_plays_the_note_on_its_cut_point() {
        for bpm in TEMPOS {
            for sample_rate in SAMPLE_RATES {
                let scale = TickScale::new(bpm, sample_rate);
                for cut in [1, 240, 959, 961, 3_841] {
                    let pattern = pattern(vec![note(cut, 480)]);
                    let time = ClipTimeUnit::Ticks {
                        start_time: 7_777,
                        loop_length: 1_920,
                        offset_start: cut as u32,
                    };
                    let (clip_start, _, _) = clip_span_samples(&time, scale);
                    let (ons, _) =
                        scheduled(&pattern, &time, scale, clip_start - 128, clip_start + 128);
                    assert_eq!(
                        ons,
                        vec![clip_start],
                        "{bpm} BPM @ {sample_rate} Hz, cut {cut}"
                    );
                }
            }
        }
    }

    #[test]
    fn note_held_across_the_cut_plays_from_the_clip_start() {
        for bpm in TEMPOS {
            for sample_rate in SAMPLE_RATES {
                let scale = TickScale::new(bpm, sample_rate);
                let pattern = pattern(vec![note(0, 1_920)]);
                let time = ClipTimeUnit::Ticks {
                    start_time: 3_000,
                    loop_length: 3_840,
                    offset_start: 960,
                };
                let (clip_start, _, _) = clip_span_samples(&time, scale);
                let note_off = scale.to_samples(3_000 + 960) as u32;
                let (ons, offs) = scheduled(&pattern, &time, scale, clip_start, note_off + 1);
                assert_eq!(ons, vec![clip_start], "{bpm} BPM @ {sample_rate} Hz");
                assert_eq!(offs, vec![note_off], "{bpm} BPM @ {sample_rate} Hz");
            }
        }
    }

    #[test]
    fn notes_ending_at_the_cut_stay_in_the_left_clip() {
        let scale = TickScale::new(130.0, 48_000);
        let pattern = pattern(vec![note(0, 960)]);
        let time = ClipTimeUnit::Ticks {
            start_time: 960,
            loop_length: 960,
            offset_start: 960,
        };
        assert_eq!(
            scheduled(&pattern, &time, scale, 0, u32::MAX),
            (vec![], vec![])
        );
    }

    #[test]
    fn split_clips_tile_without_a_gap() {
        for bpm in TEMPOS {
            for sample_rate in SAMPLE_RATES {
                let scale = TickScale::new(bpm, sample_rate);
                for cut in [1_001, 1_919, 2_881] {
                    let left = ClipTimeUnit::Ticks {
                        start_time: 1_000,
                        loop_length: cut - 1_000,
                        offset_start: 0,
                    };
                    let right = ClipTimeUnit::Ticks {
                        start_time: cut,
                        loop_length: 3_000 - (cut - 1_000),
                        offset_start: cut - 1_000,
                    };
                    let (left_start, left_length, _) = clip_span_samples(&left, scale);
                    let (right_start, _, _) = clip_span_samples(&right, scale);
                    assert_eq!(left_start + left_length, right_start);
                }
            }
        }
    }

    #[test]
    fn pattern_mode_notes_use_the_shared_scale() {
        let scale = TickScale::new(128.5, 44_100);
        let mut events = SmallVec::new();
        VoiceState::schedule_pattern_notes(
            &mut events,
            PatternId::from(1),
            &[note(1_000_003, 480)],
            scale,
            0..first_tick_at(scale, u32::MAX),
            0,
            u32::MAX,
        );
        let positions: Vec<_> = events
            .iter()
            .map(|event| event.sample_offset as u64)
            .collect();
        assert_eq!(
            positions,
            vec![scale.to_samples(1_000_003), scale.to_samples(1_000_483)]
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayingNote {
    pub note_id: Option<u64>,
    pub channel: u8,
    pub key: u8,
}

impl GeneratorVoice {
    pub fn new(id: GeneratorId, track_id: TrackId, active: bool) -> Self {
        Self {
            id,
            track_id,
            // Controller lanes send several events a block, so make room for them once.
            midi_events: SmallVec::with_capacity(EVENT_CAPACITY),
            active,
            playing_keys: Vec::new(),
            playing_notes: SmallVec::new(),
            delivered: false,
            parked: true,
            tail_remaining: 0,
            controllers: ControllerTracker::default(),
        }
    }

    pub fn track_midi_event(&mut self, message: &MidiMessage) {
        VoiceState::update_playing_notes(&mut self.playing_notes, message);
        VoiceState::update_playing_keys(&mut self.playing_keys, message);
    }

    fn note_off(note: PlayingNote) -> MidiEvent {
        MidiEvent {
            sample_offset: 0,
            data: MidiMessage::NoteOff {
                note_id: note.note_id,
                channel: note.channel,
                key: note.key,
            },
        }
    }

    fn is_release_of(event: &MidiEvent, note: PlayingNote) -> bool {
        matches!(
            event.data,
            MidiMessage::NoteOff { note_id, channel, key }
                if note_id == note.note_id && channel == note.channel && key == note.key
        )
    }

    /// Queues a note-off for a held note at the start of the next block, unless one is
    /// already queued. Tracking changes only once the plugin receives it.
    pub fn queue_release(&mut self, note: PlayingNote) {
        if !self
            .midi_events
            .iter()
            .any(|event| Self::is_release_of(event, note))
        {
            self.midi_events.push(Self::note_off(note));
        }
    }

    /// Queues note-offs for every note the plugin is holding, then returns the controllers its
    /// lanes drive to neutral, which lifts the pedal.
    pub fn release_all(&mut self) {
        for index in 0..self.playing_notes.len() {
            self.queue_release(self.playing_notes[index]);
        }
        self.controllers.release(&mut self.midi_events);
    }

    /// Settles this block's events once rendering is done.
    ///
    /// When the generator ran, tracking follows what it received and the queue empties.
    /// When it did not run (its track was muted, soloed out, or skipped), note-ons are
    /// dropped but note-offs for held notes stay queued for the next block it runs, so a
    /// release is never lost. The queue stays bounded by the held notes.
    pub fn finish_block(&mut self) {
        if self.delivered {
            for event in &self.midi_events {
                VoiceState::update_playing_notes(&mut self.playing_notes, &event.data);
                VoiceState::update_playing_keys(&mut self.playing_keys, &event.data);
            }
            self.midi_events.clear();
        } else {
            // One pending note-off per held note that had a release queued.
            let pending: SmallVec<[PlayingNote; 8]> = self
                .playing_notes
                .iter()
                .copied()
                .filter(|note| {
                    self.midi_events
                        .iter()
                        .any(|event| Self::is_release_of(event, *note))
                })
                .collect();
            self.midi_events.clear();
            self.midi_events
                .extend(pending.into_iter().map(Self::note_off));
        }
        self.controllers.finish_block(self.delivered);
        self.parked = !self.delivered;
        self.delivered = false;
    }
}

impl VoiceState {
    pub fn update_playing_notes(
        playing_notes: &mut SmallVec<[PlayingNote; 8]>,
        message: &MidiMessage,
    ) {
        match message {
            MidiMessage::NoteOn {
                note_id,
                channel,
                key,
                velocity,
            } if *velocity > 0 => {
                let note = PlayingNote {
                    note_id: *note_id,
                    channel: *channel,
                    key: *key,
                };
                if !playing_notes.contains(&note) {
                    playing_notes.push(note);
                }
            }
            MidiMessage::NoteOn {
                note_id,
                channel,
                key,
                ..
            }
            | MidiMessage::NoteOff {
                note_id,
                channel,
                key,
            } => playing_notes.retain(|note| {
                // A note-off only ends the note it names on the key it holds. An
                // off for the same ID on another key (a note moved while sounding)
                // leaves the held key tracked, so cleanup can still release it.
                let same_key = note.channel == *channel && note.key == *key;
                match note_id {
                    Some(note_id) => note.note_id != Some(*note_id) || !same_key,
                    None => !same_key,
                }
            }),
            MidiMessage::ControlChange {
                channel,
                controller,
                ..
            } if matches!(*controller, 120 | 123..=127) => {
                playing_notes.retain(|note| note.channel != *channel);
            }
            MidiMessage::ControlChange { .. }
            | MidiMessage::PitchBend { .. }
            | MidiMessage::NoteExpression { .. } => {}
        }
    }
}

/// Scheduled audio clip playback state.
///
/// Voices are built and cleared within one block while the render graph keeps its own references,
/// so a voice never drops the last reference to a waveform or envelope on the audio thread.
pub struct AudioVoice {
    pub track_id: TrackId,
    /// Clip being played; with the track, it identifies the voice across blocks.
    pub clip_id: ClipId,
    /// Waveform being played; keeps its sample buffer alive.
    pub waveform: Arc<AudioWaveform>,
    /// Envelope of the clip, stacked on top of the waveform envelope.
    pub clip_envelope: Option<Arc<GainEnvelope>>,
    /// Pan and pitch curves and loop of the clip.
    pub modulation: Option<Arc<ClipModulation>>,
    /// Frame offset at which rendering starts in the current block.
    pub output_offset_samples: usize,
    /// Fractional source frame position.
    pub source_read_index: f64,
    pub clip_elapsed_samples: u32,
    pub clip_loop_length: u32,
    /// Clip content position of the clip's first frame (its source offset, project samples
    /// at the playing tempo).
    pub clip_content_offset: u64,
    /// The clip's content units, which its envelope and modulation count in.
    pub content: ContentClock,
    /// Equal-power crossfades with overlapping neighbour clips.
    pub crossfade: NeighbourCrossfade,
    /// Stretcher leased for this block, when the voice stretches.
    pub stretch: Option<StretchLease>,
    /// How the voice found its position, for the next block's voice of the clip.
    pub origin: PhaseOrigin,
}

/// Maps a clip voice's output samples onto the clip's content units, the unit its envelope and
/// modulation count in: samples, or subticks for audio that follows the tempo.
///
/// Subtick content is converted at the playing tempo of the block, so under tempo automation
/// the envelope and the curves stay on the beats the content plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContentClock {
    /// Content position of the clip's first frame.
    pub offset: u64,
    /// Content length of the clip.
    pub length: u64,
    /// Content units per output sample; `None` when the content counts samples.
    per_sample: Option<f64>,
}

impl ContentClock {
    /// Whether the content counts subticks, following the tempo, rather than samples.
    pub fn follows_tempo(&self) -> bool {
        self.per_sample.is_some()
    }

    /// Content counted in output samples.
    pub fn samples(offset: u64, length: u64) -> Self {
        Self {
            offset,
            length,
            per_sample: None,
        }
    }

    /// The content clock of a clip timed by `time`, whose span at `scale` starts
    /// `offset_samples` into its content and lasts `length_samples`.
    pub fn for_clip(
        time: &ClipTimeUnit,
        scale: TickScale,
        offset_samples: u32,
        length_samples: u32,
    ) -> Self {
        match *time {
            ClipTimeUnit::TempoAudio {
                loop_length,
                offset_start,
                ..
            } => {
                let per_sample = scale.subticks_per_sample();
                if per_sample.is_finite() && per_sample > 0.0 {
                    return Self {
                        offset: offset_start,
                        length: loop_length,
                        per_sample: Some(per_sample),
                    };
                }
                Self::samples(u64::from(offset_samples), u64::from(length_samples))
            }
            _ => Self::samples(u64::from(offset_samples), u64::from(length_samples)),
        }
    }

    /// Content units covered by the first `elapsed` output samples of the clip.
    #[inline(always)]
    pub fn elapsed(self, elapsed: u64) -> u64 {
        match self.per_sample {
            None => elapsed,
            Some(per_sample) => (elapsed as f64 * per_sample).round() as u64,
        }
    }

    /// Content position `elapsed` output samples into the clip.
    #[inline(always)]
    pub fn at(self, elapsed: u64) -> u64 {
        self.offset.saturating_add(self.elapsed(elapsed))
    }

    /// Output samples covering `units` content units.
    #[inline(always)]
    pub fn to_samples(self, units: f64) -> f64 {
        match self.per_sample {
            None => units,
            Some(per_sample) => units / per_sample,
        }
    }
}

/// Equal-power crossfades of an audio clip with the clips overlapping its edges on its track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NeighbourCrossfade {
    /// Fade-in length from the clip start, in project samples.
    pub fade_in: u32,
    /// Clip-relative sample where the fade-out toward the next clip starts.
    pub fade_out_start: u32,
    /// Fade-out length. The clip is silent after the fade-out while the next clip plays.
    pub fade_out: u32,
}

/// Timeline span of a clip in project samples, with its crossfade length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipSpan {
    /// Timeline start.
    pub start: u32,
    /// Timeline length.
    pub length: u32,
    /// Crossfade length set on the clip envelope.
    pub crossfade: u32,
}

impl ClipSpan {
    fn end(self) -> u32 {
        self.start.saturating_add(self.length)
    }
}

impl NeighbourCrossfade {
    /// Crossfade length where `later` starts inside `earlier`: the overlap, capped by the larger
    /// of the two clips' crossfade lengths. Zero when they do not overlap.
    pub fn boundary(earlier: ClipSpan, later: ClipSpan) -> u32 {
        if later.start < earlier.start || later.start >= earlier.end() {
            return 0;
        }
        let overlap = earlier.end().min(later.end()) - later.start;
        overlap.min(earlier.crossfade.max(later.crossfade))
    }

    /// Crossfades of `clip` with the clips just before and after it in track order.
    pub fn for_clip(clip: ClipSpan, previous: Option<ClipSpan>, next: Option<ClipSpan>) -> Self {
        let fade_in = previous.map_or(0, |previous| Self::boundary(previous, clip));
        let (fade_out_start, fade_out) = next.map_or((0, 0), |next| {
            (
                next.start.saturating_sub(clip.start),
                Self::boundary(clip, next),
            )
        });
        Self {
            fade_in,
            fade_out_start,
            fade_out,
        }
    }

    /// Whether the clip plays without neighbour crossfades.
    #[inline]
    pub fn is_none(&self) -> bool {
        self.fade_in == 0 && self.fade_out == 0
    }

    /// Whether the clip is silent from `elapsed` samples on: past its fade-out.
    #[inline]
    pub fn is_silent_from(&self, elapsed: u32) -> bool {
        self.fade_out > 0 && elapsed >= self.fade_out_start.saturating_add(self.fade_out)
    }

    /// Crossfade gain `elapsed` samples into the clip.
    #[inline]
    pub fn gain(&self, elapsed: u32) -> f32 {
        let mut gain = 1.0;
        if elapsed < self.fade_in {
            gain *= equal_power(elapsed as f32 / self.fade_in as f32).1;
        }
        if self.fade_out > 0 && elapsed >= self.fade_out_start {
            let into = elapsed - self.fade_out_start;
            gain *= if into < self.fade_out {
                equal_power(into as f32 / self.fade_out as f32).0
            } else {
                0.0
            };
        }
        gain
    }
}

/// Gain of one clip voice for each rendered frame: the anti-click ramp, the clip envelope, the
/// waveform envelope, and the neighbour crossfade multiplied together.
struct ClipGain<'a> {
    start_elapsed: u32,
    clip_length: u32,
    /// Anti-click ramp at the clip start; 0 when the clip opens on the source's first frame.
    declick_in: u32,
    /// Anti-click ramp at the clip end.
    declick_out: u32,
    clip_envelope: Option<&'a GainEnvelope>,
    clip_cursor: EnvelopeCursor,
    /// The clip's content units, which the clip envelope counts in.
    content: ContentClock,
    waveform_envelope: Option<&'a GainEnvelope>,
    waveform_cursor: EnvelopeCursor,
    waveform_frames: u64,
    crossfade: NeighbourCrossfade,
}

impl FrameGain for ClipGain<'_> {
    #[inline(always)]
    fn at(&mut self, frame: u32, read_pos: f64) -> f32 {
        let elapsed = self.start_elapsed + frame;
        let mut gain = self.declick(elapsed);
        if let Some(envelope) = self.clip_envelope {
            let elapsed = self.content.elapsed(u64::from(elapsed));
            gain *= envelope.fade_gain(elapsed, self.content.length)
                * envelope.point_gain(
                    self.content.offset.saturating_add(elapsed),
                    &mut self.clip_cursor,
                );
        }
        if let Some(envelope) = self.waveform_envelope {
            let pos = read_pos as u64;
            gain *= envelope.fade_gain(pos, self.waveform_frames)
                * envelope.point_gain(pos, &mut self.waveform_cursor);
        }
        if !self.crossfade.is_none() {
            gain *= self.crossfade.gain(elapsed);
        }
        gain
    }

    /// Without envelopes or a crossfade only the anti-click ramps at the clip edges shape the
    /// gain, so everything between them is unity.
    #[inline(always)]
    fn unity_run(&self, frame: u32) -> u32 {
        if self.clip_envelope.is_some()
            || self.waveform_envelope.is_some()
            || !self.crossfade.is_none()
        {
            return 0;
        }
        if self.declick_out == 0 {
            return if self.start_elapsed.saturating_add(frame) < self.declick_in {
                0
            } else {
                u32::MAX
            };
        }
        let elapsed = self.start_elapsed.saturating_add(frame);
        // Mirrors `declick`: unity from the end of the fade-in until the fade-out starts.
        let fade_out_start = self.clip_length.saturating_sub(self.declick_out);
        if elapsed < self.declick_in || elapsed > fade_out_start {
            return 0;
        }
        fade_out_start - elapsed + 1
    }
}

impl ClipGain<'_> {
    /// Anti-click gain at `elapsed` clip frames: ramps up over `declick_in` and down over the
    /// last `declick_out` frames of the clip.
    #[inline(always)]
    fn declick(&self, elapsed: u32) -> f32 {
        if elapsed < self.declick_in {
            elapsed as f32 / self.declick_in as f32
        } else if self.declick_out > 0
            && elapsed.saturating_add(self.declick_out) > self.clip_length
        {
            self.clip_length.saturating_sub(elapsed) as f32 / self.declick_out as f32
        } else {
            1.0
        }
    }
}

/// Whether a clip whose content starts `content_offset` project samples into the source reads
/// from the source's first frame. Its first frame is then the recording's own start, which an
/// anti-click ramp would only silence.
fn reads_from_source_start(waveform: &AudioWaveform, content_offset: u64) -> bool {
    content_offset == 0 && waveform.trim_start == 0
}

/// Playback state for a browser or other temporary preview.
pub struct PreviewVoice {
    pub waveform: AudioWaveform,
    pub current_frame: f64,
    pub is_finished: bool,
    pub volume: Linear<f32>,
    pub rendered_frames: u64,
    pub max_rendered_frames: Option<u64>,
}

impl PreviewVoice {
    pub fn new(waveform: AudioWaveform, volume: Linear<f32>) -> Self {
        Self {
            waveform,
            current_frame: 0.0,
            is_finished: false,
            volume,
            rendered_frames: 0,
            max_rendered_frames: None,
        }
    }

    pub fn with_frame_limit(waveform: AudioWaveform, volume: Linear<f32>, max_frames: u64) -> Self {
        Self {
            max_rendered_frames: Some(max_frames),
            ..Self::new(waveform, volume)
        }
    }
}

pub(super) struct VoiceState {
    pub active_generators: Vec<GeneratorVoice>,
    pub active_oneshots: Vec<AudioVoice>,
    pub preview_voices: Vec<PreviewVoice>,
    /// Realtime stretchers for Stretch-mode clips; prepared with the engine sample rate.
    pub stretch_pool: StretchPool,
    /// Where each clip voice of the last block stood when it ended.
    clip_phases: Vec<ClipPhase>,
}

/// Clip voices whose phase is remembered across blocks; more resume from the timeline.
const CLIP_PHASES: usize = 64;

/// Where a clip voice stood at the end of a block, so the next block can carry on from it.
///
/// A voice is rebuilt every block from the playhead, which counts samples at the playing tempo.
/// While the tempo holds that gives back exactly where it left off. When the tempo changes,
/// the playhead is converted to the new tempo with rounding, and audio at its own speed lands
/// elsewhere in its content altogether: re-deriving the position would jump the read
/// position, and restart a stretcher, every block a tempo lane moves. Carrying on from the
/// phase keeps the audio continuous.
#[derive(Clone, Copy, Debug)]
struct ClipPhase {
    track_id: TrackId,
    clip_id: ClipId,
    /// What the voice played, and at which tempo.
    origin: PhaseOrigin,
    /// Read position of the next frame.
    next_read: f64,
    /// Clip-elapsed samples of the next frame.
    next_elapsed: u32,
}

/// How a clip voice found its position this block, kept so the next block can tell whether
/// it carries on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseOrigin {
    /// Identity of the waveform played.
    source: usize,
    bpm_bits: u32,
    /// Timeline content position the next block starts on, when nothing moves.
    next_content: u64,
    /// Clip-elapsed samples when the block's rendering began.
    elapsed_start: u32,
    /// Whether the voice carries on from an earlier block rather than its timeline position,
    /// which a tempo change has left behind.
    carried: bool,
}

impl ClipPhase {
    /// Whether a voice of the same clip, at `origin` this block, carries on from this phase:
    /// the block follows on from the last, the clip plays the same waveform, and either the
    /// tempo changed or the voice already carries on and nothing moved its timeline position.
    /// While the tempo holds and nothing carries, the timeline position is used, unchanged.
    fn carries_into(&self, origin: &PhaseOrigin, timeline_content: u64) -> bool {
        self.origin.source == origin.source
            && (self.origin.bpm_bits != origin.bpm_bits
                || (self.origin.carried && self.origin.next_content == timeline_content))
    }
}

impl VoiceState {
    /// Releases sounding pattern notes whose source changed when the track graph is
    /// replaced, so edits during playback never leave notes hanging.
    ///
    /// A note is released when it was deleted, moved, resized, or transposed, or, in song
    /// mode (`clips_matter`), when the clips placing its pattern on the voice's track were
    /// moved, resized, or removed. Each note-off uses the key and channel actually held,
    /// not the edited note's. Unchanged notes, and notes that are not from a pattern (live
    /// input), keep sounding.
    pub fn release_changed_notes(
        &mut self,
        old: GraphView<'_>,
        new: GraphView<'_>,
        clips_matter: bool,
    ) {
        for voice in &mut self.active_generators {
            for index in 0..voice.playing_notes.len() {
                let playing = voice.playing_notes[index];
                let Some(event_id) = playing.note_id else {
                    continue;
                };
                let Some((pattern, before)) = old.pattern_note(event_id) else {
                    continue;
                };
                let note_unchanged = new.pattern_note(event_id).is_some_and(|(_, after)| {
                    after.start_tick == before.start_tick
                        && after.duration == before.duration
                        && after.key == before.key
                });
                let placement_unchanged =
                    !clips_matter || old.same_placement(&new, voice.track_id, pattern.id);
                if !note_unchanged || !placement_unchanged {
                    voice.queue_release(playing);
                }
            }
        }
    }

    pub fn new() -> Self {
        Self {
            active_generators: Vec::with_capacity(32),
            active_oneshots: Vec::with_capacity(16),
            preview_voices: Vec::with_capacity(4),
            stretch_pool: StretchPool::empty(),
            clip_phases: Vec::with_capacity(CLIP_PHASES),
        }
    }

    pub fn for_export() -> Self {
        Self {
            active_generators: Vec::with_capacity(64),
            active_oneshots: Vec::with_capacity(32),
            preview_voices: Vec::with_capacity(4),
            stretch_pool: StretchPool::empty(),
            clip_phases: Vec::with_capacity(CLIP_PHASES),
        }
    }

    pub fn update_playing_keys(playing_keys: &mut Vec<u8>, message: &MidiMessage) {
        match message {
            MidiMessage::NoteOn { key, velocity, .. } => {
                if *velocity > 0 {
                    if !playing_keys.contains(key) {
                        playing_keys.push(*key);
                    }
                } else {
                    playing_keys.retain(|playing_key| playing_key != key);
                }
            }
            MidiMessage::NoteOff { key, .. } => {
                playing_keys.retain(|playing_key| playing_key != key);
            }
            MidiMessage::ControlChange { controller, .. }
                if matches!(*controller, 120 | 123..=127) =>
            {
                playing_keys.clear();
            }
            MidiMessage::ControlChange { .. }
            | MidiMessage::PitchBend { .. }
            | MidiMessage::NoteExpression { .. } => {}
        }
    }

    pub fn queue_generator_event(
        &mut self,
        plugin_state: &AudioPluginState,
        generator_id: GeneratorId,
        event: MidiEvent,
    ) -> bool {
        let Some(generator) = plugin_state.get_generator(generator_id) else {
            return false;
        };
        let voice_index = self
            .active_generators
            .iter()
            .position(|voice| voice.id == generator_id)
            .unwrap_or_else(|| {
                self.active_generators.push(GeneratorVoice::new(
                    generator_id,
                    generator.track_id,
                    true,
                ));
                self.active_generators.len() - 1
            });
        let voice = &mut self.active_generators[voice_index];
        voice.midi_events.push(event);
        voice.active = true;
        true
    }

    pub fn ensure_generator_voice(
        active_generators: &mut Vec<GeneratorVoice>,
        plugin_state: &AudioPluginState,
        track_id: TrackId,
        generator: &GeneratorInstance,
    ) -> Option<usize> {
        if let Some(index) = active_generators
            .iter()
            .position(|voice| voice.id == generator.id)
        {
            return Some(index);
        }

        if plugin_state.get_generator(generator.id).is_some() {
            active_generators.push(GeneratorVoice::new(generator.id, track_id, true));
            return Some(active_generators.len() - 1);
        }

        None
    }

    /// Leases stretchers, in voice order, to the voices in `range` that stretch this block, so
    /// they claim the same stretchers as when every voice rendered on one thread.
    pub fn lease_stretchers(
        &mut self,
        range: Range<usize>,
        sample_rate: u32,
        bpm: f32,
        buffer_frames: usize,
    ) {
        let Self {
            active_oneshots,
            stretch_pool,
            ..
        } = self;
        for voice in active_oneshots.get_mut(range).unwrap_or_default() {
            let modulation = voice.modulation.as_deref();
            // Looping voices jump every repeat, which no stretcher could follow.
            if modulation.is_some_and(ClipModulation::loops) {
                continue;
            }
            let content_start = voice.content.at(u64::from(voice.clip_elapsed_samples));
            let wants_stretch = VoiceBlock::new(
                &voice.waveform,
                voice.source_read_index,
                voice.output_offset_samples,
                sample_rate,
                bpm,
                buffer_frames,
                modulation
                    .filter(|modulation| modulation.has_pitch())
                    .map(|modulation| modulation.pitch_scale_at(content_start)),
            )
            .is_some_and(|block| block.wants_stretch());
            if wants_stretch && voice.stretch.is_none() {
                voice.stretch = stretch_pool.lease(StretchKey::Clip(voice.track_id, voice.clip_id));
            }
        }
    }

    /// Returns every leased stretcher to the pool.
    pub fn return_stretchers(&mut self) {
        let Self {
            active_oneshots,
            stretch_pool,
            ..
        } = self;
        for voice in active_oneshots.iter_mut() {
            if let Some(lease) = voice.stretch.take() {
                stretch_pool.give_back(lease);
            }
        }
    }

    /// Drops the audio voices, returning their stretchers first and remembering where each
    /// stood for the next block.
    pub fn clear_oneshots(&mut self) {
        self.return_stretchers();
        self.remember_clip_phases();
        self.active_oneshots.clear();
    }

    /// Keeps the phase of every clip voice that rendered, replacing the last block's. A voice
    /// that did not render (its track was skipped) or plays a clip loop resumes from its
    /// timeline position. Real-time safe: the store never grows past its capacity.
    fn remember_clip_phases(&mut self) {
        let Self {
            active_oneshots,
            clip_phases,
            ..
        } = self;
        clip_phases.clear();
        for voice in active_oneshots.iter() {
            let rendered = voice.clip_elapsed_samples != voice.origin.elapsed_start;
            let loops = voice
                .modulation
                .as_deref()
                .is_some_and(ClipModulation::loops);
            if !rendered || loops || clip_phases.len() >= clip_phases.capacity() {
                continue;
            }
            clip_phases.push(ClipPhase {
                track_id: voice.track_id,
                clip_id: voice.clip_id,
                origin: voice.origin,
                next_read: voice.source_read_index,
                next_elapsed: voice.clip_elapsed_samples,
            });
        }
    }

    pub fn render_previews(&mut self, output: &mut [f32], channels: usize, sample_rate: u32) {
        let buffer_frames = output.len() / channels;
        let Self {
            preview_voices,
            stretch_pool,
            ..
        } = self;

        for (index, voice) in preview_voices.iter_mut().enumerate() {
            if voice.is_finished {
                continue;
            }

            let source_channels = voice.waveform.channels as usize;
            let Some(source) = voice.waveform.get_playable_buffer() else {
                break;
            };
            let source_frames = (source.len() / source_channels) as f64;
            let step = voice.waveform.sample_rate as f64 / sample_rate as f64;
            let is_looping = voice.waveform.is_looping && source_frames > 0.0;
            let max_steps = (source_frames - 1.0 - voice.current_frame) / step;
            let mut frames_to_process = if !is_looping {
                if max_steps < 0.0 {
                    0
                } else {
                    buffer_frames.min(max_steps.floor() as usize + 1)
                }
            } else {
                buffer_frames
            };

            if let Some(max_rendered_frames) = voice.max_rendered_frames {
                let remaining = max_rendered_frames.saturating_sub(voice.rendered_frames);
                frames_to_process = frames_to_process.min(remaining as usize);
            }
            if frames_to_process == 0 {
                voice.is_finished = true;
                continue;
            }

            // Previews play the waveform envelope so edits can be auditioned.
            let envelope = &voice.waveform.envelope;
            let loop_crossfade = if is_looping {
                envelope.loop_crossfade(source_frames as u64) as f64
            } else {
                0.0
            };
            let shapes_gain = envelope.shapes_gain();
            let waveform_frames = source_frames as u64;
            let mut cursor = EnvelopeCursor::seek(envelope, voice.current_frame as u64);
            let mut envelope_gain = |read_pos: f64| {
                if !shapes_gain {
                    return 1.0;
                }
                let pos = read_pos as u64;
                let gain = envelope.fade_gain(pos, waveform_frames)
                    * envelope.point_gain(pos, &mut cursor);

                gain.get()
            };
            let level = voice.volume * voice.waveform.playback_gain();
            // A realtime pitch shift plays through a stretcher; when every stretcher is busy it
            // falls back to plain playback below.
            let bounds = LoopBounds::new(is_looping, source_frames, loop_crossfade);
            let start_frame = voice.current_frame;
            let stretched =
                voice
                    .waveform
                    .realtime_pitch()
                    .is_some_and(|(pitch_scale, preserve_formants)| {
                        stretch_pool.render(
                            StretchKey::Preview(index),
                            voice.rendered_frames as f64 * step,
                            StretchRate {
                                step,
                                feed_step: step,
                                pitch_scale,
                                preserve_formants,
                            },
                            &StretchSource {
                                buffer: source,
                                channels: source_channels,
                                bounds,
                                frames: source_frames,
                                is_looping,
                            },
                            frames_to_process,
                            |frame_index, frame| {
                                let read_pos =
                                    bounds.read_pos(start_frame, frame_index as f64 * step);
                                let gain = envelope_gain(read_pos) * level;
                                let at = frame_index * channels;
                                match output.get_mut(at..at + channels) {
                                    Some([left, right, ..]) => {
                                        *left += frame[0] * gain;
                                        *right += frame[1] * gain;
                                    }
                                    Some([mono]) => *mono += frame[0] * gain,
                                    _ => {}
                                }
                            },
                        )
                    });
            if stretched {
                voice.current_frame = bounds.read_pos(start_frame, frames_to_process as f64 * step);
            } else {
                render_audio_waveform(
                    source,
                    source_channels,
                    &mut output[..frames_to_process * channels],
                    channels,
                    &mut voice.current_frame,
                    step,
                    is_looping,
                    source_frames,
                    loop_crossfade,
                    level,
                    |_, read_pos| envelope_gain(read_pos),
                );
            }
            voice.rendered_frames = voice
                .rendered_frames
                .saturating_add(frames_to_process as u64);
            if !is_looping && voice.current_frame >= source_frames - 1.0 {
                voice.is_finished = true;
            }
            if voice
                .max_rendered_frames
                .is_some_and(|max_frames| voice.rendered_frames >= max_frames)
            {
                voice.is_finished = true;
            }
        }

        preview_voices.retain(|voice| !voice.is_finished);
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "clip placement, content, and block bounds are independent inputs"
    )]
    pub fn prepare_audio_voice(
        &mut self,
        track_id: TrackId,
        clip_id: ClipId,
        clip_start: u32,
        clip_loop_length: u32,
        clip_offset: u32,
        content: ContentClock,
        waveform: &Arc<AudioWaveform>,
        clip_envelope: Option<&Arc<GainEnvelope>>,
        modulation: Option<&Arc<ClipModulation>>,
        crossfade: NeighbourCrossfade,
        buffer_start: u32,
        buffer_end: u32,
        sample_rate: u32,
        bpm: f32,
        continues: bool,
    ) {
        let timeline_start = buffer_start.max(clip_start);
        let timeline_end = buffer_end.min(clip_start.saturating_add(clip_loop_length));
        let loops = modulation.is_some_and(|m| m.loops());
        let mut origin = PhaseOrigin {
            source: Arc::as_ptr(waveform) as usize,
            bpm_bits: bpm.to_bits(),
            next_content: u64::from(clip_offset)
                .saturating_add(u64::from(buffer_end.saturating_sub(clip_start))),
            elapsed_start: 0,
            carried: false,
        };
        let timeline_content = u64::from(clip_offset)
            .saturating_add(u64::from(timeline_start.saturating_sub(clip_start)));
        let carried = if continues && !loops {
            self.clip_phases
                .iter()
                .find(|phase| phase.track_id == track_id && phase.clip_id == clip_id)
                .filter(|phase| phase.carries_into(&origin, timeline_content))
                .copied()
        } else {
            None
        };

        let (render_start, render_end, clip_elapsed_samples) = match carried {
            // Audio at its own speed keeps its own clock: where it is on the timeline moves
            // with the tempo while it plays on.
            Some(phase) if !content.follows_tempo() => {
                let left = clip_loop_length.saturating_sub(phase.next_elapsed);
                (
                    buffer_start,
                    buffer_end.min(buffer_start.saturating_add(left)),
                    phase.next_elapsed,
                )
            }
            _ => (
                timeline_start,
                timeline_end,
                timeline_start.saturating_sub(clip_start),
            ),
        };
        if render_end <= render_start {
            return;
        }

        let output_offset_samples = (render_start - buffer_start) as usize;
        if crossfade.is_silent_from(clip_elapsed_samples) {
            return;
        }
        let source_position = match carried {
            Some(phase) => phase.next_read,
            None => {
                let effective_position = clip_elapsed_samples.saturating_add(clip_offset);
                // Same rate the render advances at, so consecutive blocks continue seamlessly.
                effective_position as f64 * waveform.sample_rate as f64 / sample_rate as f64
                    * waveform.tempo_rate(bpm)
            }
        };
        origin.elapsed_start = clip_elapsed_samples;
        origin.carried = carried.is_some();
        let Some(source) = waveform.get_playable_buffer() else {
            return;
        };
        let source_frames = (source.len() / waveform.channels as usize) as f64;
        // A looping clip finds its read position per repeat, whatever the position would be
        // straight through.
        let source_read_index = if loops {
            0.0
        } else if carried.is_some() {
            // Already wrapped by the loop, if the waveform loops.
            if !waveform.is_looping && source_position >= source_frames {
                return;
            }
            source_position
        } else if waveform.is_looping && source_frames > 0.0 {
            let loop_crossfade = waveform.envelope.loop_crossfade(source_frames as u64) as f64;
            LoopBounds::new(true, source_frames, loop_crossfade).read_pos(0.0, source_position)
        } else {
            if source_position >= source_frames {
                return;
            }
            source_position
        };

        self.active_oneshots.push(AudioVoice {
            track_id,
            clip_id,
            waveform: Arc::clone(waveform),
            clip_envelope: clip_envelope.cloned(),
            modulation: modulation.cloned(),
            output_offset_samples,
            source_read_index,
            clip_elapsed_samples,
            clip_loop_length,
            clip_content_offset: u64::from(clip_offset),
            content,
            crossfade,
            stretch: None,
            origin,
        });
    }

    /// Queues the note-ons and note-offs of a MIDI clip on the `ticks` of the block
    /// `buffer_start..buffer_end`, each at its sample in the block.
    ///
    /// Notes are picked by tick, so consecutive blocks whose ticks meet play every note-on and
    /// note-off once, whatever the tempo does between them. A tick a tempo change rounded to
    /// just before the block plays on its first frame.
    ///
    /// Which notes play is decided in whole ticks, and each absolute tick is converted to
    /// samples once through `scale`. A note on the clip's cut point therefore lands exactly
    /// on the clip's first sample, the sample block scheduling compares against. A note
    /// still sounding at the cut point plays from the clip start for its remaining length.
    pub fn schedule_midi_events(
        events: &mut SmallVec<[MidiEvent; 4]>,
        pattern: &Pattern,
        clip_time: &ClipTimeUnit,
        scale: TickScale,
        ticks: Range<u64>,
        buffer_start: u32,
        buffer_end: u32,
    ) {
        if pattern.length_ticks == 0 {
            return;
        }
        let Some(ClipTicks {
            start: clip_start,
            end: clip_end,
            offset: clip_offset,
        }) = Self::clip_ticks(clip_time, scale)
        else {
            return;
        };
        let content_end = clip_offset + (clip_end - clip_start);
        let offset = Self::block_offset(scale, buffer_start, buffer_end);

        for note in &pattern.notes {
            let note_end = note.start_tick + note.duration;
            if note_end <= clip_offset || note.start_tick >= content_end {
                continue;
            }
            let note_id = Self::note_event_id(pattern.id, note.id);
            let start_tick = clip_start.saturating_add(note.start_tick.saturating_sub(clip_offset));
            let end_tick = clip_start
                .saturating_add(note_end.saturating_sub(clip_offset))
                .min(clip_end);

            if ticks.contains(&start_tick) {
                let sample_offset = offset(start_tick);
                events.push(MidiEvent {
                    sample_offset,
                    data: MidiMessage::NoteOn {
                        note_id: Some(note_id),
                        channel: 0,
                        key: note.key,
                        velocity: note.velocity,
                    },
                });
                Self::push_note_expressions(events, sample_offset, note_id, note);
            }
            if ticks.contains(&end_tick) {
                events.push(MidiEvent {
                    sample_offset: offset(end_tick),
                    data: MidiMessage::NoteOff {
                        note_id: Some(note_id),
                        channel: 0,
                        key: note.key,
                    },
                });
            }
        }
    }

    /// Where a MIDI clip plays its pattern, in ticks, or `None` for an audio placement.
    pub(super) fn clip_ticks(clip_time: &ClipTimeUnit, scale: TickScale) -> Option<ClipTicks> {
        let (start, length, offset) = match *clip_time {
            ClipTimeUnit::Ticks {
                start_time,
                loop_length,
                offset_start,
            } => (
                u64::from(start_time),
                u64::from(loop_length),
                u64::from(offset_start),
            ),
            // Legacy sample placement; MIDI clips are created in ticks.
            ClipTimeUnit::Samples {
                start_time,
                loop_length,
                offset_start,
            } => (
                scale.to_ticks(start_time),
                scale.to_ticks(loop_length),
                scale.to_ticks(offset_start),
            ),
            ClipTimeUnit::Audio { .. } | ClipTimeUnit::TempoAudio { .. } => return None,
        };
        Some(ClipTicks {
            start,
            end: start + length,
            offset,
        })
    }

    /// The frame in the block `buffer_start..buffer_end` that a tick plays on. A tick before
    /// the block plays on its first frame.
    pub(super) fn block_offset(
        scale: TickScale,
        buffer_start: u32,
        buffer_end: u32,
    ) -> impl Fn(u64) -> usize {
        let last_frame = buffer_end.saturating_sub(buffer_start).saturating_sub(1);
        move |tick: u64| {
            let sample = scale.to_samples(tick);
            let frame = sample.saturating_sub(u64::from(buffer_start));
            usize::try_from(frame.min(u64::from(last_frame))).unwrap_or(0)
        }
    }

    /// Queues the note-ons and note-offs of a pattern played on its own on the `ticks` of the
    /// block `buffer_start..buffer_end`, like [`Self::schedule_midi_events`].
    pub fn schedule_pattern_notes(
        events: &mut SmallVec<[MidiEvent; 4]>,
        pattern_id: PatternId,
        notes: &[Note],
        scale: TickScale,
        ticks: Range<u64>,
        buffer_start: u32,
        buffer_end: u32,
    ) {
        let offset = Self::block_offset(scale, buffer_start, buffer_end);
        for note in notes {
            let note_id = Self::note_event_id(pattern_id, note.id);
            let note_end = note.start_tick.saturating_add(note.duration);
            if ticks.contains(&note.start_tick) {
                let sample_offset = offset(note.start_tick);
                events.push(MidiEvent {
                    sample_offset,
                    data: MidiMessage::NoteOn {
                        note_id: Some(note_id),
                        channel: 0,
                        key: note.key,
                        velocity: note.velocity,
                    },
                });
                Self::push_note_expressions(events, sample_offset, note_id, note);
            }
            if ticks.contains(&note_end) {
                events.push(MidiEvent {
                    sample_offset: offset(note_end),
                    data: MidiMessage::NoteOff {
                        note_id: Some(note_id),
                        channel: 0,
                        key: note.key,
                    },
                });
            }
        }
    }

    /// Sends a note's pan and fine pitch as per-note expressions at its note-on. Values are
    /// normalized: pan 0.5 and pitch 0.5 are neutral, with pitch spanning
    /// ±[`PITCH_RANGE`](karbeat_core::core::project::track::note_transform::PITCH_RANGE) semitones.
    fn push_note_expressions(
        events: &mut SmallVec<[MidiEvent; 4]>,
        sample_offset: usize,
        note_id: u64,
        note: &Note,
    ) {
        if note.pan != 0.0 {
            events.push(MidiEvent {
                sample_offset,
                data: MidiMessage::NoteExpression {
                    note_id,
                    expression: NoteExpressionType::Pan,
                    value: (note.pan.clamp(-1.0, 1.0) + 1.0) * 0.5,
                },
            });
        }
        if note.pitch != 0.0 {
            events.push(MidiEvent {
                sample_offset,
                data: MidiMessage::NoteExpression {
                    note_id,
                    expression: NoteExpressionType::Tuning,
                    value: (note.pitch.clamp(-PITCH_RANGE, PITCH_RANGE) + PITCH_RANGE)
                        / (2.0 * PITCH_RANGE),
                },
            });
        }
    }

    fn note_event_id(pattern_id: PatternId, note_id: NoteId) -> u64 {
        (u64::from(pattern_id.to_u32()) << 32) | u64::from(note_id.to_u32())
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "clip gain tests fail immediately when fixture buffers cannot be mapped"
)]
mod clip_gain_tests {
    use std::{f32::consts::FRAC_1_SQRT_2, sync::Arc};

    use memmap2::MmapOptions;

    use super::{
        ClipSpan, ContentClock, Linear, NeighbourCrossfade, VoiceState, render_oneshot_voices,
    };
    use karbeat_core::core::project::{
        AudioWaveform, ClipLoop, ClipModulation, CurvePoint, EnvelopePoint, Fade, GainEnvelope,
    };
    use karbeat_core::shared::{ClipId, TrackId};

    const SAMPLE_RATE: u32 = 48_000;
    const BLOCK: usize = 256;

    /// A stereo waveform of constant 1.0 samples.
    fn dc_waveform(frames: usize, envelope: GainEnvelope) -> Arc<AudioWaveform> {
        let samples = vec![1.0_f32; frames * 2];
        let bytes: &[u8] = bytemuck::cast_slice(&samples);
        let mut map = MmapOptions::new()
            .len(bytes.len())
            .map_anon()
            .expect("anonymous map");
        map.copy_from_slice(bytes);
        Arc::new(AudioWaveform {
            buffer: Some(Arc::new(map.make_read_only().expect("read-only map"))),
            sample_rate: SAMPLE_RATE,
            channels: 2,
            envelope,
            ..AudioWaveform::default()
        })
    }

    fn constant(gain: f32) -> GainEnvelope {
        GainEnvelope {
            points: vec![EnvelopePoint {
                gain: Linear::new(gain),
                ..EnvelopePoint::default()
            }],
            ..GainEnvelope::default()
        }
    }

    /// Renders the first block of a 10_000-sample clip and returns its left channel.
    fn render(
        waveform: &Arc<AudioWaveform>,
        clip: Option<GainEnvelope>,
        crossfade: NeighbourCrossfade,
    ) -> Vec<f32> {
        let clip = clip.map(Arc::new);
        let track = TrackId::default();
        let mut voices = VoiceState::new();
        voices.prepare_audio_voice(
            track,
            ClipId::default(),
            0,
            10_000,
            0,
            ContentClock::samples(0, 10_000),
            waveform,
            clip.as_ref(),
            None,
            crossfade,
            0,
            BLOCK as u32,
            SAMPLE_RATE,
            120.0,
            false,
        );
        let mut output = vec![0.0; BLOCK * 2];
        render_oneshot_voices(
            &mut voices.active_oneshots,
            SAMPLE_RATE,
            &mut output,
            2,
            120.0,
        );
        output.chunks(2).map(|frame| frame[0]).collect()
    }

    /// Renders the first `frames` of a clip of `samples(frame)` with `modulation`, one block at a
    /// time like the engine does, and returns the channels.
    fn render_modulated(
        samples: impl Fn(usize) -> f32,
        modulation: ClipModulation,
        frames: u32,
    ) -> (Vec<f32>, Vec<f32>) {
        let data: Vec<f32> = (0..40_000).flat_map(|i| [samples(i), samples(i)]).collect();
        let bytes: &[u8] = bytemuck::cast_slice(&data);
        let mut map = MmapOptions::new()
            .len(bytes.len())
            .map_anon()
            .expect("anonymous map");
        map.copy_from_slice(bytes);
        let waveform = Arc::new(AudioWaveform {
            buffer: Some(Arc::new(map.make_read_only().expect("read-only map"))),
            sample_rate: SAMPLE_RATE,
            channels: 2,
            ..AudioWaveform::default()
        });
        let modulation = Arc::new(modulation);
        let mut voices = VoiceState::new();
        let (mut left, mut right) = (Vec::new(), Vec::new());
        let mut block_start = 0;
        while block_start < frames {
            let block_end = block_start + BLOCK as u32;
            voices.prepare_audio_voice(
                TrackId::default(),
                ClipId::default(),
                0,
                30_000,
                0,
                ContentClock::samples(0, 30_000),
                &waveform,
                None,
                Some(&modulation),
                NeighbourCrossfade::default(),
                block_start,
                block_end,
                SAMPLE_RATE,
                120.0,
                false,
            );
            let mut output = vec![0.0; BLOCK * 2];
            render_oneshot_voices(
                &mut voices.active_oneshots,
                SAMPLE_RATE,
                &mut output,
                2,
                120.0,
            );
            voices.clear_oneshots();
            for frame in output.chunks(2) {
                left.push(frame[0]);
                right.push(frame[1]);
            }
            block_start = block_end;
        }
        (left, right)
    }

    fn looping(time: u64, curve: Vec<CurvePoint>) -> ClipLoop {
        ClipLoop {
            enabled: true,
            time,
            curve,
        }
    }

    #[test]
    fn looped_clip_replays_its_first_frames() {
        // A ramp makes the read position audible in the output.
        let modulation = ClipModulation::new(Vec::new(), Vec::new(), looping(1_000, Vec::new()));
        let (left, _) = render_modulated(|i| i as f32 / 40_000.0, modulation, 4_096);
        // Past the 2 ms ramps, each repeat reads the same content as the first.
        for offset in [200, 500, 800] {
            let expected = offset as f32 / 40_000.0;
            for repeat in 0..4 {
                let at = repeat * 1_000 + offset;
                assert!(
                    (left[at] - expected).abs() < 1e-3,
                    "repeat {repeat} frame {offset}: {} != {expected}",
                    left[at]
                );
            }
        }
    }

    #[test]
    fn repeats_do_not_click_at_the_jump() {
        let modulation = ClipModulation::new(Vec::new(), Vec::new(), looping(1_000, Vec::new()));
        let (left, _) = render_modulated(|_| 1.0, modulation, 2_048);
        assert!(left[999].abs() < 0.05, "{}", left[999]);
        assert!(left[1_000].abs() < 0.05, "{}", left[1_000]);
        assert!((left[1_500] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_falling_loop_time_repeats_faster_and_faster() {
        let curve = vec![
            CurvePoint {
                position: 0,
                value: 8_000.0,
                ..CurvePoint::default()
            },
            CurvePoint {
                position: 16_000,
                value: 1_000.0,
                ..CurvePoint::default()
            },
        ];
        let modulation = ClipModulation::new(Vec::new(), Vec::new(), looping(8_000, curve));
        let starts = modulation.loop_starts(0, 24_000, 64);
        let (left, _) = render_modulated(|_| 1.0, modulation, 24_064);
        let lengths: Vec<_> = starts.windows(2).map(|pair| pair[1] - pair[0]).collect();
        assert!(lengths[0] > 4 * lengths[lengths.len() - 1], "{lengths:?}");
        // Every repeat start is a dip made by the anti-click ramps.
        for start in &starts[1..] {
            assert!(left[*start as usize] < 0.05, "at {start}");
        }
    }

    #[test]
    fn loop_pitch_reads_each_repeat_faster() {
        // One octave up reads the ramp at twice the slope inside a repeat.
        let pitch = vec![CurvePoint {
            position: 0,
            value: 1_200.0,
            ..CurvePoint::default()
        }];
        let modulation = ClipModulation::new(Vec::new(), pitch, looping(1_000, Vec::new()));
        let (left, _) = render_modulated(|i| i as f32 / 40_000.0, modulation, 2_048);
        let expected = 2.0 * 500.0 / 40_000.0;
        assert!((left[1_500] - expected).abs() < 1e-3, "{}", left[1_500]);
    }

    #[test]
    fn pan_curve_moves_the_balance_and_stays_unity_at_the_center() {
        let pan = vec![CurvePoint {
            position: 0,
            value: -1.0,
            ..CurvePoint::default()
        }];
        let modulation = ClipModulation::new(pan, Vec::new(), ClipLoop::default());
        let (left, right) = render_modulated(|_| 1.0, modulation, 2_048);
        assert!((left[1_000] - 1.0).abs() < 1e-6);
        assert_eq!(right[1_000], 0.0);

        let center = vec![CurvePoint::default()];
        let modulation = ClipModulation::new(center, Vec::new(), ClipLoop::default());
        let (left, right) = render_modulated(|_| 1.0, modulation, 2_048);
        assert!((left[1_000] - 1.0).abs() < 1e-6);
        assert!((right[1_000] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn pan_curve_ramps_without_steps() {
        let pan = vec![
            CurvePoint {
                position: 0,
                value: 0.0,
                ..CurvePoint::default()
            },
            CurvePoint {
                position: 2_000,
                value: -1.0,
                ..CurvePoint::default()
            },
        ];
        let modulation = ClipModulation::new(pan, Vec::new(), ClipLoop::default());
        let (_, right) = render_modulated(|_| 1.0, modulation, 2_048);
        for pair in right[200..1_900].windows(2) {
            assert!((pair[1] - pair[0]).abs() < 0.002, "{pair:?}");
        }
    }

    #[test]
    fn identity_modulation_renders_like_no_modulation() {
        let (left, right) = render_modulated(
            |i| (i as f32 * 0.01).sin(),
            ClipModulation::default(),
            2_048,
        );
        for i in 200..2_000 {
            let expected = (i as f32 * 0.01).sin();
            assert!((left[i] - expected).abs() < 1e-5, "{i}");
            assert!((right[i] - expected).abs() < 1e-5, "{i}");
        }
    }

    #[test]
    fn clip_fade_in_ramps_up_from_silence() {
        let waveform = dc_waveform(20_000, GainEnvelope::default());
        let fade = GainEnvelope {
            fade_in: Fade {
                length: 200,
                ..Fade::default()
            },
            ..GainEnvelope::default()
        };
        let left = render(&waveform, Some(fade), NeighbourCrossfade::default());
        assert_eq!(left[0], 0.0);
        // Past the 2 ms declick, only the fade shapes the gain.
        assert!((left[150] - 0.75).abs() < 1e-4, "{}", left[150]);
        assert!((left[220] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn clip_envelope_stacks_on_waveform_envelope() {
        let waveform = dc_waveform(20_000, constant(0.5));
        let left = render(
            &waveform,
            Some(constant(0.5)),
            NeighbourCrossfade::default(),
        );
        assert!((left[200] - 0.25).abs() < 1e-6, "{}", left[200]);

        let waveform_only = render(&waveform, None, NeighbourCrossfade::default());
        assert!((waveform_only[200] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn neighbour_crossfade_keeps_equal_power() {
        let earlier = ClipSpan {
            start: 0,
            length: 1_000,
            crossfade: 400,
        };
        let later = ClipSpan {
            start: 800,
            length: 1_000,
            crossfade: 0,
        };
        let fading_out = NeighbourCrossfade::for_clip(earlier, None, Some(later));
        let fading_in = NeighbourCrossfade::for_clip(later, Some(earlier), None);
        assert_eq!(
            fading_out,
            NeighbourCrossfade {
                fade_in: 0,
                fade_out_start: 800,
                fade_out: 200,
            }
        );
        assert_eq!(fading_in.fade_in, 200);

        let out = fading_out.gain(900);
        let fade_in = fading_in.gain(100);
        assert!((out - FRAC_1_SQRT_2).abs() < 1e-6);
        assert!((out * out + fade_in * fade_in - 1.0).abs() < 1e-6);
        assert!(fading_out.gain(999) < 0.01);
        assert_eq!(fading_out.gain(1_000), 0.0);
        assert!(fading_out.is_silent_from(1_000));
    }

    #[test]
    fn clips_without_crossfade_length_do_not_crossfade() {
        let earlier = ClipSpan {
            start: 0,
            length: 1_000,
            crossfade: 0,
        };
        let later = ClipSpan {
            start: 800,
            length: 1_000,
            crossfade: 0,
        };
        assert!(NeighbourCrossfade::for_clip(earlier, None, Some(later)).is_none());
        let apart = ClipSpan {
            start: 1_000,
            crossfade: 500,
            ..later
        };
        assert_eq!(NeighbourCrossfade::boundary(earlier, apart), 0);
    }

    #[test]
    fn a_clip_past_its_crossfade_is_not_scheduled() {
        let waveform = dc_waveform(20_000, GainEnvelope::default());
        let crossfade = NeighbourCrossfade {
            fade_in: 0,
            fade_out_start: 0,
            fade_out: 1,
        };
        let mut voices = VoiceState::new();
        // The one-frame fade-out ends the clip after its first frame.
        voices.prepare_audio_voice(
            TrackId::default(),
            ClipId::default(),
            0,
            10_000,
            0,
            ContentClock::samples(0, 10_000),
            &waveform,
            None,
            None,
            crossfade,
            1,
            1 + BLOCK as u32,
            SAMPLE_RATE,
            120.0,
            false,
        );
        assert!(voices.active_oneshots.is_empty());
    }

    #[test]
    fn a_clip_from_the_source_start_skips_the_declick_ramp_in() {
        let waveform = dc_waveform(20_000, GainEnvelope::default());
        let left = render(&waveform, None, NeighbourCrossfade::default());
        assert_eq!(left[0], 1.0);

        let mut trimmed = (*waveform).clone();
        trimmed.trim_start = 100;
        let left = render(&Arc::new(trimmed), None, NeighbourCrossfade::default());
        // Cut into the recording, the clip still ramps in over 2 ms.
        assert_eq!(left[0], 0.0);
        assert!(left[48] < 0.6, "{}", left[48]);
        assert!((left[200] - 1.0).abs() < 1e-6);
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "tempo playback tests fail immediately on fixture errors"
)]
mod tempo_playback_tests {
    use std::{f32::consts::TAU, sync::Arc};

    use memmap2::MmapOptions;

    use super::{ContentClock, NeighbourCrossfade, VoiceState, render_oneshot_voices};
    use karbeat_core::core::project::{
        AudioWaveform,
        audio_waveform::{AudioSampleMode, EditedWaveform, WaveformEdits},
    };
    use karbeat_core::shared::{ClipId, TrackId};

    const ENGINE_RATE: u32 = 48_000;

    /// A stereo `frames`-frame source recorded at `rate` and 100 BPM, played in `mode`.
    fn waveform(
        mode: AudioSampleMode,
        rate: u32,
        frames: usize,
        sample: impl Fn(usize) -> f32,
    ) -> Arc<AudioWaveform> {
        let samples: Vec<f32> = (0..frames).flat_map(|frame| [sample(frame); 2]).collect();
        let bytes: &[u8] = bytemuck::cast_slice(&samples);
        let mut map = MmapOptions::new()
            .len(bytes.len())
            .map_anon()
            .expect("anonymous map");
        map.copy_from_slice(bytes);
        Arc::new(AudioWaveform {
            buffer: Some(Arc::new(map.make_read_only().expect("read-only map"))),
            sample_rate: rate,
            channels: 2,
            original_bpm: Some(100.0),
            sample_mode: mode,
            ..AudioWaveform::default()
        })
    }

    fn sine(mode: AudioSampleMode, frequency: f32) -> Arc<AudioWaveform> {
        waveform(mode, ENGINE_RATE, ENGINE_RATE as usize * 2, |frame| {
            (frame as f32 * frequency * TAU / ENGINE_RATE as f32).sin() * 0.5
        })
    }

    /// Plays a clip at the project start at `bpm`, one engine block per `blocks` entry,
    /// keeping voice state across blocks as the engine does. Returns the left channel.
    fn play(waveform: &Arc<AudioWaveform>, bpm: f32, blocks: &[u32]) -> Vec<f32> {
        let track = TrackId::default();
        let mut voices = VoiceState::new();
        voices.stretch_pool.prepare(ENGINE_RATE);
        let mut output = Vec::new();
        let mut start = 0;
        for &frames in blocks {
            voices.prepare_audio_voice(
                track,
                ClipId::default(),
                0,
                200_000,
                0,
                ContentClock::samples(0, 200_000),
                waveform,
                None,
                None,
                NeighbourCrossfade::default(),
                start,
                start + frames,
                ENGINE_RATE,
                bpm,
                false,
            );
            let mut block = vec![0.0; frames as usize * 2];
            let voice_count = voices.active_oneshots.len();
            voices.lease_stretchers(0..voice_count, ENGINE_RATE, bpm, frames as usize);
            render_oneshot_voices(&mut voices.active_oneshots, ENGINE_RATE, &mut block, 2, bpm);
            output.extend(block.chunks(2).map(|frame| frame[0]));
            voices.clear_oneshots();
            voices.stretch_pool.end_block();
            start += frames;
        }
        output
    }

    /// Lag, in frames, of the strongest periodicity between 40 and 400 frames.
    fn period(samples: &[f32]) -> usize {
        (40..400)
            .max_by(|a, b| {
                let correlation = |lag: usize| -> f32 {
                    samples
                        .iter()
                        .zip(&samples[lag..])
                        .map(|(x, y)| x * y)
                        .sum()
                };
                correlation(*a).total_cmp(&correlation(*b))
            })
            .unwrap_or(0)
    }

    fn rms(samples: &[f32]) -> f32 {
        (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn tempo_following_playback_continues_across_blocks() {
        for mode in [AudioSampleMode::Resampled, AudioSampleMode::Stretch] {
            let waveform = sine(mode, 220.0);
            let whole = play(&waveform, 150.0, &[4_096, 4_096]);
            let split = play(&waveform, 150.0, &[1_000, 1_000, 2_096, 4_096]);
            for (index, (a, b)) in whole.iter().zip(&split).enumerate() {
                assert!((a - b).abs() < 1e-4, "{mode:?} frame {index}: {a} vs {b}");
            }
        }
    }

    #[test]
    fn stretch_keeps_the_pitch_and_level() {
        // 100 BPM source in a 150 BPM project: 1.5x speed.
        let output = play(&sine(AudioSampleMode::Stretch, 440.0), 150.0, &[4_096; 6]);
        let body = &output[2_048..];
        // 440 Hz keeps its period of about 109 frames; resampling would make it 73.
        let period = period(body);
        assert!(period.abs_diff(109) <= 1, "period {period}");
        assert!(rms(body) > 0.3, "rms {}", rms(body));
    }

    /// Frame of the first loud sample, if any.
    fn onset(samples: &[f32]) -> Option<usize> {
        samples.iter().position(|sample| sample.abs() > 0.25)
    }

    #[test]
    fn stretch_speed_is_the_tempo_ratio_regardless_of_sample_rates() {
        // Recorded at 44.1 kHz and played by a 48 kHz engine: a click half a second in.
        let click = |mode| {
            waveform(mode, 44_100, 44_100, |frame| {
                if (22_050..22_150).contains(&frame) {
                    0.9
                } else {
                    0.0
                }
            })
        };
        let blocks = [2_048; 16];
        let default = onset(&play(&click(AudioSampleMode::Default), 100.0, &blocks));
        let at_own_tempo = onset(&play(&click(AudioSampleMode::Stretch), 100.0, &blocks));
        let faster = onset(&play(&click(AudioSampleMode::Stretch), 150.0, &blocks));

        // Half a second at 48 kHz, in both modes at the source's own tempo.
        assert_eq!(default, Some(24_000));
        assert_eq!(at_own_tempo, default);
        // At 1.5x the tempo the click comes 1.5x sooner, within the stretcher's transient
        // smearing.
        let faster = faster.expect("stretched click");
        assert!(faster.abs_diff(16_000) < 256, "click at {faster}");
    }

    /// `waveform` with a realtime pitch shift of `semitones`.
    fn pitched(waveform: &Arc<AudioWaveform>, semitones: f32) -> Arc<AudioWaveform> {
        Arc::new(AudioWaveform {
            edited: Some(EditedWaveform {
                edits: WaveformEdits {
                    pitch_semitones: semitones,
                    realtime: true,
                    ..WaveformEdits::default()
                },
                ..EditedWaveform::default()
            }),
            ..(**waveform).clone()
        })
    }

    #[test]
    fn realtime_pitch_shift_moves_the_pitch_and_keeps_the_level() {
        for mode in [AudioSampleMode::Default, AudioSampleMode::Stretch] {
            let output = play(&pitched(&sine(mode, 440.0), 7.0), 100.0, &[4_096; 6]);
            let body = &output[2_048..];
            // A fifth up is 659 Hz, a period of about 73 frames instead of 109.
            let period = period(body);
            assert!(period.abs_diff(73) <= 1, "{mode:?}: period {period}");
            assert!(rms(body) > 0.3, "{mode:?}: rms {}", rms(body));
        }
    }

    #[test]
    fn realtime_pitch_shift_keeps_the_timing_across_blocks() {
        let click = waveform(AudioSampleMode::Default, ENGINE_RATE, 48_000, |frame| {
            if (24_000..24_100).contains(&frame) {
                0.9
            } else {
                0.0
            }
        });
        let onset = |blocks: &[u32]| onset(&play(&pitched(&click, -5.0), 100.0, blocks));
        // Uneven blocks continue the same stretcher, so the click stays in place. The
        // stretcher restarts its analysis grid where sound returns after silence, so the
        // transient's smearing, not its timing, follows the block boundaries.
        for blocks in [
            &[2_048; 16][..],
            &[1_000, 37, 4_096, 511, 2_048, 8_192, 3_000, 9_000, 9_000][..],
        ] {
            let click = onset(blocks).expect("shifted click");
            assert!(click.abs_diff(24_000) < 256, "{blocks:?}: click at {click}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp, reason = "exact conversions are expected")]
mod content_clock_tests {
    use super::ContentClock;
    use karbeat_core::core::project::{ClipTimeUnit, SUBTICKS_PER_TICK, TickScale};

    #[test]
    fn sample_content_counts_output_samples() {
        let clock = ContentClock::samples(100, 4_800);
        assert_eq!(clock.elapsed(1_234), 1_234);
        assert_eq!(clock.at(1_234), 1_334);
        assert_eq!(clock.to_samples(77.0), 77.0);
        let audio = ClipTimeUnit::Audio {
            start_tick: 0,
            loop_length: 4_800,
            offset_start: 100,
        };
        assert_eq!(
            ContentClock::for_clip(&audio, TickScale::new(60.0, 48_000), 100, 4_800),
            clock
        );
    }

    #[test]
    fn tempo_audio_counts_subticks_at_the_playing_tempo() {
        let time = ClipTimeUnit::TempoAudio {
            start_tick: 0,
            loop_length: 960 * SUBTICKS_PER_TICK,
            offset_start: 96 * SUBTICKS_PER_TICK,
        };
        // 60 BPM at 48 kHz: 50 samples a tick.
        let clock = ContentClock::for_clip(&time, TickScale::new(60.0, 48_000), 4_800, 48_000);
        assert_eq!(clock.offset, 96 * SUBTICKS_PER_TICK);
        assert_eq!(clock.length, 960 * SUBTICKS_PER_TICK);
        assert_eq!(clock.elapsed(50), SUBTICKS_PER_TICK);
        assert_eq!(clock.at(500), 106 * SUBTICKS_PER_TICK);
        assert_eq!(clock.to_samples(SUBTICKS_PER_TICK as f64), 50.0);
        // Twice the tempo: the same content in half the samples.
        let faster = ContentClock::for_clip(&time, TickScale::new(120.0, 48_000), 2_400, 24_000);
        assert_eq!(faster.elapsed(25), SUBTICKS_PER_TICK);
    }

    #[test]
    fn a_scale_without_samples_per_tick_falls_back_to_samples() {
        let time = ClipTimeUnit::TempoAudio {
            start_tick: 0,
            loop_length: 1_000,
            offset_start: 10,
        };
        let clock = ContentClock::for_clip(&time, TickScale::new(120.0, 0), 5, 50);
        assert_eq!(clock, ContentClock::samples(5, 50));
    }

    #[test]
    fn positions_saturate_instead_of_wrapping() {
        let clock = ContentClock::samples(u64::MAX - 1, 10);
        assert_eq!(clock.at(10), u64::MAX);
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::float_cmp,
    reason = "fixtures fail immediately, and carried positions are exact"
)]
mod clip_phase_tests {
    use std::{f32::consts::TAU, sync::Arc};

    use memmap2::MmapOptions;

    use super::{CLIP_PHASES, ContentClock, NeighbourCrossfade, VoiceState, render_oneshot_voices};
    use karbeat_core::core::project::{AudioWaveform, audio_waveform::AudioSampleMode};
    use karbeat_core::shared::{ClipId, TrackId};

    const RATE: u32 = 48_000;

    /// A two-second 440 Hz stereo sine recorded at 100 BPM, played in `mode`.
    fn sine(mode: AudioSampleMode) -> Arc<AudioWaveform> {
        let samples: Vec<f32> = (0..RATE as usize * 2)
            .flat_map(|frame| [(frame as f32 * 440.0 * TAU / RATE as f32).sin() * 0.5; 2])
            .collect();
        let bytes: &[u8] = bytemuck::cast_slice(&samples);
        let mut map = MmapOptions::new()
            .len(bytes.len())
            .map_anon()
            .expect("anonymous map");
        map.copy_from_slice(bytes);
        Arc::new(AudioWaveform {
            buffer: Some(Arc::new(map.make_read_only().expect("read-only map"))),
            sample_rate: RATE,
            channels: 2,
            original_bpm: Some(100.0),
            sample_mode: mode,
            ..AudioWaveform::default()
        })
    }

    /// One block of a clip's placement as the timeline gives it at the block's tempo.
    #[derive(Clone, Copy)]
    struct Block {
        clip_start: u32,
        clip_length: u32,
        clip_offset: u32,
        start: u32,
        frames: u32,
        bpm: f32,
        continues: bool,
    }

    impl Block {
        fn at(start: u32, bpm: f32) -> Self {
            Self {
                clip_start: 0,
                clip_length: 90_000,
                clip_offset: 0,
                start,
                frames: 480,
                bpm,
                continues: true,
            }
        }
    }

    /// What a block's voice started from and how far it got.
    #[derive(Debug, PartialEq)]
    struct Played {
        read: f64,
        elapsed: u32,
        carried: bool,
        elapsed_after: u32,
    }

    fn content(waveform: &AudioWaveform, block: &Block) -> ContentClock {
        let length = u64::from(block.clip_length);
        if waveform.follows_tempo() {
            // Subticks, at the block's tempo.
            ContentClock {
                offset: u64::from(block.clip_offset),
                length,
                per_sample: Some(1.0),
            }
        } else {
            ContentClock::samples(u64::from(block.clip_offset), length)
        }
    }

    /// Plays `block` of clip `clip`, rendering it unless `render` is false, and ends the block
    /// as the engine does.
    fn play_clip(
        voices: &mut VoiceState,
        waveform: &Arc<AudioWaveform>,
        clip: ClipId,
        block: Block,
        render: bool,
    ) -> Option<Played> {
        let end = block.start + block.frames;
        voices.prepare_audio_voice(
            TrackId::default(),
            clip,
            block.clip_start,
            block.clip_length,
            block.clip_offset,
            content(waveform, &block),
            waveform,
            None,
            None,
            NeighbourCrossfade::default(),
            block.start,
            end,
            RATE,
            block.bpm,
            block.continues,
        );
        let started = voices.active_oneshots.last().map(|voice| {
            (
                voice.source_read_index,
                voice.clip_elapsed_samples,
                voice.origin,
            )
        });
        if render {
            let mut output = vec![0.0; block.frames as usize * 2];
            let count = voices.active_oneshots.len();
            voices.lease_stretchers(0..count, RATE, block.bpm, block.frames as usize);
            render_oneshot_voices(&mut voices.active_oneshots, RATE, &mut output, 2, block.bpm);
        }
        let elapsed_after = voices
            .active_oneshots
            .last()
            .map(|v| v.clip_elapsed_samples);
        voices.clear_oneshots();
        voices.stretch_pool.end_block();
        started.map(|(read, elapsed, origin)| Played {
            read,
            elapsed,
            carried: origin.carried,
            elapsed_after: elapsed_after.unwrap_or(elapsed),
        })
    }

    fn play(voices: &mut VoiceState, waveform: &Arc<AudioWaveform>, block: Block) -> Played {
        play_clip(voices, waveform, ClipId::default(), block, true).expect("the clip plays")
    }

    fn voices() -> VoiceState {
        let mut voices = VoiceState::new();
        voices.stretch_pool.prepare(RATE);
        voices
    }

    #[test]
    fn audio_at_its_own_speed_carries_on_through_a_tempo_change() {
        let waveform = sine(AudioSampleMode::Default);
        let mut voices = voices();
        play(&mut voices, &waveform, Block::at(0, 120.0));
        // At the new tempo the clip's start tick lands 200 samples later, which would put
        // the voice 200 samples back in its audio.
        let played = play(
            &mut voices,
            &waveform,
            Block {
                clip_start: 200,
                ..Block::at(480, 100.0)
            },
        );
        assert_eq!(
            (played.read, played.elapsed, played.carried),
            (480.0, 480, true)
        );
    }

    #[test]
    fn tempo_following_audio_carries_its_read_position_and_keeps_its_timeline() {
        for mode in [AudioSampleMode::Resampled, AudioSampleMode::Stretch] {
            let waveform = sine(mode);
            let mut voices = voices();
            // At its own 100 BPM the voice reads a source frame per output frame.
            play(&mut voices, &waveform, Block::at(0, 100.0));
            let played = play(
                &mut voices,
                &waveform,
                Block {
                    clip_start: 3,
                    ..Block::at(480, 120.0)
                },
            );
            // Not 477 frames at 1.2 source frames each: on from frame 480.
            assert_eq!(played.read, 480.0, "{mode:?}");
            assert_eq!(played.elapsed, 477, "{mode:?}");
            assert!(played.carried);
        }
    }

    #[test]
    fn a_jump_takes_the_timeline_position() {
        let waveform = sine(AudioSampleMode::Default);
        let mut voices = voices();
        play(&mut voices, &waveform, Block::at(0, 120.0));
        let played = play(
            &mut voices,
            &waveform,
            Block {
                clip_start: 200,
                continues: false,
                ..Block::at(480, 100.0)
            },
        );
        assert_eq!(
            (played.read, played.elapsed, played.carried),
            (280.0, 280, false)
        );
    }

    #[test]
    fn at_a_steady_tempo_the_timeline_position_is_kept() {
        let waveform = sine(AudioSampleMode::Default);
        let mut voices = voices();
        play(&mut voices, &waveform, Block::at(0, 120.0));
        // The clip moved: the voice follows the edit.
        let played = play(
            &mut voices,
            &waveform,
            Block {
                clip_start: 200,
                ..Block::at(480, 120.0)
            },
        );
        assert_eq!((played.elapsed, played.carried), (280, false));
    }

    #[test]
    fn a_carried_voice_carries_on_once_the_tempo_holds_and_resyncs_on_an_edit() {
        let waveform = sine(AudioSampleMode::Default);
        let mut voices = voices();
        let moved = |start, bpm, clip_start| Block {
            clip_start,
            ..Block::at(start, bpm)
        };
        play(&mut voices, &waveform, moved(0, 120.0, 0));
        play(&mut voices, &waveform, moved(480, 100.0, 200));
        // The tempo holds and the clip stays: still on its own clock, not the timeline's 760.
        let held = play(&mut voices, &waveform, moved(960, 100.0, 200));
        assert_eq!((held.elapsed, held.carried), (960, true));
        // Moving the clip puts it back on the timeline.
        let edited = play(&mut voices, &waveform, moved(1_440, 100.0, 300));
        assert_eq!((edited.elapsed, edited.carried), (1_140, false));
    }

    #[test]
    fn another_waveform_starts_from_the_timeline() {
        let mut voices = voices();
        // Both kept alive, so the second cannot take the first one's place in memory.
        let (first, second) = (
            sine(AudioSampleMode::Default),
            sine(AudioSampleMode::Default),
        );
        play(&mut voices, &first, Block::at(0, 120.0));
        let played = play(
            &mut voices,
            &second,
            Block {
                clip_start: 200,
                ..Block::at(480, 100.0)
            },
        );
        assert!(!played.carried);
    }

    #[test]
    fn audio_at_its_own_speed_ends_on_its_own_clock() {
        let waveform = sine(AudioSampleMode::Default);
        let mut voices = voices();
        let short = |start, bpm, clip_start| Block {
            clip_length: 600,
            clip_start,
            ..Block::at(start, bpm)
        };
        play(&mut voices, &waveform, short(0, 120.0, 0));
        // The timeline would leave 320 samples; the clip has 120 left of its 600.
        let played = play(&mut voices, &waveform, short(480, 100.0, 200));
        assert_eq!((played.elapsed, played.carried), (480, true));
        // Its own clock has passed its end, so it does not play on where the timeline says.
        let after = play_clip(
            &mut voices,
            &waveform,
            ClipId::default(),
            short(960, 90.0, 200),
            true,
        );
        assert_eq!(after, None);
    }

    #[test]
    fn a_voice_that_did_not_render_resumes_from_the_timeline() {
        let waveform = sine(AudioSampleMode::Default);
        let mut voices = voices();
        play_clip(
            &mut voices,
            &waveform,
            ClipId::default(),
            Block::at(0, 120.0),
            false,
        );
        let played = play(
            &mut voices,
            &waveform,
            Block {
                clip_start: 200,
                ..Block::at(480, 100.0)
            },
        );
        assert!(!played.carried);
    }

    #[test]
    fn the_phase_store_never_grows() {
        let waveform = sine(AudioSampleMode::Default);
        let mut voices = voices();
        for index in 0..CLIP_PHASES as u32 + 6 {
            voices.prepare_audio_voice(
                TrackId::default(),
                ClipId::from(index),
                0,
                90_000,
                0,
                ContentClock::samples(0, 90_000),
                &waveform,
                None,
                None,
                NeighbourCrossfade::default(),
                0,
                64,
                RATE,
                120.0,
                false,
            );
        }
        let mut output = vec![0.0; 128];
        render_oneshot_voices(&mut voices.active_oneshots, RATE, &mut output, 2, 120.0);
        voices.clear_oneshots();
        assert_eq!(voices.clip_phases.len(), CLIP_PHASES);
        assert_eq!(voices.clip_phases.capacity(), CLIP_PHASES);
    }

    /// The largest third difference of the left channel of a clip played one block per tempo,
    /// `continues` telling whether blocks follow on: a click shows as a spike, whatever pitch
    /// the tempo plays the sine at.
    fn roughness(mode: AudioSampleMode, continues: bool) -> f32 {
        let waveform = sine(mode);
        let mut voices = voices();
        let mut left = Vec::new();
        let mut start = 0;
        for block in 0..120 {
            let bpm = 100.0 + block as f32 * 0.37;
            let frames = 480;
            let end = start + frames;
            // The timeline at each tempo puts the clip start elsewhere, by rounding.
            let clip_start = block % 2;
            voices.prepare_audio_voice(
                TrackId::default(),
                ClipId::default(),
                clip_start,
                90_000,
                0,
                content(
                    &waveform,
                    &Block {
                        clip_start,
                        ..Block::at(start, bpm)
                    },
                ),
                &waveform,
                None,
                None,
                NeighbourCrossfade::default(),
                start,
                end,
                RATE,
                bpm,
                continues,
            );
            let mut output = vec![0.0; frames as usize * 2];
            let count = voices.active_oneshots.len();
            voices.lease_stretchers(0..count, RATE, bpm, frames as usize);
            render_oneshot_voices(&mut voices.active_oneshots, RATE, &mut output, 2, bpm);
            left.extend(output.chunks(2).map(|frame| frame[0]));
            voices.clear_oneshots();
            voices.stretch_pool.end_block();
            start = end;
        }
        // Past the stretcher's start.
        left[4_800..]
            .windows(4)
            .map(|w| (w[3] - 3.0 * w[2] + 3.0 * w[1] - w[0]).abs())
            .fold(0.0, f32::max)
    }

    #[test]
    fn every_mode_plays_smoothly_through_a_tempo_change_every_block() {
        // A sine at 0.5 and up to 640 Hz has third differences under 0.0005.
        for mode in [
            AudioSampleMode::Default,
            AudioSampleMode::Resampled,
            AudioSampleMode::Stretch,
        ] {
            let carried = roughness(mode, true);
            assert!(carried < 0.002, "{mode:?} clicks: {carried}");
        }
        // Re-deriving each block's position from the timeline is what clicked.
        for mode in [
            AudioSampleMode::Default,
            AudioSampleMode::Resampled,
            AudioSampleMode::Stretch,
        ] {
            let jumped = roughness(mode, false);
            assert!(jumped > 0.005, "{mode:?} did not click: {jumped}");
        }
    }
}
