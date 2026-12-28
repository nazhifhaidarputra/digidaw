//! Compressed files, decoded while they are read.
//!
//! Many files in the wild are damaged: converters write wrong headers, downloads stop halfway,
//! and the name promises another format than the content has. Such a file has to play anyway. So
//! the extension is not trusted, a broken packet is replaced by silence of the same length, and
//! reading only ends when the file does.

use std::{
    fs::File,
    io::ErrorKind,
    mem::replace,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
};

use symphonia::{
    core::{
        audio::SampleBuffer,
        codecs::{Decoder, DecoderOptions},
        errors::Error,
        formats::{FormatOptions, FormatReader, Packet, SeekMode, SeekTo, Track},
        io::{MediaSourceStream, MediaSourceStreamOptions},
        meta::MetadataOptions,
        probe::Hint,
    },
    default::{formats::MpaReader, get_codecs, get_probe},
};

use super::{AudioSource, SourceFormat};
use crate::error::AudioError;

/// Errors in a row, without a packet in between, after which a file is given up. Some readers
/// report the same error for ever.
const MAX_ERRORS: u32 = 1_000;
/// Broken packets in a row after which a new decoder is tried. A decoder can insist on the format
/// it started with, although the file has moved on to another one.
const MAX_FAILURES: u32 = 4;
/// Longest silence that replaces missing audio, in frames; longer ones come from nonsense.
const MAX_GAP_FRAMES: u64 = 1 << 18;

pub(super) struct CompressedFile {
    path: PathBuf,
    /// Whether the padding of the encoder is removed.
    trim: bool,
    reader: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track: u32,
    format: SourceFormat,
    /// Decoded samples in the file's channels, not read yet from `next` on.
    decoded: Vec<f32>,
    next: usize,
    scratch: Option<SampleBuffer<f32>>,
    /// Whether a packet has been decoded, which settles the format.
    settled: bool,
    /// Packets in a row that could not be decoded.
    failures: u32,
    /// Where the next packet should start, if none is lost.
    expected: Option<u64>,
    /// Frames to skip, to land exactly where a seek wanted to.
    skip: u64,
}

impl CompressedFile {
    pub fn open(path: &Path) -> Result<Self, AudioError> {
        let file = contain_panics(|| Self::open_file(path, true));

        // Trimming the padding that encoders add needs numbers from the header, and nonsense
        // there can break it.
        file.or_else(|error| contain_panics(|| Self::open_file(path, false)).map_err(|_| error))
    }

    fn open_file(path: &Path, trim: bool) -> Result<Self, AudioError> {
        let mut reader = open_reader(path, trim)?;
        let (track, decoder) = open_decoder(reader.as_ref())?;
        let parameters = decoder.codec_params();
        let format = SourceFormat {
            sample_rate: parameters.sample_rate.unwrap_or(0),
            channels: parameters.channels.map_or(0, |channels| channels.count()),
            frames: plausible_frames(path, frames(reader.tracks(), track)),
        };
        // Nothing here needs the tags and pictures read so far.
        while reader.metadata().pop().is_some() {}

        let mut file = Self {
            path: path.into(),
            trim,
            reader,
            decoder,
            track,
            format,
            decoded: Vec::new(),
            next: 0,
            scratch: None,
            settled: false,
            failures: 0,
            expected: None,
            skip: 0,
        };
        // Headers can lie or say nothing; the first packet that decodes knows better.
        file.decode_more()?;
        if !file.settled {
            return Err(AudioError::UnsupportedFile("it holds no audio".into()));
        }

        Ok(file)
    }

    /// Decodes until samples are available. Returns `false` at the end of the file.
    fn decode_more(&mut self) -> Result<bool, AudioError> {
        self.decoded.clear();
        self.next = 0;

        let mut errors = 0;
        while self.decoded.is_empty() {
            let mut packet = match self.reader.next_packet() {
                Ok(packet) => packet,
                Err(Error::ResetRequired) => {
                    // The next part of a chained file; it may be encoded differently.
                    let (track, decoder) = open_decoder(self.reader.as_ref())?;
                    self.track = track;
                    self.decoder = decoder;
                    self.expected = None;
                    continue;
                }
                Err(Error::IoError(error)) => {
                    // Symphonia has no other way to say that the file ends here.
                    if error.kind() != ErrorKind::UnexpectedEof {
                        tracing::warn!("the audio file cannot be read further: {error}");
                    }
                    return Ok(false);
                }
                Err(error) => {
                    errors += 1;
                    if errors > MAX_ERRORS {
                        tracing::warn!("giving up on a damaged audio file: {error}");
                        return Ok(false);
                    }
                    continue;
                }
            };

            if packet.track_id() == self.track {
                errors = 0;
                self.keep_beyond_stated_end(&mut packet);
                self.fill_gap(&packet);
                self.decode(&packet);
                self.drop_skipped_frames();
            }
        }

        Ok(true)
    }

    /// Symphonia removes everything after the length that the header states. Joined files and
    /// broken headers state too little, and what follows is to be heard.
    fn keep_beyond_stated_end(&self, packet: &mut Packet) {
        let stated = self.decoder.codec_params().n_frames;
        if self.timestamps_are_frames() && stated.is_some_and(|frames| packet.ts() >= frames) {
            packet.dur += u64::from(packet.trim_end);
            packet.trim_end = 0;
        }
    }

    fn decode(&mut self, packet: &Packet) {
        let decoded = match self.decoder.decode(packet) {
            Ok(decoded) => decoded,
            Err(error) => {
                tracing::debug!("a broken packet plays as silence: {error}");
                self.push_silence(packet.dur());
                self.count_failure();
                return;
            }
        };
        self.failures = 0;
        if decoded.frames() == 0 {
            return;
        }

        let spec = *decoded.spec();
        let capacity = decoded.capacity();
        let scratch = match &mut self.scratch {
            Some(scratch) if scratch.capacity() >= capacity * spec.channels.count() => scratch,
            scratch => scratch.insert(SampleBuffer::new(capacity as u64, spec)),
        };
        scratch.copy_interleaved_ref(decoded);

        let channels = spec.channels.count();
        if !replace(&mut self.settled, true) {
            self.format.sample_rate = spec.rate;
            self.format.channels = channels;
        }
        if let Some(scratch) = &self.scratch {
            append_converted(
                scratch.samples(),
                (spec.rate, channels),
                &self.format,
                &mut self.decoded,
            );
        }
    }

    /// Keeps the time right where the file lost packets altogether.
    fn fill_gap(&mut self, packet: &Packet) {
        if !self.timestamps_are_frames() {
            return;
        }
        if let Some(expected) = self.expected {
            self.push_silence(packet.ts().saturating_sub(expected));
        }
        self.expected = Some(packet.ts() + packet.dur());
    }

    fn push_silence(&mut self, frames: u64) {
        // Before the first sound the format is not known, and silence is not missed.
        if self.settled && frames <= MAX_GAP_FRAMES {
            let samples = frames as usize * self.format.channels;
            self.decoded.resize(self.decoded.len() + samples, 0.0);
        }
    }

    fn count_failure(&mut self) {
        self.failures += 1;
        if self.failures < MAX_FAILURES {
            return;
        }
        self.failures = 0;
        let fresh = get_codecs().make(self.decoder.codec_params(), &DecoderOptions::default());
        if let Ok(fresh) = fresh {
            self.decoder = fresh;
        }
    }

    fn drop_skipped_frames(&mut self) {
        let frames = (self.decoded.len() / self.format.channels.max(1)) as u64;
        let dropped = self.skip.min(frames);
        self.skip -= dropped;
        self.next = dropped as usize * self.format.channels;
        if self.next >= self.decoded.len() {
            self.decoded.clear();
            self.next = 0;
        }
    }

    fn read_samples(&mut self, output: &mut [f32]) -> Result<usize, AudioError> {
        let channels = self.format.channels;
        let wanted = output.len() / channels * channels;
        let mut written = 0;
        while written < wanted {
            if self.next >= self.decoded.len() && !self.decode_more()? {
                break;
            }
            let left = &self.decoded[self.next..];
            let count = left.len().min(wanted - written);
            output[written..written + count].copy_from_slice(&left[..count]);
            self.next += count;
            written += count;
        }

        Ok(written / channels)
    }

    fn seek_to(&mut self, frame: u64) -> Result<(), AudioError> {
        self.decoded.clear();
        self.next = 0;

        if self.timestamps_are_frames() {
            let target = SeekTo::TimeStamp {
                ts: frame,
                track_id: self.track,
            };
            if let Ok(sought) = self.reader.seek(SeekMode::Accurate, target) {
                self.decoder.reset();
                self.expected = None;
                self.skip = frame.saturating_sub(sought.actual_ts);
                return Ok(());
            }
        }

        // Symphonia stops at the first broken header, and beyond the stated length. Reading from
        // the start does not, only slower.
        let fresh = Self::open_file(&self.path, self.trim)?;
        *self = Self {
            format: self.format,
            skip: frame,
            ..fresh
        };
        self.drop_skipped_frames();

        Ok(())
    }

    /// Whether the file counts time in frames, as nearly all audio files do.
    fn timestamps_are_frames(&self) -> bool {
        let parameters = self.decoder.codec_params();

        parameters
            .time_base
            .zip(parameters.sample_rate)
            .is_some_and(|(base, rate)| base.numer == 1 && base.denom == rate)
    }
}

impl AudioSource for CompressedFile {
    fn format(&self) -> SourceFormat {
        self.format
    }

    fn read(&mut self, output: &mut [f32]) -> Result<usize, AudioError> {
        contain_panics(|| self.read_samples(output))
    }

    fn seek(&mut self, frame: u64) -> Result<(), AudioError> {
        contain_panics(|| self.seek_to(frame))
    }
}

/// Decoders are complex, and files can be anything. One that makes them panic must not take the
/// app down.
fn contain_panics<T>(work: impl FnOnce() -> Result<T, AudioError>) -> Result<T, AudioError> {
    catch_unwind(AssertUnwindSafe(work))
        .unwrap_or_else(|_| Err(AudioError::UnsupportedFile("decoding it failed".into())))
}

fn open_stream(path: &Path) -> Result<MediaSourceStream, AudioError> {
    Ok(MediaSourceStream::new(
        Box::new(File::open(path)?),
        MediaSourceStreamOptions::default(),
    ))
}

/// Recognizes the file by its content.
fn open_reader(path: &Path, trim: bool) -> Result<Box<dyn FormatReader>, AudioError> {
    let options = FormatOptions {
        enable_gapless: trim,
        ..FormatOptions::default()
    };
    let probed = get_probe().format(
        &Hint::new(),
        open_stream(path)?,
        &options,
        &MetadataOptions::default(),
    );

    let error = match probed {
        Ok(probed) => return Ok(probed.format),
        Err(error) => error,
    };
    // Junk at the start can look like another format. If the name says MPEG, look for its first
    // sound frame anywhere in the file.
    let is_mpeg = path.extension().is_some_and(|extension| {
        ["mp3", "mp2", "mpga"]
            .iter()
            .any(|mpeg| extension.eq_ignore_ascii_case(mpeg))
    });
    if is_mpeg && let Ok(reader) = MpaReader::try_new(open_stream(path)?, &options) {
        return Ok(Box::new(reader));
    }

    Err(error.into())
}

/// Finds the first track that can be decoded.
fn open_decoder(reader: &dyn FormatReader) -> Result<(u32, Box<dyn Decoder>), AudioError> {
    reader
        .tracks()
        .iter()
        .find_map(|track| {
            let decoder = get_codecs()
                .make(&track.codec_params, &DecoderOptions::default())
                .ok()?;
            Some((track.id, decoder))
        })
        .ok_or_else(|| AudioError::UnsupportedFile("no decoder for its audio format".into()))
}

/// Length of a track in frames, as far as the file tells.
fn frames(tracks: &[Track], id: u32) -> Option<u64> {
    let parameters = &tracks.iter().find(|track| track.id == id)?.codec_params;
    let length = parameters.n_frames.filter(|frames| *frames > 0)?;
    let Some((base, rate)) = parameters.time_base.zip(parameters.sample_rate) else {
        return Some(length);
    };

    let numerator = u128::from(length) * u128::from(base.numer) * u128::from(rate);
    u64::try_from(numerator / u128::from(base.denom.max(1))).ok()
}

/// Refuses a length that the file is far too small for.
fn plausible_frames(path: &Path, frames: Option<u64>) -> Option<u64> {
    /// Far more than even silence is compressed to.
    const MAX_FRAMES_PER_BYTE: u64 = 1_000;

    let bytes = path.metadata().ok()?.len();
    frames.filter(|frames| *frames <= bytes.saturating_mul(MAX_FRAMES_PER_BYTE))
}

/// Appends decoded samples in the format the file started with. Damaged and joined files can
/// change theirs on the way.
fn append_converted(
    samples: &[f32],
    (rate, channels): (u32, usize),
    format: &SourceFormat,
    output: &mut Vec<f32>,
) {
    if rate == format.sample_rate && channels == format.channels {
        output.extend_from_slice(samples);
        return;
    }

    let frames = samples.len() / channels.max(1);
    if frames == 0 || rate == 0 {
        return;
    }
    let sample = |frame: usize, channel: usize| {
        let channel = if channels == 1 { 0 } else { channel };
        let present = channel < channels;
        if present {
            samples[frame.min(frames - 1) * channels + channel]
        } else {
            0.0
        }
    };
    let step = f64::from(rate) / f64::from(format.sample_rate);
    let converted = (frames as f64 / step).round() as usize;
    for frame in 0..converted {
        let position = frame as f64 * step;
        let before = position as usize;
        let fraction = position.fract() as f32;
        for channel in 0..format.channels {
            let (from, to) = (sample(before, channel), sample(before + 1, channel));
            output.push(from + (to - from) * fraction);
        }
    }
}

impl From<Error> for AudioError {
    fn from(error: Error) -> Self {
        match error {
            Error::IoError(error) => Self::Read(error.to_string()),
            error => Self::UnsupportedFile(error.to_string()),
        }
    }
}
