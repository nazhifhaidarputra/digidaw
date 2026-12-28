//! Uncompressed WAV files, read in place.

use std::{
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom},
};

use memmap2::Mmap;

use super::{AudioSource, FileAccess, SourceFormat};
use crate::error::AudioError;

const FORMAT_PCM: u16 = 1;
const FORMAT_FLOAT: u16 = 3;
const FORMAT_EXTENSIBLE: u16 = 0xFFFE;
/// Size of the part of a `fmt ` chunk that every file has.
const FORMAT_SIZE: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Encoding {
    U8,
    I16,
    I24,
    I32,
    F32,
    F64,
}

impl Encoding {
    fn new(format: u16, bits: u16) -> Option<Self> {
        Some(match (format, bits) {
            (FORMAT_PCM, 8) => Self::U8,
            (FORMAT_PCM, 16) => Self::I16,
            (FORMAT_PCM, 24) => Self::I24,
            (FORMAT_PCM, 32) => Self::I32,
            (FORMAT_FLOAT, 32) => Self::F32,
            (FORMAT_FLOAT, 64) => Self::F64,
            _ => return None,
        })
    }

    fn bytes(self) -> usize {
        match self {
            Self::U8 => 1,
            Self::I16 => 2,
            Self::I24 => 3,
            Self::I32 | Self::F32 => 4,
            Self::F64 => 8,
        }
    }

    /// Converts whole samples.
    fn decode(self, bytes: &[u8], output: &mut [f32]) {
        fn each<const N: usize>(
            bytes: &[u8],
            output: &mut [f32],
            convert: impl Fn([u8; N]) -> f32,
        ) {
            for (sample, output) in bytes.as_chunks::<N>().0.iter().zip(output) {
                *output = convert(*sample);
            }
        }

        match self {
            Self::U8 => each(bytes, output, |[byte]| (f32::from(byte) - 128.0) / 128.0),
            Self::I16 => each(bytes, output, |b| {
                f32::from(i16::from_le_bytes(b)) / 32_768.0
            }),
            Self::I24 => each(bytes, output, |[a, b, c]| {
                (i32::from_le_bytes([0, a, b, c]) >> 8) as f32 / 8_388_608.0
            }),
            Self::I32 => each(bytes, output, |b| {
                (f64::from(i32::from_le_bytes(b)) / 2_147_483_648.0) as f32
            }),
            Self::F32 => each(bytes, output, f32::from_le_bytes),
            Self::F64 => each(bytes, output, |b| f64::from_le_bytes(b) as f32),
        }
    }
}

/// The bytes of a file.
enum FileBytes {
    Mapped(Mmap),
    Buffered {
        reader: BufReader<File>,
        scratch: Vec<u8>,
    },
}

pub(super) struct WavFile {
    bytes: FileBytes,
    layout: Layout,
    /// Next frame to read.
    position: u64,
}

/// Where the samples are, and in which form.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    encoding: Encoding,
    sample_rate: u32,
    channels: usize,
    data_start: u64,
    frames: u64,
}

impl Layout {
    fn frame_bytes(&self) -> u64 {
        (self.encoding.bytes() * self.channels) as u64
    }
}

impl WavFile {
    /// `None` when it is not a WAV file, or a compressed one.
    pub fn open(file: File, access: FileAccess) -> Result<Option<Self>, AudioError> {
        let length = file.metadata()?.len();
        let mut reader = BufReader::new(file);
        let Some(layout) = read_layout(&mut reader, length)? else {
            return Ok(None);
        };

        let bytes = match access {
            FileAccess::Mapped => {
                let file = reader.into_inner();
                // SAFETY: The mapping is read-only and owned by this source. That other programs
                // could change the file is documented on `FileAccess::Mapped`, with the remedy.
                let map = unsafe { Mmap::map(&file)? };
                #[cfg(unix)]
                if let Err(error) = map.advise(memmap2::Advice::Sequential) {
                    tracing::debug!("the system ignores how the file will be read: {error}");
                }
                FileBytes::Mapped(map)
            }
            FileAccess::Buffered => {
                reader.seek(SeekFrom::Start(layout.data_start))?;
                FileBytes::Buffered {
                    reader,
                    scratch: Vec::new(),
                }
            }
        };

        Ok(Some(Self {
            bytes,
            layout,
            position: 0,
        }))
    }
}

impl AudioSource for WavFile {
    fn format(&self) -> SourceFormat {
        SourceFormat {
            sample_rate: self.layout.sample_rate,
            channels: self.layout.channels,
            frames: Some(self.layout.frames),
        }
    }

    fn read(&mut self, output: &mut [f32]) -> Result<usize, AudioError> {
        let layout = self.layout;
        let left = layout.frames - self.position;
        let mut frames = ((output.len() / layout.channels) as u64).min(left);
        let count = |frames: u64| (frames * layout.frame_bytes()) as usize;

        match &mut self.bytes {
            FileBytes::Mapped(map) => {
                let start = (layout.data_start + self.position * layout.frame_bytes()) as usize;
                let bytes = map.get(start..start + count(frames)).unwrap_or(&[]);
                layout.encoding.decode(bytes, output);
            }
            FileBytes::Buffered { reader, scratch } => {
                scratch.clear();
                reader.take(count(frames) as u64).read_to_end(scratch)?;
                // The file may have become shorter.
                frames = scratch.len() as u64 / layout.frame_bytes();
                layout.encoding.decode(&scratch[..count(frames)], output);
            }
        }
        self.position += frames;

        Ok(frames as usize)
    }

    fn seek(&mut self, frame: u64) -> Result<(), AudioError> {
        self.position = frame.min(self.layout.frames);
        if let FileBytes::Buffered { reader, .. } = &mut self.bytes {
            let offset = self.layout.data_start + self.position * self.layout.frame_bytes();
            reader.seek(SeekFrom::Start(offset))?;
        }

        Ok(())
    }
}

/// Finds the samples of a RIFF or RF64 file of `length` bytes.
///
/// The stated sizes are only trusted as far as the file goes: recorders that crashed and
/// programs that write to a pipe leave zero, the maximum, or too much.
fn read_layout(reader: &mut BufReader<File>, length: u64) -> Result<Option<Layout>, AudioError> {
    let mut header = [0; 12];
    if length < 12 {
        return Ok(None);
    }
    reader.read_exact(&mut header)?;
    if !matches!(&header[..4], b"RIFF" | b"RF64") || &header[8..] != b"WAVE" {
        return Ok(None);
    }

    let mut format = None;
    // The size in a RF64 file's `ds64` chunk, which is what allows more than 4 GiB.
    let mut large_data = None;
    let mut position = 12;
    while position + 8 <= length {
        let mut chunk = [0; 8];
        reader.read_exact(&mut chunk)?;
        position += 8;
        let [a, b, c, d, size @ ..] = chunk;
        let size = u64::from(u32::from_le_bytes(size));
        let available = length - position;

        match &[a, b, c, d] {
            b"fmt " if size >= FORMAT_SIZE as u64 => {
                let mut bytes = vec![0; size.min(available).min(40) as usize];
                reader.read_exact(&mut bytes)?;
                format = parse_format(&bytes);
                if format.is_none() {
                    return Ok(None);
                }
            }
            b"ds64" if size >= 16 && available >= 16 => {
                let mut sizes = [0; 16];
                reader.read_exact(&mut sizes)?;
                let [_, _, _, _, _, _, _, _, data @ ..] = sizes;
                large_data = Some(u64::from_le_bytes(data));
            }
            b"data" => {
                let Some((encoding, channels, sample_rate)) = format else {
                    return Ok(None);
                };
                let stated = match size {
                    0xFFFF_FFFF => large_data.unwrap_or(available),
                    0 => available,
                    size => size,
                };
                let mut layout = Layout {
                    encoding,
                    sample_rate,
                    channels,
                    data_start: position,
                    frames: 0,
                };
                layout.frames = stated.min(available) / layout.frame_bytes();
                return Ok(Some(layout));
            }
            _ => {}
        }

        // Chunks start at even positions.
        position = position.saturating_add(size + size % 2);
        reader.seek(SeekFrom::Start(position))?;
    }

    Ok(None)
}

/// Reads encoding, channel count, and sample rate.
fn parse_format(bytes: &[u8]) -> Option<(Encoding, usize, u32)> {
    let word = |at: usize| Some(u16::from_le_bytes([*bytes.get(at)?, *bytes.get(at + 1)?]));
    let mut format = word(0)?;
    if format == FORMAT_EXTENSIBLE {
        // The real format starts the sub-format's identifier.
        format = word(24)?;
    }
    let channels = usize::from(word(2)?);
    let sample_rate = u32::from(word(4)?) | u32::from(word(6)?) << 16;
    let frame_bytes = usize::from(word(12)?);
    let encoding = Encoding::new(format, word(14)?)?;

    let sound = channels > 0 && sample_rate > 0 && frame_bytes == channels * encoding.bytes();
    sound.then_some((encoding, channels, sample_rate))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "fixtures are valid by construction")]
mod tests {
    use super::*;
    use std::io::Write;

    /// A file with these chunks after the header.
    fn file(magic: &[u8], chunks: &[(&[u8; 4], u32, &[u8])]) -> File {
        let mut file = tempfile::tempfile().unwrap();
        file.write_all(magic).unwrap();
        file.write_all(&[0; 4]).unwrap();
        file.write_all(b"WAVE").unwrap();
        for (id, size, content) in chunks {
            file.write_all(*id).unwrap();
            file.write_all(&size.to_le_bytes()).unwrap();
            file.write_all(content).unwrap();
        }
        file.rewind().unwrap();
        file
    }

    fn format_chunk(format: u16, channels: u16, bits: u16) -> Vec<u8> {
        let frame = channels * bits / 8;
        let mut chunk = Vec::new();
        for word in [format, channels] {
            chunk.extend(word.to_le_bytes());
        }
        chunk.extend(48_000_u32.to_le_bytes());
        chunk.extend((48_000 * u32::from(frame)).to_le_bytes());
        for word in [frame, bits] {
            chunk.extend(word.to_le_bytes());
        }
        chunk
    }

    fn read_all(file: File, access: FileAccess) -> Vec<f32> {
        let mut wav = WavFile::open(file, access).unwrap().unwrap();
        let mut samples = Vec::new();
        let mut buffer = [0.0; 6];
        loop {
            let frames = wav.read(&mut buffer).unwrap();
            if frames == 0 {
                return samples;
            }
            samples.extend(&buffer[..frames * wav.layout.channels]);
        }
    }

    #[test]
    fn every_encoding_is_read_the_same_mapped_and_buffered() {
        let cases: [(u16, u16, Vec<u8>); 6] = [
            (1, 8, vec![192, 64]),
            (
                1,
                16,
                [0.5_f32, -0.5]
                    .map(|s| (s * 32_768.0) as i16)
                    .iter()
                    .flat_map(|s| s.to_le_bytes())
                    .collect(),
            ),
            (1, 24, vec![0, 0, 0x40, 0, 0, 0xC0]),
            (
                1,
                32,
                [1_i32 << 30, -(1 << 30)]
                    .iter()
                    .flat_map(|s| s.to_le_bytes())
                    .collect(),
            ),
            (
                3,
                32,
                [0.5_f32, -0.5]
                    .iter()
                    .flat_map(|s| s.to_le_bytes())
                    .collect(),
            ),
            (
                3,
                64,
                [0.5_f64, -0.5]
                    .iter()
                    .flat_map(|s| s.to_le_bytes())
                    .collect(),
            ),
        ];
        for (format, bits, data) in cases {
            for access in [FileAccess::Mapped, FileAccess::Buffered] {
                let chunk = format_chunk(format, 1, bits);
                let data_size = data.len() as u32;
                let file = file(
                    b"RIFF",
                    &[(b"fmt ", 16, &chunk), (b"data", data_size, &data)],
                );
                assert_eq!(
                    read_all(file, access),
                    [0.5, -0.5],
                    "{bits} bits, {access:?}"
                );
            }
        }
    }

    #[test]
    fn wrong_sizes_play_what_is_there() {
        let chunk = format_chunk(3, 2, 32);
        let data: Vec<u8> = [0.1_f32, 0.2, 0.3, 0.4, 0.5]
            .iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect();

        for size in [0, u32::MAX, 4_000] {
            let file = file(b"RIFF", &[(b"fmt ", 16, &chunk), (b"data", size, &data)]);
            assert_eq!(read_all(file, FileAccess::Mapped), [0.1, 0.2, 0.3, 0.4]);
        }
    }

    #[test]
    fn large_files_state_their_size_elsewhere() {
        let chunk = format_chunk(1, 1, 16);
        let mut sizes = vec![0; 8];
        sizes.extend(4_u64.to_le_bytes());
        let file = file(
            b"RF64",
            &[
                (b"ds64", 16, &sizes),
                (b"JUNK", 3, &[1, 2, 3, 0]),
                (b"fmt ", 16, &chunk),
                (b"data", u32::MAX, &[0, 64, 0, 64, 9, 9]),
            ],
        );

        assert_eq!(read_all(file, FileAccess::Buffered), [0.5, 0.5]);
    }

    #[test]
    fn seeking_moves_to_a_frame_or_the_end() {
        let chunk = format_chunk(1, 1, 8);
        for access in [FileAccess::Mapped, FileAccess::Buffered] {
            let data = [128, 160, 192, 224];
            let file = file(b"RIFF", &[(b"fmt ", 16, &chunk), (b"data", 4, &data)]);
            let mut wav = WavFile::open(file, access).unwrap().unwrap();
            let mut buffer = [0.0; 2];

            wav.seek(2).unwrap();
            assert_eq!(wav.read(&mut buffer).unwrap(), 2);
            assert_eq!(buffer, [0.5, 0.75]);
            wav.seek(100).unwrap();
            assert_eq!(wav.read(&mut buffer).unwrap(), 0);
        }
    }

    #[test]
    fn other_files_are_left_to_the_decoder() {
        let mp3_in_wav = format_chunk(0x55, 2, 0);
        let compressed = file(b"RIFF", &[(b"fmt ", 16, &mp3_in_wav), (b"data", 1, &[0])]);
        assert!(
            WavFile::open(compressed, FileAccess::Mapped)
                .unwrap()
                .is_none()
        );

        let other = file(b"FORM", &[]);
        assert!(WavFile::open(other, FileAccess::Mapped).unwrap().is_none());
        let empty = tempfile::tempfile().unwrap();
        assert!(WavFile::open(empty, FileAccess::Mapped).unwrap().is_none());
    }
}
