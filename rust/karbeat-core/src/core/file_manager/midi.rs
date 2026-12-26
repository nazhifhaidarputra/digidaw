//! Standard MIDI file (`.mid`) reader.
//!
//! Every channel of every track that plays notes becomes one [`MidiFileTrack`], with its notes
//! in project ticks (960 per quarter note), ready to become a pattern. Its control changes and
//! pitch bends become controller lanes. Tempo and time signature are reported, not applied;
//! programs, banks, and registered parameters, such as the pitch bend range, are not read.

use std::{array::from_fn, collections::VecDeque, fs::read, io, mem::take, path::Path};

use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};

use crate::{
    core::project::{
        Note,
        track::controller_lane::{
            ControllerLane, ControllerNumber, ControllerPoint, ControllerShape, ControllerTarget,
        },
    },
    shared::{constants::f64::PPQ, id::NoteId},
};

/// Tempo of a file that sets none, in BPM, as the MIDI standard defines.
const DEFAULT_BPM: f64 = 120.0;

/// Why a MIDI file could not be read.
#[derive(Debug, thiserror::Error)]
pub enum MidLoaderError {
    /// The file could not be read.
    #[error("Could not read the MIDI file: {0}")]
    FileNotFound(#[from] io::Error),
    /// The file is not a valid Standard MIDI File.
    #[error("Not a valid MIDI file: {0}")]
    InvalidFile(#[from] midly::Error),
    /// The file is valid but plays no notes.
    #[error("The MIDI file contains no notes")]
    NoNotes,
}

/// The notes one channel of one track of a MIDI file plays.
#[derive(Clone, Debug)]
pub struct MidiFileTrack {
    /// Track name from the file, with the channel when the track plays several.
    pub name: String,
    /// MIDI channel, from 0.
    pub channel: u8,
    /// Notes in project ticks from the start of the file, sorted by start.
    pub notes: Vec<Note>,
    /// Controllers the channel moves away from their neutral value.
    pub controller_lanes: Vec<ControllerLane>,
}

impl MidiFileTrack {
    /// Tick where the last note ends.
    pub fn end_tick(&self) -> u64 {
        self.notes
            .iter()
            .map(|note| note.start_tick.saturating_add(note.duration))
            .max()
            .unwrap_or(0)
    }
}

/// What a MIDI file plays.
#[derive(Clone, Debug)]
pub struct MidiFile {
    /// Tracks in file order, one per channel a track plays notes on.
    pub tracks: Vec<MidiFileTrack>,
    /// Tempo at the start of the file, in BPM.
    pub bpm: Option<f32>,
    /// Time signature at the start of the file, as numerator and denominator.
    pub time_signature: Option<(u8, u8)>,
}

/// Reads the MIDI file at `path`.
pub fn load_mid_file(path: impl AsRef<Path>) -> Result<MidiFile, MidLoaderError> {
    parse_mid(&read(path)?)
}

/// Converts file ticks to project ticks.
#[derive(Clone, Copy)]
enum TickScale {
    /// File ticks per quarter note.
    Metrical(u64),
    /// File ticks per second, at the start tempo.
    Timecode { ticks_per_second: f64, bpm: f64 },
}

impl TickScale {
    fn project_ticks(self, ticks: u64) -> u64 {
        let ppq = PPQ as u64;
        match self {
            Self::Metrical(per_quarter) => {
                let per_quarter = u128::from(per_quarter.max(1));
                // Rounded to the nearest project tick, in u128 so long files cannot overflow.
                let scaled = u128::from(ticks)
                    .saturating_mul(u128::from(ppq))
                    .saturating_add(per_quarter >> 1)
                    .checked_div(per_quarter)
                    .unwrap_or_default();
                u64::try_from(scaled).unwrap_or(u64::MAX)
            }
            Self::Timecode {
                ticks_per_second,
                bpm,
            } => (ticks as f64 / ticks_per_second * bpm / 60.0 * PPQ).round() as u64,
        }
    }
}

/// Notes of one channel being collected.
struct ChannelNotes {
    channel: u8,
    notes: Vec<Note>,
    /// Start tick and velocity of the sounding notes, per key, oldest first.
    sounding: [VecDeque<(u64, u8)>; 128],
    /// Values each controller is set to, in time order.
    controllers: Vec<(ControllerTarget, Vec<ControllerPoint>)>,
}

impl ChannelNotes {
    fn new(channel: u8) -> Self {
        Self {
            channel,
            notes: Vec::new(),
            sounding: from_fn(|_| VecDeque::new()),
            controllers: Vec::new(),
        }
    }

    /// Sets `target` to the MIDI value `message` from `tick` on.
    fn control(&mut self, target: ControllerTarget, tick: u64, message: i16) {
        let point = ControllerPoint {
            tick,
            value: target.value_of(message),
            shape: ControllerShape::Hold,
        };
        match self
            .controllers
            .iter_mut()
            .find(|(existing, _)| *existing == target)
        {
            Some((_, points)) => {
                if points.last().is_none_or(|last| last.value != point.value) {
                    points.push(point);
                }
            }
            None => self.controllers.push((target, vec![point])),
        }
    }

    /// The controllers as lanes. Files often set every controller to its neutral value at the
    /// start; a controller that never leaves it gets no lane.
    fn take_lanes(&mut self) -> Vec<ControllerLane> {
        take(&mut self.controllers)
            .into_iter()
            .filter(|(target, points)| {
                let neutral = target.message(target.neutral());
                points
                    .iter()
                    .any(|point| target.message(point.value) != neutral)
            })
            .map(|(target, points)| ControllerLane::new(target, points))
            .collect()
    }

    fn start(&mut self, key: u8, tick: u64, velocity: u8) {
        if let Some(sounding) = self.sounding.get_mut(usize::from(key)) {
            sounding.push_back((tick, velocity));
        }
    }

    /// Ends the oldest sounding note of `key`.
    fn end(&mut self, key: u8, tick: u64) {
        let Some((start, velocity)) = self
            .sounding
            .get_mut(usize::from(key))
            .and_then(VecDeque::pop_front)
        else {
            return;
        };
        self.notes.push(Note {
            id: NoteId::default(),
            start_tick: start,
            // A note-off on the note-on's tick still sounds.
            duration: tick.saturating_sub(start).max(1),
            key,
            velocity,
            probability: 1.0,
            micro_offset: 0,
            mute: false,
            pan: 0.0,
            pitch: 0.0,
        });
    }

    /// Ends every note still sounding at `tick`.
    fn end_all(&mut self, tick: u64) {
        for key in 0..=127 {
            while self
                .sounding
                .get(usize::from(key))
                .is_some_and(|sounding| !sounding.is_empty())
            {
                self.end(key, tick);
            }
        }
    }
}

/// The lane a control change is read into, or `None` for one that is not a playable controller.
fn lane_target(controller: u8) -> Option<ControllerTarget> {
    ControllerNumber::try_from(controller)
        .ok()
        .map(ControllerTarget::Control)
        .filter(|target| recorded_lane_target(*target))
}

/// Whether `target` gets a lane when it is read from a file or recorded live. Bank selection and
/// registered parameter numbers with their data only make sense as sequences of messages.
pub fn recorded_lane_target(target: ControllerTarget) -> bool {
    !matches!(target, ControllerTarget::Control(number)
        if matches!(number.get(), 0 | 6 | 32 | 38 | 96..=101))
}

/// Reads a MIDI file from its bytes.
pub fn parse_mid(bytes: &[u8]) -> Result<MidiFile, MidLoaderError> {
    let smf = Smf::parse(bytes)?;

    let mut bpm = None;
    let mut time_signature = None;
    for event in smf.tracks.iter().flatten() {
        match event.kind {
            TrackEventKind::Meta(MetaMessage::Tempo(micros)) if bpm.is_none() => {
                let micros = micros.as_int();
                if micros > 0 {
                    bpm = Some(60_000_000.0 / f64::from(micros));
                }
            }
            TrackEventKind::Meta(MetaMessage::TimeSignature(numerator, power, ..))
                if time_signature.is_none() =>
            {
                time_signature = Some((numerator, 2_u8.checked_pow(u32::from(power)).unwrap_or(4)));
            }
            _ => {}
        }
    }

    let scale = match smf.header.timing {
        Timing::Metrical(per_quarter) => TickScale::Metrical(u64::from(per_quarter.as_int())),
        Timing::Timecode(fps, subframes) => TickScale::Timecode {
            ticks_per_second: f64::from(fps.as_f32()) * f64::from(subframes.max(1)),
            bpm: bpm.unwrap_or(DEFAULT_BPM),
        },
    };

    let mut tracks = Vec::new();
    for (index, events) in smf.tracks.iter().enumerate() {
        let mut name = None;
        let mut channels: Vec<ChannelNotes> = Vec::new();
        let mut file_tick = 0_u64;
        for event in events {
            file_tick = file_tick.saturating_add(u64::from(event.delta.as_int()));
            let tick = scale.project_ticks(file_tick);
            match event.kind {
                TrackEventKind::Meta(MetaMessage::TrackName(text))
                | TrackEventKind::Meta(MetaMessage::InstrumentName(text))
                    if name.is_none() =>
                {
                    let text = String::from_utf8_lossy(text).trim().to_owned();
                    if !text.is_empty() {
                        name = Some(text);
                    }
                }
                TrackEventKind::Midi { channel, message } => {
                    let channel = channel.as_int();
                    let position = channels
                        .iter()
                        .position(|notes| notes.channel == channel)
                        .unwrap_or_else(|| {
                            channels.push(ChannelNotes::new(channel));
                            channels.len().saturating_sub(1)
                        });
                    let Some(notes) = channels.get_mut(position) else {
                        continue;
                    };
                    match message {
                        MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                            notes.start(key.as_int(), tick, vel.as_int());
                        }
                        MidiMessage::NoteOn { key, .. } | MidiMessage::NoteOff { key, .. } => {
                            notes.end(key.as_int(), tick);
                        }
                        MidiMessage::Controller { controller, value } => {
                            if let Some(target) = lane_target(controller.as_int()) {
                                notes.control(target, tick, i16::from(value.as_int()));
                            }
                        }
                        MidiMessage::PitchBend { bend } => {
                            notes.control(ControllerTarget::PitchBend, tick, bend.as_int());
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }

        let end = scale.project_ticks(file_tick);
        channels.retain_mut(|notes| {
            notes.end_all(end);
            !notes.notes.is_empty()
        });
        let several = channels.len() > 1;
        let base = name.unwrap_or_else(|| format!("Track {}", index.saturating_add(1)));
        for mut notes in channels {
            notes.notes.sort();
            tracks.push(MidiFileTrack {
                name: if several {
                    format!("{base} (Ch. {})", notes.channel.saturating_add(1))
                } else {
                    base.clone()
                },
                channel: notes.channel,
                controller_lanes: notes.take_lanes(),
                notes: notes.notes,
            });
        }
    }

    if tracks.is_empty() {
        return Err(MidLoaderError::NoNotes);
    }
    Ok(MidiFile {
        tracks,
        bpm: bpm.map(|bpm| bpm as f32),
        time_signature,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test fixtures")]
mod tests {
    use super::*;
    use midly::{
        Format, Header, MetaMessage, PitchBend, Track, TrackEvent,
        num::{u4, u7, u15, u24, u28},
    };

    fn event(delta: u32, kind: TrackEventKind<'static>) -> TrackEvent<'static> {
        TrackEvent {
            delta: u28::new(delta),
            kind,
        }
    }

    fn note(delta: u32, channel: u8, key: u8, velocity: u8) -> TrackEvent<'static> {
        event(
            delta,
            TrackEventKind::Midi {
                channel: u4::new(channel),
                message: MidiMessage::NoteOn {
                    key: u7::new(key),
                    vel: u7::new(velocity),
                },
            },
        )
    }

    fn note_off(delta: u32, channel: u8, key: u8) -> TrackEvent<'static> {
        event(
            delta,
            TrackEventKind::Midi {
                channel: u4::new(channel),
                message: MidiMessage::NoteOff {
                    key: u7::new(key),
                    vel: u7::new(0),
                },
            },
        )
    }

    fn channel_event(delta: u32, message: MidiMessage) -> TrackEvent<'static> {
        event(
            delta,
            TrackEventKind::Midi {
                channel: u4::new(0),
                message,
            },
        )
    }

    fn controller(delta: u32, controller: u8, value: u8) -> TrackEvent<'static> {
        channel_event(
            delta,
            MidiMessage::Controller {
                controller: u7::new(controller),
                value: u7::new(value),
            },
        )
    }

    fn end() -> TrackEvent<'static> {
        event(0, TrackEventKind::Meta(MetaMessage::EndOfTrack))
    }

    fn write(format: Format, per_quarter: u16, tracks: Vec<Track<'static>>) -> Vec<u8> {
        let mut smf = Smf::new(Header::new(format, Timing::Metrical(u15::new(per_quarter))));
        smf.tracks = tracks;
        let mut bytes = Vec::new();
        smf.write_std(&mut bytes).unwrap();
        bytes
    }

    fn summary(track: &MidiFileTrack) -> Vec<(u64, u64, u8, u8)> {
        track
            .notes
            .iter()
            .map(|note| (note.start_tick, note.duration, note.key, note.velocity))
            .collect()
    }

    #[test]
    fn reads_tracks_tempo_and_meter_in_project_ticks() {
        let conductor = vec![
            event(
                0,
                TrackEventKind::Meta(MetaMessage::Tempo(u24::new(500_000 * 120 / 90))),
            ),
            event(
                0,
                TrackEventKind::Meta(MetaMessage::TimeSignature(3, 2, 24, 8)),
            ),
            end(),
        ];
        let piano = vec![
            event(0, TrackEventKind::Meta(MetaMessage::TrackName(b"Piano"))),
            note(0, 0, 60, 100),
            note(0, 0, 64, 90),
            // A note-on with velocity 0 is a note-off.
            note(480, 0, 60, 0),
            note_off(0, 0, 64),
            note(240, 0, 67, 80),
            note_off(240, 0, 67),
            end(),
        ];
        let file = parse_mid(&write(Format::Parallel, 480, vec![conductor, piano])).unwrap();

        assert_eq!(file.time_signature, Some((3, 4)));
        assert!((file.bpm.unwrap() - 90.0).abs() < 0.01);
        assert_eq!(file.tracks.len(), 1);
        let piano = &file.tracks[0];
        assert_eq!(piano.name, "Piano");
        // 480 ticks per quarter in the file are 960 in the project.
        assert_eq!(
            summary(piano),
            [(0, 960, 60, 100), (0, 960, 64, 90), (1_440, 480, 67, 80)]
        );
        assert_eq!(piano.end_tick(), 1_920);
    }

    #[test]
    fn splits_a_track_by_channel_and_closes_hanging_notes() {
        let track = vec![
            note(0, 0, 60, 100),
            note(0, 9, 36, 127),
            note_off(96, 9, 36),
            // Overlapping notes on one key end in the order they started.
            note(0, 0, 60, 50),
            note_off(96, 0, 60),
            event(192, TrackEventKind::Meta(MetaMessage::EndOfTrack)),
        ];
        let file = parse_mid(&write(Format::SingleTrack, 96, vec![track])).unwrap();

        assert_eq!(file.bpm, None);
        let names: Vec<_> = file
            .tracks
            .iter()
            .map(|track| track.name.as_str())
            .collect();
        assert_eq!(names, ["Track 1 (Ch. 1)", "Track 1 (Ch. 10)"]);
        assert_eq!(file.tracks[1].channel, 9);
        assert_eq!(summary(&file.tracks[1]), [(0, 960, 36, 127)]);
        // The second note on key 60 never ends, so it lasts to the end of the track.
        assert_eq!(
            summary(&file.tracks[0]),
            [(0, 1_920, 60, 100), (960, 2_880, 60, 50)]
        );
    }

    #[test]
    fn reads_controllers_into_lanes() {
        let bend = |delta, value| {
            channel_event(
                delta,
                MidiMessage::PitchBend {
                    bend: PitchBend::from_int(value),
                },
            )
        };
        let track = vec![
            // Bank, bend range, and a centered pan: nothing to play.
            controller(0, 0, 1),
            controller(0, 101, 0),
            controller(0, 6, 12),
            controller(0, 10, 64),
            controller(0, 64, 127),
            note(0, 0, 60, 100),
            bend(48, 4_096),
            // The same value again adds no point.
            bend(0, 4_096),
            bend(48, 0),
            controller(0, 64, 0),
            note_off(0, 0, 60),
            // "All notes off" is a channel mode message.
            controller(0, 123, 0),
            end(),
        ];
        let file = parse_mid(&write(Format::SingleTrack, 96, vec![track])).unwrap();

        let lanes: Vec<_> = file.tracks[0]
            .controller_lanes
            .iter()
            .map(|lane| {
                let points: Vec<_> = lane
                    .points()
                    .iter()
                    .map(|point| (point.tick, lane.target().message(point.value)))
                    .collect();
                (lane.target(), points)
            })
            .collect();
        assert_eq!(
            lanes,
            [
                (ControllerTarget::SUSTAIN, vec![(0, 127), (960, 0)]),
                (ControllerTarget::PitchBend, vec![(480, 4_096), (960, 0)]),
            ]
        );
    }

    #[test]
    fn rejects_files_without_notes_or_midi_data() {
        let empty = write(Format::SingleTrack, 96, vec![vec![end()]]);
        assert!(matches!(parse_mid(&empty), Err(MidLoaderError::NoNotes)));
        assert!(matches!(
            parse_mid(b"not a midi file"),
            Err(MidLoaderError::InvalidFile(_))
        ));
        assert!(matches!(
            load_mid_file("/nonexistent/song.mid"),
            Err(MidLoaderError::FileNotFound(_))
        ));
    }
}
