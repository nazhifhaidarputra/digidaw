//! Beats and note names, the way requests and answers write them.
#![allow(
    clippy::as_conversions,
    reason = "beats are checked to be in the range of a tick before they are converted"
)]

use anyhow::{Context, bail, ensure};
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;

/// Ticks in a quarter note, which is one beat in every request.
const TICKS_PER_BEAT: f64 = 960.0;

/// The tick nearest to a position or length in beats.
pub fn ticks(beats: f64) -> anyhow::Result<u32> {
    let ticks = (beats * TICKS_PER_BEAT).round();
    ensure!(
        (0.0..=f64::from(i32::MAX)).contains(&ticks),
        "{beats} beats is not a position in a song"
    );
    Ok(ticks as u32)
}

/// Like [`ticks`], for a length that has to be at least a tick.
pub fn length_ticks(beats: f64) -> anyhow::Result<u32> {
    let ticks = ticks(beats)?;
    ensure!(ticks > 0, "A length of {beats} beats is too short");
    Ok(ticks)
}

/// A position or length in beats.
pub fn beats(ticks: u64) -> f64 {
    ticks as f64 / TICKS_PER_BEAT
}

/// A key as its MIDI number, where 60 is C4, or as its name, such as `F#2` or `Ab3`.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Key {
    Number(u8),
    Name(String),
}

impl Key {
    pub fn number(&self) -> anyhow::Result<u8> {
        let number = match self {
            Self::Number(number) => i32::from(*number),
            Self::Name(name) => named_key(name)
                .with_context(|| format!("{name} is not a key. Write it like F#2 or Ab3"))?,
        };
        let Some(number) = u8::try_from(number).ok().filter(|number| *number <= 127) else {
            bail!("Keys go from C-1 (0) to G9 (127)");
        };
        Ok(number)
    }
}

fn named_key(name: &str) -> Option<i32> {
    let mut letters = name.trim().chars();
    let step = match letters.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = letters.as_str();
    let (shift, octave) = match rest.chars().next()? {
        '#' => (1, rest.strip_prefix('#')?),
        'b' => (-1, rest.strip_prefix('b')?),
        _ => (0, rest),
    };
    let octave: i32 = octave
        .parse()
        .ok()
        .filter(|octave| (-1..=9).contains(octave))?;
    octave
        .checked_add(1)?
        .checked_mul(12)?
        .checked_add(step)?
        .checked_add(shift)
}

/// Name of a key, such as `F#2`.
pub fn key_name(key: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let name = NAMES.get(usize::from(key % 12)).copied().unwrap_or("C");
    format!("{name}{}", i32::from(key / 12).saturating_sub(1))
}
