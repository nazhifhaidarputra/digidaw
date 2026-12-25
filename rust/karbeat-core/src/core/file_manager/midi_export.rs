//! Standard MIDI file (`.mid`) writer.
//!
//! The arrangement is written as it plays: every MIDI track becomes a track of the file, with
//! the notes and controller lanes of its clips at their place on the timeline, in project ticks
//! (960 per quarter note). A first track holds the tempo, with tempo automation as a series of
//! tempo changes, and the time signature. Muted tracks are written too. What MIDI cannot say per
//! note, its fine pitch and pan, is left out.

use std::{fs::write, io, ops::Range, path::Path};

use midly::{
    Format, Header, MetaMessage, MidiMessage, PitchBend, Smf, Timing, Track, TrackEvent,
    TrackEventKind,
    num::{u4, u7, u15, u24, u28},
};

use crate::{
    core::project::{
        ApplicationState, AudioTrack, AutomationLane, AutomationTarget, ClipTimeUnit, DawSource,
        MasterAutomationTarget, ModulationSource, TEMPO_AUTOMATION_MAX_BPM,
        TEMPO_AUTOMATION_MIN_BPM, TickScale, TrackType,
        track::{controller_lane::ControllerTarget, midi::Pattern},
    },
    shared::constants::f64::PPQ,
};

/// Ticks between two tempo changes while tempo automation moves the tempo: a 64th note.
const TEMPO_STEP_TICKS: u64 = 60;
/// Channels tracks take turns on: all but the tenth, which General MIDI reserves for drums.
const CHANNELS: [u8; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15];

/// Why a MIDI file could not be written.
#[derive(Debug, thiserror::Error)]
pub enum MidExportError {
    /// The file could not be written.
    #[error("Could not write the MIDI file: {0}")]
    Io(#[from] io::Error),
    /// No MIDI track plays a note in the exported range.
    #[error("There are no MIDI notes to export")]
    NoNotes,
}

/// Writes the arrangement, or only the ticks of `range`, to the MIDI file at `path`.
pub fn save_mid_file(
    app: &ApplicationState,
    range: Option<Range<u64>>,
    path: impl AsRef<Path>,
) -> Result<(), MidExportError> {
    let bytes = project_to_mid(app, range)?;
    write(path, bytes)?;
    Ok(())
}

/// The arrangement, or only the ticks of `range`, as the bytes of a MIDI file. A range starts
/// the file at its first tick; notes reaching over its edges are cut there.
pub fn project_to_mid(
    app: &ApplicationState,
    range: Option<Range<u64>>,
) -> Result<Vec<u8>, MidExportError> {
    let range = range.unwrap_or(0..u64::MAX);
    let mut tracks: Vec<&AudioTrack> = app
        .tracks
        .values()
        .filter(|track| track.track_type == TrackType::Midi)
        .collect();
    tracks.sort_by_key(|track| track.order_idx);
    let parts: Vec<(&AudioTrack, Vec<PlacedEvent>)> = tracks
        .into_iter()
        .map(|track| (track, track_events(app, track, &range)))
        .filter(|(_, events)| !events.is_empty())
        .collect();
    let end = parts
        .iter()
        .filter_map(|(_, events)| events.last())
        .map(|event| event.tick)
        .max()
        .ok_or(MidExportError::NoNotes)?;

    let timing = Timing::Metrical(u15::new(PPQ as u16));
    let mut smf = Smf::new(Header::new(Format::Parallel, timing));
    smf.tracks.push(conductor_track(app, &range, end));
    for (index, (track, events)) in parts.iter().enumerate() {
        let channel = CHANNELS.iter().copied().cycle().nth(index).unwrap_or(0);
        // Channels repeat on the next port, so more than 15 tracks still stay apart.
        let port = u8::try_from(index.checked_div(CHANNELS.len()).unwrap_or(0)).unwrap_or(0);
        smf.tracks.push(note_track(track, events, channel, port));
    }
    let mut bytes = Vec::new();
    smf.write_std(&mut bytes)?;
    Ok(bytes)
}

/// Something a track plays. Events on one tick are written in the order of the variants: a
/// note ending as the pedal goes down is not held by it, and a new note starts with its
/// controllers set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlacedKind {
    NoteOff {
        key: u8,
    },
    Controller {
        target: ControllerTarget,
        value: i16,
    },
    NoteOn {
        key: u8,
        velocity: u8,
    },
}

impl PlacedKind {
    fn order(self) -> u8 {
        match self {
            Self::NoteOff { .. } => 0,
            Self::Controller { .. } => 1,
            Self::NoteOn { .. } => 2,
        }
    }

    fn message(self) -> MidiMessage {
        match self {
            Self::NoteOff { key } => MidiMessage::NoteOff {
                key: u7::from_int_lossy(key),
                vel: u7::new(0),
            },
            Self::NoteOn { key, velocity } => MidiMessage::NoteOn {
                key: u7::from_int_lossy(key),
                // A note-on with velocity 0 would end the note.
                vel: u7::new(velocity.clamp(1, 127)),
            },
            Self::Controller {
                target: ControllerTarget::PitchBend,
                value,
            } => MidiMessage::PitchBend {
                bend: PitchBend::from_int(value),
            },
            Self::Controller {
                target: ControllerTarget::Control(number),
                value,
            } => MidiMessage::Controller {
                controller: u7::from_int_lossy(number.get()),
                value: u7::from_int_lossy(u8::try_from(value).unwrap_or(0)),
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PlacedEvent {
    tick: u64,
    kind: PlacedKind,
}

/// A pattern on the timeline.
#[derive(Clone, Copy)]
struct PlacedClip<'a> {
    pattern: &'a Pattern,
    start: u64,
    end: u64,
    /// Tick of the pattern at the clip start.
    offset: u64,
}

impl PlacedClip<'_> {
    /// The timeline tick of the pattern tick `tick`, held inside the clip.
    fn place(&self, tick: u64) -> u64 {
        self.start
            .saturating_add(tick.saturating_sub(self.offset))
            .min(self.end)
    }
}

/// The clips of `track` in the order they start.
fn placed_clips<'a>(app: &'a ApplicationState, track: &AudioTrack) -> Vec<PlacedClip<'a>> {
    let scale = TickScale::new(app.transport.bpm, app.audio_config.sample_rate);
    let mut clips: Vec<_> = track
        .clips()
        .iter()
        .filter_map(|id| {
            let clip = app.clips_pool.get(*id)?;
            let Some(DawSource::Midi(pattern)) = &clip.source else {
                return None;
            };
            let (start, length, offset) = match clip.time {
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
            Some(PlacedClip {
                pattern: app.pattern_pool.get(*pattern)?,
                start,
                end: start.saturating_add(length),
                offset,
            })
        })
        .collect();
    clips.sort_by_key(|clip| clip.start);
    clips
}

/// What `track` plays in `range`, in order and counted from the range start. Empty when it
/// plays no note there.
fn track_events(
    app: &ApplicationState,
    track: &AudioTrack,
    range: &Range<u64>,
) -> Vec<PlacedEvent> {
    let clips = placed_clips(app, track);
    let mut events = Vec::new();
    for clip in &clips {
        for note in clip.pattern.notes.iter().filter(|note| !note.mute) {
            let note_end = note.start_tick.saturating_add(note.duration);
            if note_end <= clip.offset {
                continue;
            }
            let start = clip.place(note.start_tick).max(range.start);
            let end = clip.place(note_end).min(range.end);
            if start >= end {
                continue;
            }
            let start = start.saturating_sub(range.start);
            let end = end.saturating_sub(range.start);
            events.push(PlacedEvent {
                tick: start,
                kind: PlacedKind::NoteOn {
                    key: note.key,
                    velocity: note.velocity,
                },
            });
            events.push(PlacedEvent {
                tick: end,
                kind: PlacedKind::NoteOff { key: note.key },
            });
        }
    }
    if events.is_empty() {
        return events;
    }

    let mut targets: Vec<ControllerTarget> = Vec::new();
    for lane in clips.iter().flat_map(|clip| &clip.pattern.controller_lanes) {
        if !targets.contains(&lane.target()) {
            targets.push(lane.target());
        }
    }
    for target in targets {
        events.extend(controller_events(&clips, target, range));
    }
    events.sort_by_key(|event| (event.tick, event.kind.order()));
    events
}

/// The messages that drive `target` through `clips`, following playback: a pedal lifts at the
/// end of its clip, anything else returns to neutral when a clip plays without driving it.
fn controller_events(
    clips: &[PlacedClip<'_>],
    target: ControllerTarget,
    range: &Range<u64>,
) -> Vec<PlacedEvent> {
    let neutral = target.message(target.neutral());
    // Values with their tick; a return to neutral sorts before a new clip's value there.
    let mut values: Vec<(u64, bool, i16)> = Vec::new();
    let mut driven: Vec<Range<u64>> = Vec::new();
    for clip in clips.iter().filter(|clip| clip.start < clip.end) {
        let Some(lane) = clip.pattern.controller_lane(target) else {
            continue;
        };
        driven.push(clip.start..clip.end);
        values.push((clip.start, true, lane.message_at(clip.offset)));
        let content_end = clip
            .offset
            .saturating_add(clip.end.saturating_sub(clip.start));
        values.extend(
            lane.messages(clip.offset..content_end)
                .map(|(tick, value)| (clip.place(tick), true, value)),
        );
    }
    // The first tick from `tick` on that no driving clip covers.
    let free_from = |mut tick: u64| {
        while let Some(covering) = driven
            .iter()
            .find(|part| part.start <= tick && tick < part.end)
        {
            tick = covering.end;
        }
        tick
    };
    if target.holds_notes() {
        for part in &driven {
            let covered = driven
                .iter()
                .any(|other| other.start < part.end && part.end < other.end);
            if !covered {
                values.push((part.end, false, neutral));
            }
        }
    } else {
        for clip in clips {
            let free = free_from(clip.start);
            if free < clip.end {
                values.push((free, false, neutral));
            }
        }
    }
    values.sort_by_key(|(tick, sets, _)| (*tick, *sets));

    let mut events = Vec::new();
    let mut current = neutral;
    let push = |events: &mut Vec<PlacedEvent>, tick: u64, value: i16| {
        events.push(PlacedEvent {
            tick: tick.saturating_sub(range.start),
            kind: PlacedKind::Controller { target, value },
        });
    };
    let first = values.partition_point(|(tick, ..)| *tick <= range.start);
    let (before, inside) = values.split_at(first);
    if let Some((.., value)) = before.last()
        && *value != neutral
    {
        push(&mut events, range.start, *value);
        current = *value;
    }
    for (tick, _, value) in inside {
        if *tick > range.end {
            break;
        }
        if *value != current {
            push(&mut events, *tick, *value);
            current = *value;
        }
    }
    // A file that ends with a held pedal or a bent pitch would leave it on the instrument.
    if current != neutral {
        let last_clip = clips.iter().map(|clip| clip.end).max().unwrap_or(0);
        push(&mut events, last_clip.min(range.end), neutral);
    }
    events
}

/// The enabled automation lane that drives the project tempo.
fn tempo_lane(app: &ApplicationState) -> Option<&AutomationLane> {
    let tempo = AutomationTarget::Master(MasterAutomationTarget::TempoBpm);
    app.modulation_links
        .values()
        .filter(|link| link.prop.target == tempo)
        .find_map(
            |link| match app.modulation_sources.get(link.prop.source_id)? {
                ModulationSource::Automation { lane_id } => app
                    .automation_pool
                    .get(*lane_id)
                    .filter(|lane| lane.enabled && !lane.points.is_empty()),
                _ => None,
            },
        )
}

/// Microseconds per quarter note, how MIDI files store a tempo.
fn quarter_micros(bpm: f32) -> u24 {
    let micros = (60_000_000.0 / f64::from(bpm.max(1.0))).round();
    u24::new((micros as u32).clamp(1, u24::max_value().as_int()))
}

/// Tempo changes from `range`'s start to `end` ticks after it, with ticks from that start.
fn tempo_changes(app: &ApplicationState, range: &Range<u64>, end: u64) -> Vec<(u64, u24)> {
    let Some(lane) = tempo_lane(app) else {
        return vec![(0, quarter_micros(app.transport.bpm))];
    };
    let tempo_at = |tick: u64| {
        let tick = u32::try_from(tick).unwrap_or(u32::MAX);
        let bpm = lane.value_at(tick).map_or(app.transport.bpm, |value| {
            let span = TEMPO_AUTOMATION_MAX_BPM - TEMPO_AUTOMATION_MIN_BPM;
            (value.get() as f32).mul_add(span, TEMPO_AUTOMATION_MIN_BPM)
        });
        quarter_micros(bpm)
    };
    let stop = range.start.saturating_add(end);
    // Points are read too, so a jump lands on its own tick.
    let points = lane
        .points
        .iter()
        .map(|point| u64::from(point.time_ticks))
        .filter(|tick| (range.start..=stop).contains(tick));
    let mut ticks: Vec<u64> = (range.start..=stop)
        .step_by(TEMPO_STEP_TICKS as usize)
        .chain(points)
        .collect();
    ticks.sort_unstable();
    let mut changes: Vec<(u64, u24)> = Vec::new();
    for tick in ticks {
        let tempo = tempo_at(tick);
        if changes.last().is_none_or(|(_, last)| *last != tempo) {
            changes.push((tick.saturating_sub(range.start), tempo));
        }
    }
    changes
}

/// The first track of the file: project name, time signature, and tempo.
fn conductor_track<'a>(app: &'a ApplicationState, range: &Range<u64>, end: u64) -> Track<'a> {
    let mut track = TrackWriter::new(&app.metadata.name);
    let (numerator, denominator) = app.transport.time_signature;
    let power = if denominator.is_power_of_two() {
        u8::try_from(denominator.trailing_zeros()).unwrap_or(2)
    } else {
        2
    };
    track.push(
        0,
        TrackEventKind::Meta(MetaMessage::TimeSignature(numerator.max(1), power, 24, 8)),
    );
    for (tick, tempo) in tempo_changes(app, range, end) {
        track.push(tick, TrackEventKind::Meta(MetaMessage::Tempo(tempo)));
    }
    track.finish()
}

fn note_track<'a>(
    track: &'a AudioTrack,
    events: &[PlacedEvent],
    channel: u8,
    port: u8,
) -> Track<'a> {
    let mut writer = TrackWriter::new(&track.name);
    if port > 0 {
        let port = u7::from_int_lossy(port);
        writer.push(0, TrackEventKind::Meta(MetaMessage::MidiPort(port)));
    }
    for event in events {
        writer.push(
            event.tick,
            TrackEventKind::Midi {
                channel: u4::from_int_lossy(channel),
                message: event.kind.message(),
            },
        );
    }
    writer.finish()
}

/// Builds a track from events at absolute ticks.
struct TrackWriter<'a> {
    track: Track<'a>,
    tick: u64,
}

impl<'a> TrackWriter<'a> {
    fn new(name: &'a str) -> Self {
        let mut writer = Self {
            track: Track::new(),
            tick: 0,
        };
        writer.push(
            0,
            TrackEventKind::Meta(MetaMessage::TrackName(name.as_bytes())),
        );
        writer
    }

    /// Adds an event at `tick`, which must not lie before the last one.
    fn push(&mut self, tick: u64, kind: TrackEventKind<'a>) {
        let maximum = u28::max_value().as_int();
        let mut delta = tick.saturating_sub(self.tick);
        // A pause longer than one delta can hold is spread over empty texts.
        while delta > u64::from(maximum) {
            self.track.push(TrackEvent {
                delta: u28::new(maximum),
                kind: TrackEventKind::Meta(MetaMessage::Text(b"")),
            });
            delta = delta.saturating_sub(u64::from(maximum));
        }
        self.track.push(TrackEvent {
            delta: u28::new(u32::try_from(delta).unwrap_or(maximum)),
            kind,
        });
        self.tick = tick.max(self.tick);
    }

    fn finish(mut self) -> Track<'a> {
        let end = self.tick;
        self.push(end, TrackEventKind::Meta(MetaMessage::EndOfTrack));
        self.track
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test fixtures"
)]
mod tests {
    use super::*;
    use crate::{
        core::{
            file_manager::midi::{MidiFileTrack, parse_mid},
            project::{
                AutomationPoint, Clip, ModulationLink, ModulationLinkForOrderedLaneView,
                track::controller_lane::{ControllerPoint, ControllerShape},
            },
        },
        shared::id::{PatternId, TrackId},
    };
    use karbeat_utils::{
        color::Color,
        types::{NormalizedF32, NormalizedF64},
    };

    fn project() -> ApplicationState {
        let mut app = ApplicationState::default();
        app.transport.bpm = 120.0;
        app
    }

    fn track(app: &mut ApplicationState, name: &str, order: usize) -> TrackId {
        app.tracks.insert_with_key(|id| {
            let color = Color::new_from_rgb(0, 0, 0);
            let mut track = AudioTrack::new(id, name, color, TrackType::Midi);
            track.order_idx = order;
            track
        })
    }

    /// A one-bar pattern of `notes` as start, length, key.
    fn pattern(app: &mut ApplicationState, notes: &[(u64, u64, u8)]) -> PatternId {
        let id = app.pattern_pool.insert_with_key(|id| Pattern {
            id,
            length_ticks: 3_840,
            ..Pattern::default()
        });
        for (start, length, key) in notes {
            app.pattern_pool[id]
                .add_note(*key, *start, Some(*length))
                .unwrap();
        }
        id
    }

    fn clip(
        app: &mut ApplicationState,
        track: TrackId,
        pattern: PatternId,
        (start, length, offset): (u32, u32, u32),
    ) {
        let id = app.clips_pool.insert_with_key(|id| Clip {
            id,
            source: Some(DawSource::Midi(pattern)),
            time: ClipTimeUnit::Ticks {
                start_time: start,
                loop_length: length,
                offset_start: offset,
            },
            ..Clip::default()
        });
        app.tracks[track].clips.push(id);
    }

    fn lane(
        app: &mut ApplicationState,
        pattern: PatternId,
        target: ControllerTarget,
        points: &[(u64, f32)],
    ) {
        let points = points
            .iter()
            .map(|(tick, value)| ControllerPoint {
                tick: *tick,
                value: NormalizedF32::new(*value),
                shape: ControllerShape::Hold,
            })
            .collect();
        app.set_controller_lane(pattern, target, points).unwrap();
    }

    fn notes(track: &MidiFileTrack) -> Vec<(u64, u64, u8)> {
        track
            .notes
            .iter()
            .map(|note| (note.start_tick, note.duration, note.key))
            .collect()
    }

    fn points(track: &MidiFileTrack, target: ControllerTarget) -> Vec<(u64, i16)> {
        track
            .controller_lanes
            .iter()
            .filter(|lane| lane.target() == target)
            .flat_map(|lane| lane.points())
            .map(|point| (point.tick, target.message(point.value)))
            .collect()
    }

    #[test]
    fn an_exported_arrangement_reads_back_as_it_plays() {
        let mut app = project();
        app.transport.time_signature = (3, 4);
        let bass = track(&mut app, "Bass", 1);
        let lead = track(&mut app, "Lead", 0);
        track(&mut app, "Unused", 2);
        let riff = pattern(&mut app, &[(0, 480, 60), (960, 1_920, 64)]);
        clip(&mut app, lead, riff, (3_840, 3_840, 0));
        // Cut on both sides: the first note is gone, the second loses its start and end.
        clip(&mut app, bass, riff, (0, 960, 1_440));

        let file = parse_mid(&project_to_mid(&app, None).unwrap()).unwrap();
        assert_eq!(file.time_signature, Some((3, 4)));
        assert!((file.bpm.unwrap() - 120.0).abs() < 0.01);
        assert_eq!(file.tracks.len(), 2);
        assert_eq!(
            [&file.tracks[0].name, &file.tracks[1].name],
            ["Lead", "Bass"]
        );
        assert_ne!(file.tracks[0].channel, file.tracks[1].channel);
        assert_eq!(
            notes(&file.tracks[0]),
            [(3_840, 480, 60), (4_800, 1_920, 64)]
        );
        assert_eq!(notes(&file.tracks[1]), [(0, 960, 64)]);
    }

    #[test]
    fn controllers_follow_playback_between_clips() {
        let mut app = project();
        let keys = track(&mut app, "Keys", 0);
        let held = pattern(&mut app, &[(0, 960, 60)]);
        lane(&mut app, held, ControllerTarget::SUSTAIN, &[(0, 1.0)]);
        lane(&mut app, held, ControllerTarget::PitchBend, &[(480, 1.0)]);
        let plain = pattern(&mut app, &[(0, 960, 62)]);
        clip(&mut app, keys, held, (0, 3_840, 0));
        clip(&mut app, keys, held, (3_840, 3_840, 0));
        clip(&mut app, keys, plain, (9_600, 3_840, 0));

        let file = parse_mid(&project_to_mid(&app, None).unwrap()).unwrap();
        // The pedal lifts and goes down again where the clips meet; the reader keeps the last
        // of two values on one tick, so it shows as held until the second clip ends.
        assert_eq!(
            points(&file.tracks[0], ControllerTarget::SUSTAIN),
            [(0, 127), (3_840, 127), (7_680, 0)]
        );
        // The bend stays until a clip plays without it.
        assert_eq!(
            points(&file.tracks[0], ControllerTarget::PitchBend),
            [(480, 8_191), (3_840, 0), (4_320, 8_191), (9_600, 0)]
        );
    }

    #[test]
    fn a_range_cuts_notes_and_starts_with_the_controllers_in_effect() {
        let mut app = project();
        let keys = track(&mut app, "Keys", 0);
        let part = pattern(&mut app, &[(0, 1_920, 60), (2_880, 960, 64)]);
        lane(&mut app, part, ControllerTarget::SUSTAIN, &[(0, 1.0)]);
        clip(&mut app, keys, part, (0, 3_840, 0));

        let file = parse_mid(&project_to_mid(&app, Some(960..3_360)).unwrap()).unwrap();
        assert_eq!(notes(&file.tracks[0]), [(0, 960, 60), (1_920, 480, 64)]);
        assert_eq!(
            points(&file.tracks[0], ControllerTarget::SUSTAIN),
            [(0, 127), (2_400, 0)]
        );
        assert!(matches!(
            project_to_mid(&app, Some(7_680..9_600)),
            Err(MidExportError::NoNotes)
        ));
    }

    #[test]
    fn tempo_automation_becomes_tempo_changes() {
        let mut app = project();
        let keys = track(&mut app, "Keys", 0);
        let part = pattern(&mut app, &[(0, 3_840, 60)]);
        clip(&mut app, keys, part, (0, 3_840, 0));
        let span = f64::from(TEMPO_AUTOMATION_MAX_BPM - TEMPO_AUTOMATION_MIN_BPM);
        let normalized =
            |bpm: f64| NormalizedF64::new((bpm - f64::from(TEMPO_AUTOMATION_MIN_BPM)) / span);
        let lane_id = app
            .automation_pool
            .insert_with_key(|id| AutomationLane::new(id, "Tempo", normalized(120.0)));
        for (tick, bpm) in [(0, 100.0), (1_920, 100.0), (1_920, 200.0)] {
            app.automation_pool[lane_id].add_point(AutomationPoint::new(tick, normalized(bpm)));
        }
        let source_id = app
            .modulation_sources
            .insert(ModulationSource::Automation { lane_id });
        app.modulation_links
            .insert_with_key(|id| ModulationLinkForOrderedLaneView {
                order_idx: 0,
                prop: ModulationLink {
                    id,
                    source_id,
                    target: AutomationTarget::Master(MasterAutomationTarget::TempoBpm),
                    depth: 1.0,
                    base_value: 0.0,
                },
            });

        let changes = tempo_changes(&app, &(0..u64::MAX), 3_840);
        let bpm: Vec<(u64, f64)> = changes
            .iter()
            .map(|(tick, micros)| (*tick, (60_000_000.0 / f64::from(micros.as_int())).round()))
            .collect();
        assert_eq!(bpm, [(0, 100.0), (1_920, 200.0)]);

        app.automation_pool[lane_id].enabled = false;
        assert_eq!(
            tempo_changes(&app, &(0..u64::MAX), 3_840),
            [(0, u24::new(500_000))]
        );
    }
}
