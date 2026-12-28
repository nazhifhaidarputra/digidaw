//! Plays what the microphone hears for some seconds. Use headphones:
//! `cargo run --example mic_monitor -- [SECONDS]`

use std::{env::args, error::Error, thread::sleep, time::Duration};

use karat_audio::{AudioStream, BlockTime, InputBlock, InputConfig, Latency};

fn main() -> Result<(), Box<dyn Error>> {
    let seconds = args().nth(1).map_or(Ok(10), |text| text.parse())?;

    let stream = AudioStream::builder()
        .input(InputConfig::default())
        .latency(Latency::Low)
        .block_frames(128)
        .start(|| {
            |input: InputBlock<'_>, output: &mut [f32], time: BlockTime| {
                for (frame, samples) in output.chunks_exact_mut(time.channels).enumerate() {
                    for (channel, sample) in samples.iter_mut().enumerate() {
                        // A mono microphone is heard on every side.
                        let source = if input.channels == 1 { 0 } else { channel };
                        *sample = input.sample(frame, source);
                    }
                }
            }
        })?;

    for _ in 0..seconds {
        sleep(Duration::from_secs(1));
        let (info, stats) = (stream.info(), stream.stats());
        println!(
            "{:?}, input {:?}, {} late blocks, clocks {:.0} ppm apart",
            info.state,
            info.input.map(|device| device.name),
            stats.input_underruns(),
            stats.input_drift_ppm(),
        );
    }
    stream.stop();

    Ok(())
}
