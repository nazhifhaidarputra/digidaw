//! Golden test: tempo detection on real music loops with expert annotated BPMs.
//!
//! The loops come from the Freesound Loop Dataset (FSL10K, CC0 and CC BY loops only) and are
//! not part of the repository. Fetch them with `python3 -I scripts/fetch_tempo_golden.py`
//! into `golden-data/` (ignored by git), or point `KARBEAT_TEMPO_GOLDEN_DIR` at another
//! copy. Without the data the test is skipped, unless `KARBEAT_REQUIRE_GOLDEN` is set.
//!
//! Each loop is analyzed as it is, and repeated to 40 s like a song, where the tempo must come
//! from the audio alone.
//!
//! A tempo counts as correct within 4% of the annotation or of its double or half: 174 and
//! 87 BPM describe the same beat, felt at double or half time. The report also gives the
//! MIREX tempo metrics: Accuracy 1 counts only the annotated tempo, Accuracy 2 also accepts
//! the double, half, triple and third of it.
//! Print every result with `cargo test -p karbeat-analysis --test golden -- --nocapture`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::as_conversions,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "integration test fixtures"
)]

use std::{
    env::var_os,
    fs::read_to_string,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::Instant,
};

use hound::{SampleFormat, WavReader};
use karbeat_analysis::{AudioInput, TempoRange, analyze_tempo};

/// Relative tolerance of a correct tempo.
const TOLERANCE: f32 = 0.04;
/// Tempo ratios that count as correct: the same beat at normal, double or half time.
const OCTAVES: [f32; 3] = [1.0, 2.0, 0.5];
/// Tempo ratios Accuracy 2 accepts.
const ACCURACY_2_RATIOS: [f32; 5] = [1.0, 2.0, 0.5, 3.0, 1.0 / 3.0];
/// Lowest accepted share of correct tempos on the loops as they are, and repeated like songs.
/// Measured on the default selection of 180 loops: 0.872 for loops and 0.817 for songs. On
/// the same loops, the algorithms benchmarked with the dataset reach at best 0.85 by the
/// related Accuracy 2 (madmom, a neural network). The thresholds leave about six loops of
/// room for deliberate trade-offs and catch regressions.
const LOOP_MINIMUM: f32 = 0.84;
const SONG_MINIMUM: f32 = 0.78;
/// Length the loops are repeated to for the song test, past the loop length limit.
const SONG_SECONDS: f32 = 40.0;
/// Least number of loops for a meaningful score.
const MIN_LOOPS: usize = 50;

struct Loop {
    id: String,
    bpm: f32,
    path: PathBuf,
}

fn golden_dir() -> PathBuf {
    var_os("KARBEAT_TEMPO_GOLDEN_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("golden-data"),
        PathBuf::from,
    )
}

fn read_manifest(dir: &Path) -> Option<Vec<Loop>> {
    let manifest = read_to_string(dir.join("manifest.tsv")).ok()?;
    let loops = manifest
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let id = fields.next()?.to_owned();
            let bpm = fields.next()?.parse().ok()?;
            let path = dir.join("audio").join(format!("{id}.wav"));
            Some(Loop { id, bpm, path })
        })
        .filter(|entry| entry.path.is_file())
        .collect();
    Some(loops)
}

/// Interleaved samples, channels and sample rate of a WAV file.
fn read_wav(path: &Path) -> (Vec<f32>, usize, u32) {
    let mut reader = WavReader::open(path).unwrap();
    let spec = reader.spec();
    let samples = match spec.sample_format {
        SampleFormat::Float => reader.samples::<f32>().map(Result::unwrap).collect(),
        SampleFormat::Int => {
            let scale = 1.0 / (1_i64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .map(|sample| sample.unwrap() as f32 * scale)
                .collect()
        }
    };
    (samples, usize::from(spec.channels), spec.sample_rate)
}

fn within(estimate: f32, truth: f32) -> bool {
    (estimate - truth).abs() <= TOLERANCE * truth
}

/// The golden loops, or `None` when the test should be skipped.
fn golden_loops() -> Option<Vec<Loop>> {
    let dir = golden_dir();
    let Some(loops) = read_manifest(&dir) else {
        assert!(
            var_os("KARBEAT_REQUIRE_GOLDEN").is_none(),
            "no golden set in {}; run scripts/fetch_tempo_golden.py",
            dir.display()
        );
        eprintln!(
            "Skipping: no golden set in {}; run scripts/fetch_tempo_golden.py",
            dir.display()
        );
        return None;
    };
    assert!(
        loops.len() >= MIN_LOOPS,
        "only {} loops in {}",
        loops.len(),
        dir.display()
    );
    Some(loops)
}

/// Whether `estimate` is within the tolerance of `truth` times any of `ratios`.
fn matches(estimate: f32, truth: f32, ratios: &[f32]) -> bool {
    ratios.iter().any(|ratio| within(estimate, truth * ratio))
}

/// Share of correct tempos over `loops`, each loop's interleaved samples passed through
/// `prepare` first. Prints every result and the MIREX accuracies.
fn evaluate(loops: &[Loop], prepare: impl Fn(Vec<f32>, usize, u32) -> Vec<f32>) -> f32 {
    let (mut accurate_1, mut correct, mut accurate_2, mut recalled) = (0, 0, 0, 0);
    let started = Instant::now();
    let mut audio_seconds = 0.0;
    for entry in loops {
        let (samples, channels, sample_rate) = read_wav(&entry.path);
        let samples = prepare(samples, channels, sample_rate);
        let input = AudioInput {
            samples: &samples,
            channels,
            sample_rate,
        };
        audio_seconds += input.duration();
        let result = analyze_tempo(input, TempoRange::ALL, &AtomicBool::new(false), &mut |_| {});
        let Ok(analysis) = result else {
            eprintln!("{:>8} {:>6.1}  failed: {result:?}", entry.id, entry.bpm);
            continue;
        };
        let exact = within(analysis.bpm, entry.bpm);
        let octave = matches(analysis.bpm, entry.bpm, &OCTAVES);
        let candidate = analysis
            .candidates
            .iter()
            .any(|c| matches(c.bpm, entry.bpm, &OCTAVES));
        accurate_1 += usize::from(exact);
        correct += usize::from(octave);
        accurate_2 += usize::from(matches(analysis.bpm, entry.bpm, &ACCURACY_2_RATIOS));
        recalled += usize::from(candidate);
        let mark = if exact {
            "ok"
        } else if octave {
            "ok (octave)"
        } else {
            "MISS"
        };
        eprintln!(
            "{:>8} {:>6.1} -> {:>6.1} conf {:.2}  {mark}",
            entry.id, entry.bpm, analysis.bpm, analysis.confidence
        );
    }

    let count = loops.len() as f32;
    let accuracy = correct as f32 / count;
    eprintln!(
        "{} loops ({audio_seconds:.0} s of audio) in {:.2} s: correct {accuracy:.3} \
         (Accuracy 1 {:.3}, Accuracy 2 {:.3}), correct tempo among candidates {:.3}",
        loops.len(),
        started.elapsed().as_secs_f64(),
        accurate_1 as f32 / count,
        accurate_2 as f32 / count,
        recalled as f32 / count
    );
    accuracy
}

fn check(name: &str, accuracy: f32, minimum: f32) {
    assert!(
        accuracy >= minimum,
        "{name}: {accuracy:.3} of tempos are correct, below {minimum}"
    );
}

#[test]
fn detects_annotated_tempos_of_real_loops() {
    let Some(loops) = golden_loops() else {
        return;
    };
    let accuracy = evaluate(&loops, |samples, _, _| samples);
    check("loops", accuracy, LOOP_MINIMUM);
}

/// The same loops repeated past the loop length limit, as in a song: the tempo must come from
/// the audio alone, without the hint of a loop's whole number of beats.
#[test]
fn detects_annotated_tempos_of_loops_repeated_like_songs() {
    let Some(loops) = golden_loops() else {
        return;
    };
    let accuracy = evaluate(&loops, |samples, channels, sample_rate| {
        let target = (SONG_SECONDS * sample_rate as f32) as usize * channels;
        samples
            .iter()
            .copied()
            .cycle()
            .take(target.max(samples.len()))
            .collect()
    });
    check("songs", accuracy, SONG_MINIMUM);
}
