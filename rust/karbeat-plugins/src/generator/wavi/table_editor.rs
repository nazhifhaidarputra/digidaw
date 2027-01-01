//! Changes to the wavetables of the user: drawing, formulas, harmonics, and recordings.

#![allow(
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "frames are checked before they are changed, and lags stay below the window's length"
)]

use std::{
    error::Error,
    fmt::{Display, Formatter, Result as FormatResult},
};

use karbeat_dsp::wavetable::{BuiltinTable, FRAME_SIZE, MAX_FRAMES, Wavetable, with_harmonics};
use karbeat_plugin_types::EnumParam;

use super::{
    formula::{Formula, FormulaError},
    patch::TableData,
};

/// Harmonics the editor shows and changes.
pub const EDITED_HARMONICS: usize = 128;

/// Lengths of a cycle that detection looks for, in samples.
const SHORTEST_CYCLE: usize = 24;
const LONGEST_CYCLE: usize = 2_048;

/// Samples compared with each other to find the length of a cycle.
const DETECTION_WINDOW: usize = 4_096;

/// One change to a table.
#[derive(Clone, Debug, PartialEq)]
pub enum TableEdit {
    /// Replaces the wave of a frame with [`FRAME_SIZE`] samples.
    Draw {
        frame: usize,
        samples: Vec<f32>,
    },
    /// Calculates one frame, or the whole table for `None`.
    Formula {
        frame: Option<usize>,
        text: String,
    },
    /// Sets the amplitudes of a frame's first harmonics.
    Harmonics {
        frame: usize,
        amplitudes: Vec<f32>,
    },
    /// Adds a copy of a frame after it.
    Duplicate {
        frame: usize,
    },
    Remove {
        frame: usize,
    },
    Move {
        from: usize,
        to: usize,
    },
}

/// Why a table could not be changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableError {
    MissingFrame,
    WrongLength,
    /// The table has [`MAX_FRAMES`] frames already.
    Full,
    /// A table keeps at least one frame.
    LastFrame,
    Formula(FormulaError),
    /// The recording has no sound.
    Silent,
}

impl Display for TableError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        match self {
            Self::MissingFrame => write!(formatter, "This frame does not exist"),
            Self::WrongLength => write!(formatter, "A frame has {FRAME_SIZE} samples"),
            Self::Full => write!(formatter, "A table has at most {MAX_FRAMES} frames"),
            Self::LastFrame => write!(formatter, "A table needs at least one frame"),
            Self::Formula(FormulaError::Empty) => write!(formatter, "Enter a formula"),
            Self::Formula(FormulaError::TooLong) => write!(formatter, "The formula is too long"),
            Self::Formula(FormulaError::TooDeep) => {
                write!(formatter, "The formula has too many nested brackets")
            }
            Self::Formula(FormulaError::Incomplete) => {
                write!(formatter, "The formula ends too early")
            }
            Self::Formula(FormulaError::Unexpected(place)) => {
                write!(formatter, "Character {place} does not belong there")
            }
            Self::Formula(FormulaError::UnknownName(name)) => {
                write!(formatter, "\"{name}\" is not a known function or variable")
            }
            Self::Silent => write!(formatter, "The audio file is silent"),
        }
    }
}

impl Error for TableError {}

impl From<FormulaError> for TableError {
    fn from(error: FormulaError) -> Self {
        Self::Formula(error)
    }
}

/// Frames of a playable table in a row.
fn samples_of(table: &Wavetable) -> Vec<f32> {
    (0..table.frames())
        .flat_map(|frame| table.frame(frame))
        .copied()
        .collect()
}

/// An editable copy of a built-in table.
pub fn copy_of(table: BuiltinTable) -> TableData {
    let name = BuiltinTable::variants()
        .get(table.to_index())
        .map(ToString::to_string)
        .unwrap_or_default();
    TableData::new(&name, &samples_of(&table.build()))
}

/// Applies `edit` to `table`.
pub fn edit(table: &TableData, edit: &TableEdit) -> Result<TableData, TableError> {
    let mut samples = table.samples();
    let count = samples.len() / FRAME_SIZE;
    let place = |frame: usize| {
        (frame < count)
            .then_some(frame * FRAME_SIZE..(frame + 1) * FRAME_SIZE)
            .ok_or(TableError::MissingFrame)
    };
    match edit {
        TableEdit::Draw {
            frame,
            samples: drawn,
        } => {
            if drawn.len() != FRAME_SIZE {
                return Err(TableError::WrongLength);
            }
            samples[place(*frame)?].copy_from_slice(drawn);
        }
        TableEdit::Formula { frame, text } => {
            let formula = Formula::parse(text)?;
            let frames = match frame {
                Some(frame) => {
                    place(*frame)?;
                    *frame..*frame + 1
                }
                None => 0..count,
            };
            for frame in frames {
                let along = frame as f64 / count.saturating_sub(1).max(1) as f64;
                let wave = calculate(&formula, along);
                samples[place(frame)?].copy_from_slice(&wave);
            }
        }
        TableEdit::Harmonics { frame, amplitudes } => {
            let place = place(*frame)?;
            let kept = &amplitudes[..amplitudes.len().min(EDITED_HARMONICS)];
            let mut wave = with_harmonics(&samples[place.clone()], kept);
            limit(&mut wave);
            samples[place].copy_from_slice(&wave);
        }
        TableEdit::Duplicate { frame } => {
            if count >= MAX_FRAMES {
                return Err(TableError::Full);
            }
            let place = place(*frame)?;
            let copy = samples[place.clone()].to_vec();
            samples.splice(place.end..place.end, copy);
        }
        TableEdit::Remove { frame } => {
            let place = place(*frame)?;
            if count == 1 {
                return Err(TableError::LastFrame);
            }
            samples.drain(place);
        }
        TableEdit::Move { from, to } => {
            place(*to)?;
            let moved: Vec<f32> = samples.drain(place(*from)?).collect();
            let start = to * FRAME_SIZE;
            samples.splice(start..start, moved);
        }
    }
    Ok(TableData::new(&table.name, &samples))
}

/// One frame of a formula. A wave outside of -1.0 to 1.0 is made quieter, not cut off.
fn calculate(formula: &Formula, along: f64) -> Vec<f32> {
    let mut wave: Vec<f32> = (0..FRAME_SIZE)
        .map(|index| {
            let value = formula.value(index as f64 / FRAME_SIZE as f64, along) as f32;
            if value.is_finite() { value } else { 0.0 }
        })
        .collect();
    limit(&mut wave);
    wave
}

/// Makes a wave quieter when it goes beyond -1.0 or 1.0.
fn limit(wave: &mut [f32]) {
    let peak = peak(wave);
    if peak > 1.0 {
        wave.iter_mut().for_each(|sample| *sample /= peak);
    }
}

fn peak(samples: &[f32]) -> f32 {
    samples
        .iter()
        .fold(0.0, |peak, sample| peak.max(sample.abs()))
}

/// Cuts a recording into the frames of a table. `cycle` is the length of one frame in samples;
/// without it, the length is taken from the file's length or from the pitch of the sound.
pub fn from_recording(
    name: &str,
    samples: &[f32],
    channels: usize,
    cycle: Option<usize>,
) -> Result<TableData, TableError> {
    let channels = channels.max(1);
    let mono: Vec<f32> = samples
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .map(|sample| if sample.is_finite() { sample } else { 0.0 })
        .collect();
    if peak(&mono) < 1.0e-4 {
        return Err(TableError::Silent);
    }

    let length = mono.len();
    let whole_table = length.is_multiple_of(FRAME_SIZE) && length / FRAME_SIZE <= MAX_FRAMES;
    let period = match cycle {
        Some(cycle) => cycle.clamp(2, length.max(2)) as f64,
        None if whole_table => FRAME_SIZE as f64,
        None if length <= LONGEST_CYCLE => length as f64,
        None => detect_cycle(&mono),
    };

    let cycles = ((length as f64 / period) as usize).max(1);
    let kept = cycles.min(MAX_FRAMES);
    let size = period.round() as usize;
    let mut table = Vec::with_capacity(kept * FRAME_SIZE);
    for index in 0..kept {
        // Of a long recording, evenly spaced cycles are taken.
        let chosen = index * cycles / kept;
        let start = (chosen as f64 * period).round() as usize;
        let end = (start + size).min(length);
        let Ok(frame) = Wavetable::from_samples(&mono[start.min(end)..end], size) else {
            continue;
        };
        table.extend_from_slice(frame.frame(0));
    }
    Ok(TableData::new(name, &table))
}

/// Length of one cycle at the loudest place of a recording, from how well the sound matches
/// itself a little later. Cycles rarely last a whole number of samples, and rounding would make
/// the wave drift from frame to frame.
fn detect_cycle(samples: &[f32]) -> f64 {
    let longest = LONGEST_CYCLE.min(samples.len() / 2);
    let window = DETECTION_WINDOW.min(samples.len() - longest);
    let last_start = samples.len() - longest - window;
    let loudest = samples
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.abs().total_cmp(&b.abs()))
        .map_or(0, |(index, _)| index);
    let start = loudest.min(last_start);
    let first = &samples[start..start + window];

    let likeness = |lag: usize| {
        let second = &samples[start + lag..start + lag + window];
        let (mut product, mut energy) = (0.0_f32, 1.0e-9_f32);
        for (a, b) in first.iter().zip(second) {
            product += a * b;
            energy += a * a + b * b;
        }
        2.0 * product / energy
    };
    let likenesses: Vec<f32> = (0..=longest).map(likeness).collect();

    // Everything is alike at tiny distances, so the search starts after the first dip.
    let dip = likenesses
        .iter()
        .position(|value| *value < 0.0)
        .unwrap_or(SHORTEST_CYCLE)
        .max(SHORTEST_CYCLE);
    let best = likenesses
        .iter()
        .skip(dip)
        .fold(0.0_f32, |best, value| best.max(*value));
    let is_peak = |lag: &usize| {
        let value = likenesses[*lag];
        let next = likenesses.get(lag + 1).copied().unwrap_or(-1.0);
        value >= 0.95 * best && value >= likenesses[lag - 1] && value >= next
    };
    // Two cycles are as alike as one, so the shortest good match counts.
    (dip..=longest)
        .find(is_peak)
        .filter(|_| best > 0.3)
        .map_or(FRAME_SIZE as f64, |lag| {
            lag as f64 + peak_offset(&likenesses, lag)
        })
}

/// How far the top of a parabola through a peak and its neighbours is from the peak.
fn peak_offset(values: &[f32], peak: usize) -> f64 {
    let (Some(before), Some(top), Some(after)) = (
        peak.checked_sub(1).and_then(|index| values.get(index)),
        values.get(peak),
        values.get(peak + 1),
    ) else {
        return 0.0;
    };
    let bend = f64::from(before - 2.0 * top + after);
    if bend > -1.0e-9 {
        return 0.0;
    }
    (0.5 * f64::from(before - after) / bend).clamp(-0.5, 0.5)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "the edits in these tests are valid")]
mod tests {
    use std::f32::consts::TAU;

    use karbeat_dsp::wavetable::harmonics_of;

    use super::*;

    fn sine(number: f32, length: usize, cycle: f32) -> Vec<f32> {
        (0..length)
            .map(|index| 0.5 * (TAU * number * index as f32 / cycle).sin())
            .collect()
    }

    fn table() -> TableData {
        let frames: Vec<f32> = (1..=3)
            .flat_map(|number| sine(number as f32, FRAME_SIZE, FRAME_SIZE as f32))
            .collect();
        TableData::new("Test", &frames)
    }

    /// Strongest harmonic of each frame.
    fn strongest(table: &TableData) -> Vec<usize> {
        table
            .samples()
            .chunks(FRAME_SIZE)
            .map(|frame| {
                let harmonics = harmonics_of(frame, 16);
                let loudest = harmonics.iter().copied().fold(0.0, f32::max);
                harmonics
                    .iter()
                    .position(|value| *value == loudest)
                    .unwrap()
                    + 1
            })
            .collect()
    }

    #[test]
    fn frames_can_be_rearranged() {
        let change = |change| edit(&table(), &change);
        let moved = change(TableEdit::Move { from: 0, to: 2 }).unwrap();
        assert_eq!(strongest(&moved), [2, 3, 1]);
        let moved = change(TableEdit::Move { from: 2, to: 0 }).unwrap();
        assert_eq!(strongest(&moved), [3, 1, 2]);
        let doubled = change(TableEdit::Duplicate { frame: 1 }).unwrap();
        assert_eq!(strongest(&doubled), [1, 2, 2, 3]);
        let shorter = change(TableEdit::Remove { frame: 0 }).unwrap();
        assert_eq!(strongest(&shorter), [2, 3]);

        assert_eq!(
            change(TableEdit::Remove { frame: 3 }),
            Err(TableError::MissingFrame)
        );
        assert_eq!(
            change(TableEdit::Move { from: 0, to: 3 }),
            Err(TableError::MissingFrame)
        );
        let single = TableData::new("One", &sine(1.0, FRAME_SIZE, FRAME_SIZE as f32));
        assert_eq!(
            edit(&single, &TableEdit::Remove { frame: 0 }),
            Err(TableError::LastFrame)
        );
    }

    #[test]
    fn frames_can_be_drawn_calculated_and_built_from_harmonics() {
        let drawn = TableEdit::Draw {
            frame: 1,
            samples: sine(5.0, FRAME_SIZE, FRAME_SIZE as f32),
        };
        assert_eq!(strongest(&edit(&table(), &drawn).unwrap()), [1, 5, 3]);
        let short = TableEdit::Draw {
            frame: 1,
            samples: vec![0.0; 7],
        };
        assert_eq!(edit(&table(), &short), Err(TableError::WrongLength));

        let formula = |frame, text: &str| TableEdit::Formula {
            frame,
            text: text.to_owned(),
        };
        let all = edit(&table(), &formula(None, "3*sin(2*pi*x*(4+2*n))")).unwrap();
        assert_eq!(strongest(&all), [4, 5, 6]);
        let one = edit(&table(), &formula(Some(0), "sin(2*pi*x*7)")).unwrap();
        assert_eq!(strongest(&one), [7, 2, 3]);
        assert!(matches!(
            edit(&table(), &formula(None, "sin(")),
            Err(TableError::Formula(_))
        ));

        let mut amplitudes = vec![0.0; 16];
        amplitudes[8] = 0.8;
        let harmonics = TableEdit::Harmonics {
            frame: 2,
            amplitudes,
        };
        assert_eq!(strongest(&edit(&table(), &harmonics).unwrap()), [1, 2, 9]);
    }

    #[test]
    fn recordings_are_cut_into_cycles() {
        // A sound of 150.5 samples per cycle, whose second harmonic is stronger.
        let recording: Vec<f32> = sine(1.0, 30_000, 150.5)
            .iter()
            .zip(sine(2.0, 30_000, 150.5))
            .map(|(first, second)| 0.5 * first + second)
            .collect();
        let cut = from_recording("Voice", &recording, 1, None).unwrap();
        let frames = strongest(&cut);
        assert_eq!(frames.len(), 199);
        assert!(frames.iter().all(|number| *number == 2));

        // The last cycle starts at the same place of the wave as the first.
        let samples = cut.samples();
        let (first, last) = (&samples[..FRAME_SIZE], &samples[198 * FRAME_SIZE..]);
        let difference = first
            .iter()
            .zip(last)
            .fold(0.0_f32, |most, (a, b)| most.max((a - b).abs()));
        assert!(difference < 0.15, "{difference}");

        // A file made of frames keeps them, in stereo as well.
        let mono = table().samples();
        let stereo: Vec<f32> = mono.iter().flat_map(|sample| [*sample, *sample]).collect();
        let kept = from_recording("Frames", &stereo, 2, None).unwrap();
        assert_eq!(strongest(&kept), [1, 2, 3]);

        let given = from_recording("Given", &sine(1.0, 6_000, 600.0), 1, Some(1_200)).unwrap();
        assert_eq!(strongest(&given), [2; 5]);
        assert_eq!(
            from_recording("Nothing", &[0.0; 5_000], 1, None),
            Err(TableError::Silent)
        );
    }

    #[test]
    fn a_built_in_table_can_be_copied() {
        let copy = copy_of(BuiltinTable::BasicShapes);
        assert!(!copy.name.is_empty());
        assert_eq!(
            copy.samples().len(),
            BuiltinTable::BasicShapes.build().frames() * FRAME_SIZE
        );
    }
}
