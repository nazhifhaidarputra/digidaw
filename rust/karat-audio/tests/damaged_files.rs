//! Files as they come from careless converters and broken downloads have to play.
//!
//! The fixtures hold a second and a half of a 440 Hz tone on the left and 660 Hz on the right,
//! at 44100 Hz. The tests damage copies of them.

#![cfg(feature = "decode")]
#![allow(
    clippy::unwrap_used,
    clippy::as_conversions,
    reason = "a failure to set up a test is a failure of the test"
)]

use std::{
    fs::write,
    path::{Path, PathBuf},
};

use karat_audio::source::{AudioSource, FileAccess, open};
use tempfile::{TempDir, tempdir};

const MP3: &[u8] = include_bytes!("data/tone.mp3");
const FLAC: &[u8] = include_bytes!("data/tone.flac");
const M4A: &[u8] = include_bytes!("data/tone.m4a");
/// A second of 880 Hz in mono, at 48000 Hz.
const MONO_48K: &[u8] = include_bytes!("data/mono_48k.mp3");
const RATE: usize = 44_100;
const FRAMES: usize = RATE * 3 / 2;

/// Writes `content` as a file with this name.
fn file(name: &str, content: &[u8]) -> (TempDir, PathBuf) {
    let folder = tempdir().unwrap();
    let path = folder.path().join(name);
    write(&path, content).unwrap();
    (folder, path)
}

fn read_all(source: &mut dyn AudioSource) -> Vec<f32> {
    let channels = source.format().channels;
    let mut samples = Vec::new();
    let mut buffer = vec![0.0; 1_000 * channels];
    loop {
        let frames = source.read(&mut buffer).unwrap();
        if frames == 0 {
            return samples;
        }
        samples.extend(&buffer[..frames * channels]);
    }
}

/// Opens and reads a stereo file.
fn play(name: &str, content: &[u8]) -> Vec<f32> {
    let (_folder, path) = file(name, content);
    let mut source = open(&path, FileAccess::Mapped).unwrap();
    assert_eq!(source.format().sample_rate as usize, RATE);
    assert_eq!(source.format().channels, 2);
    read_all(source.as_mut())
}

/// Frequency of one channel in a part of the audio, from its zero crossings.
fn pitch(samples: &[f32], channel: usize, frames: std::ops::Range<usize>) -> f32 {
    let samples: Vec<f32> = samples
        .iter()
        .skip(channel)
        .step_by(2)
        .copied()
        .skip(frames.start)
        .take(frames.len())
        .collect();
    let crossings = samples
        .windows(2)
        .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
        .count();
    crossings as f32 * RATE as f32 / samples.len() as f32
}

#[track_caller]
fn assert_tones(samples: &[f32], frames: std::ops::Range<usize>) {
    let heard = [0, 1].map(|channel| pitch(samples, channel, frames.clone()));
    assert!((heard[0] - 440.0).abs() < 12.0, "left: {} Hz", heard[0]);
    assert!((heard[1] - 660.0).abs() < 12.0, "right: {} Hz", heard[1]);
}

/// Length in frames, and how far it may be off.
#[track_caller]
fn assert_length(samples: &[f32], frames: usize, tolerance: usize) {
    let length = samples.len() / 2;
    assert!(
        length.abs_diff(frames) <= tolerance,
        "{length} frames, not {frames}"
    );
}

#[test]
fn intact_files_play_whole() {
    for (name, content, tolerance) in [
        ("tone.mp3", MP3, 1_152),
        ("tone.flac", FLAC, 0),
        ("tone.m4a", M4A, 2_048),
    ] {
        let samples = play(name, content);
        assert_length(&samples, FRAMES, tolerance);
        assert_tones(&samples, 4_410..61_740);
    }
}

#[test]
fn a_wrong_extension_does_not_matter() {
    assert_tones(&play("really_flac.mp3", FLAC), 4_410..61_740);
    assert_tones(&play("really_aac.mp3", M4A), 4_410..61_740);
    assert_tones(&play("really_mp3.wav", MP3), 4_410..61_740);
    assert_tones(&play("no_extension", MP3), 4_410..61_740);
}

#[test]
fn junk_before_the_first_frame_is_skipped() {
    // Bytes that look like the start of a sound frame now and then.
    let mut junk: Vec<u8> = (0..5_000_u32).map(|n| (n * 97 % 251) as u8).collect();
    junk.extend([0xFF, 0xFB, 0x90, 0x00, 0xFF, 0xE0]);
    junk.extend(MP3);

    assert_tones(&play("junk.mp3", &junk), 8_820..61_740);
}

#[test]
fn a_file_cut_off_at_either_end_plays_what_is_left() {
    let half = MP3.len() / 2;

    let start = play("start.mp3", &MP3[..half]);
    assert_length(&start, FRAMES / 2, 4_000);
    assert_tones(&start, 4_410..26_460);

    let end = play("end.mp3", &MP3[half..]);
    assert_length(&end, FRAMES / 2, 4_000);
    assert_tones(&end, 4_410..26_460);
}

/// Overwrites some bytes in the middle, as a bad sector or a broken transfer does.
fn with_hole(content: &[u8]) -> Vec<u8> {
    let mut damaged = content.to_vec();
    let middle = damaged.len() / 2;
    damaged[middle..middle + 700].fill(0xA5);
    damaged
}

#[test]
fn a_broken_part_does_not_end_the_file() {
    for (name, content) in [("hole.mp3", MP3), ("hole.m4a", M4A), ("hole.flac", FLAC)] {
        let samples = play(name, &with_hole(content));

        // What follows is there, and nearly in time.
        assert_length(&samples, FRAMES, 9_000);
        assert_tones(&samples, 4_410..22_050);
        let end = samples.len() / 2;
        assert_tones(&samples, end - 17_640..end - 2_205);
    }
}

#[test]
fn a_wrong_length_in_the_header_does_not_cut_the_file_short() {
    let position = MP3
        .windows(4)
        .position(|bytes| matches!(bytes, b"Xing" | b"Info"))
        .unwrap();
    for stated in [3_u32, 1, 0, u32::MAX] {
        let mut lying = MP3.to_vec();
        // The number of MPEG frames follows the name and the flags.
        lying[position + 8..position + 12].copy_from_slice(&stated.to_be_bytes());

        let samples = play("lying.mp3", &lying);

        assert_length(&samples, FRAMES, 3_000);
    }
}

#[test]
fn joined_files_play_one_after_the_other() {
    let joined = [MP3, MP3].concat();

    let samples = play("joined.mp3", &joined);

    assert_length(&samples, FRAMES * 2, 6_000);
    assert_tones(&samples, 75_000..125_000);
}

/// Players and converters insert mono or 48 kHz parts, such as jingles, into stereo files.
#[test]
fn a_change_of_format_in_the_middle_is_followed() {
    let samples = play("changes.mp3", &[MP3, MONO_48K].concat());

    let start = FRAMES + 6 * 1_152;
    assert_length(&samples, FRAMES + RATE, 6_000);
    for channel in [0, 1] {
        let heard = pitch(&samples, channel, start..start + 22_050);
        assert!((heard - 880.0).abs() < 12.0, "{heard} Hz");
    }
}

#[test]
fn seeking_is_exact_and_works_in_damaged_files() {
    for (name, content) in [
        ("tone.flac", FLAC.to_vec()),
        ("tone.mp3", MP3.to_vec()),
        ("hole.mp3", with_hole(MP3)),
    ] {
        let (_folder, path) = file(name, &content);
        let mut source = open(&path, FileAccess::Mapped).unwrap();
        let whole = read_all(source.as_mut());

        for frame in [50_000, 10_000, 0] {
            source.seek(frame as u64).unwrap();
            let rest = read_all(source.as_mut());

            assert_eq!(rest.len(), whole.len() - frame * 2, "{name} from {frame}");
            // MP3 frames depend on the ones before, so the first two may differ.
            let settled = 2_304 * 2;
            let difference = rest[settled..]
                .iter()
                .zip(&whole[frame * 2 + settled..])
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f32::max);
            assert!(
                difference < 1e-3,
                "{name} from {frame}: off by {difference}"
            );
        }
        source.seek(u64::MAX / 4).unwrap();
        assert!(read_all(source.as_mut()).is_empty());
    }
}

#[test]
fn files_without_audio_are_refused() {
    let refused = |name: &str, content: &[u8]| {
        let (_folder, path) = file(name, content);
        open(&path, FileAccess::Mapped).is_err()
    };

    assert!(refused(
        "text.mp3",
        b"This is not music.\n".repeat(500).as_slice()
    ));
    assert!(refused("empty.mp3", b""));
    assert!(refused("header_only.flac", &FLAC[..200]));
    assert!(open(Path::new("/does/not/exist.mp3"), FileAccess::Mapped).is_err());
}
